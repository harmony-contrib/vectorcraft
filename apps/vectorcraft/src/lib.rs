//! OpenHarmony host; the desktop binary keeps its own entry point.
#![cfg(target_env = "ohos")]
#![forbid(unsafe_code)]
#![doc(test(attr(forbid(unsafe_code))))]

#[allow(dead_code)]
mod logging;
mod ohos;

pub use ohos::start;
