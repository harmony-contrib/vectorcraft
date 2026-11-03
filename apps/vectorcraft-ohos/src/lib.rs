//! Native Ability registration; the application lives in `vectorcraft`.
#![cfg(target_env = "ohos")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

#[openharmony_ability_derive::ability]
fn openharmony(app: openharmony_ability::OpenHarmonyApp) {
    if let Err(error) = vectorcraft::start(app) {
        log::error!("VectorCraft startup failed: {error}");
    }
}
