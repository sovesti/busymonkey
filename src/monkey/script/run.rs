use enigo::agent::Agent;
use tokio::time::Instant;

use crate::monkey::engine;
use crate::monkey::model::Token;
use crate::monkey::profile::MonkeyProfile;
use crate::monkey::script::user::UserCfg;
use crate::monkey::script::{
    TokenProto,
    command::DynScriptCfg,
    user::{Init, TakeSnap, UserCommandDispatcher, fallback},
};

pub async fn start_script(
    script: anyhow::Result<DynScriptCfg>,
    profile: MonkeyProfile,
) -> anyhow::Result<()> {
    let script = script?.script();
    println!("profile: {profile:?}");
    let mut engine = engine::default_engine()?;
    let init = Init {
        cfg: UserCfg::from_profile(profile),
        snap: engine.take_snap()?,
        browser: dioxus::prelude::try_consume_context(),
    };
    let mut proto = UserCommandDispatcher::new(&init, fallback(), script);
    loop {
        if proto.is_finished() {
            break;
        }
        if let Some(token) = proto.poll_action() {
            engine.execute(&token)?;
        } else {
            proto.resolve_browser_click().await;
        }
        if let Some(time) = proto.poll_timeout() {
            crate::monkey::sleep_until(time).await;
        }
        proto.handle_timeout(Instant::now());
    }
    Ok(())
}
