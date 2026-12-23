use crate::monkey::{Instant, model::Token, profile::MonkeyProfile};

#[cfg(feature = "desktop")]
mod alttab;
#[cfg(feature = "desktop")]
mod brainless_caps_lock;
mod command;
pub(crate) mod composite;
#[cfg(feature = "desktop")]
mod gmail;
#[cfg(feature = "desktop")]
mod idle;
#[cfg(feature = "desktop")]
pub(crate) mod jitter;
#[cfg(feature = "desktop")]
mod run;
#[cfg(feature = "desktop")]
mod smooth_wander;
#[cfg(feature = "desktop")]
mod special_script;
#[cfg(feature = "desktop")]
mod state;
#[cfg(feature = "desktop")]
mod user;
pub(crate) mod util;
#[cfg(feature = "desktop")]
mod wikipedia;

#[cfg(feature = "desktop")]
pub use run::start_script;
#[cfg(not(feature = "desktop"))]
pub async fn start_script(
    script: anyhow::Result<DynScriptCfg>,
    profile: MonkeyProfile,
    on_started: impl FnOnce((i32, i32)),
) -> anyhow::Result<()> {
    anyhow::bail!("Can only run scripts on desktop")
}
pub use command::{
    Command, DynScript, DynScriptCfg, MicroCommand, Script, ScriptCfg, ScriptCfgWrap,
};

pub trait TokenProto {
    fn poll_action(&mut self) -> Option<Token>;

    fn poll_timeout(&mut self) -> Option<Instant>;

    fn handle_timeout(&mut self, now: Instant);

    fn is_finished(&mut self) -> bool;
}
