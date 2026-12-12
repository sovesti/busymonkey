#[cfg(feature = "desktop")]
pub(crate) mod engine;
pub(crate) mod model;
pub(crate) mod record;
#[allow(clippy::all)]
#[allow(unused)]
#[rustfmt::skip]
pub(crate) mod script;
pub(crate) mod profile;
pub(crate) mod log;

#[cfg(not(feature = "web"))]
pub(crate) use tokio::time::*;
#[cfg(feature = "web")]
pub(crate) use wasmtimer::std::*;
#[cfg(feature = "web")]
pub(crate) use wasmtimer::tokio::*;
