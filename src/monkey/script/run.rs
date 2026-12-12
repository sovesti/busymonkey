use std::time::Duration;

use enigo::agent::Agent;
use rand::rngs::SmallRng;
use tokio::time::Instant;

use crate::monkey::engine;
use crate::monkey::profile::MonkeyProfile;
use crate::monkey::script::jitter::RandomJitter;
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
    let mut dispatcher = UserCommandDispatcher::new(&init, fallback(), script?);
    let mut proto = RandomJitter::new(
        dispatcher, 
        rand::make_rng::<SmallRng>(),
        init.cfg.poll.jitter,
        init.cfg.mouse.jitter,
        init.snap.now
    );
    loop {
        if proto.is_finished() {
            break;
        }
        if let Some(token) = proto.poll_action() {
            engine.execute(&token)?;
        }
        if let Some(time) = proto.poll_timeout() {
            crate::monkey::sleep_until(time).await;
        }
        proto.handle_timeout(Instant::now());
    }
    Ok(())
}
