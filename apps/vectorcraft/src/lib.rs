//! OpenHarmony host; the desktop binary keeps its own entry point.
#![cfg(target_env = "ohos")]
#![forbid(unsafe_code)]

#[cfg(feature = "ohos-control")]
mod control_server;
#[allow(dead_code)]
mod logging;
mod ohos;

pub use ohos::start;
