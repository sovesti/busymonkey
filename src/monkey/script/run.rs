use enigo::agent::Agent;
use tokio::time::Instant;

use crate::monkey::engine;
use crate::monkey::model::Token;
use crate::monkey::profile::MonkeyProfile;
use crate::monkey::script::user::UserCfg;
use crate::monkey::script::{
    TokenProto,
    command::DynScript,
    user::{Init, TakeSnap, UserCommandDispatcher, fallback},
};

pub async fn start_script(
    script: anyhow::Result<DynScript>,
    profile: MonkeyProfile,
) -> anyhow::Result<()> {
    println!("profile: {profile:?}");
    let mut engine = engine::default_engine()?;
    let init = Init {
        cfg: UserCfg::from_profile(profile),
        snap: engine.take_snap()?,
    };
    let mut proto = UserCommandDispatcher::new(&init, fallback(), script?);
    let mut pos = vec![];
    let mut i = 0;
    loop {
        if proto.is_finished() {
            break;
        }
        if let Some(token) = proto.poll_action() {
            pos.push(token.clone());
            engine.execute(&token)?;
        }
        if let Some(time) = proto.poll_timeout() {
            crate::monkey::sleep_until(time).await;
        }
        proto.handle_timeout(Instant::now());
        i += 1;
        if i % 1000 == 0 {
            draw("smooth.png", pos.iter().filter_map(token_position)).unwrap();
            println!("draw");
        }
    }
    Ok(())
}

use plotters::prelude::*;

pub fn token_position(token: &Token) -> Option<(i32, i32)> {
    if let Token::MoveMouse(x, y, _) = token {
        Some((*x, *y))
    } else {
        None
    }
}

pub fn draw(out: &str, points: impl Iterator<Item = (i32, i32)>) -> anyhow::Result<()> {
    let root = BitMapBackend::new(out, (1024, 768)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root).build_cartesian_2d(0..2000, 0..2000)?;
    chart.configure_mesh().draw()?;
    chart.draw_series([PathElement::new(points.collect::<Vec<_>>(), RED.mix(0.8))])?;
    root.present().expect("Unable to write result to file");
    Ok(())
}
