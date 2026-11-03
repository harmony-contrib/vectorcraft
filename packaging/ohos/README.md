# VectorCraft for OpenHarmony

The host follows the PhotoCraft and PdfCraft ports in the sibling repositories. The desktop
entry point and platform modules are shared unchanged; `apps/vectorcraft/src/lib.rs` enables
only the host under `src/ohos/`. `apps/vectorcraft-ohos` contains the Ability registration macro
and builds `libvectorcraft_ohos.so` for `aarch64-unknown-linux-ohos`.

Build with stable Rust (including that target) and DevEco Studio's OpenHarmony SDK:

```sh
OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony \
  ./packaging/ohos/build-rust.sh --features ohos-control
./packaging/ohos/build-hap.sh --features ohos-control
```

The unsigned HAP is written to
`target/vectorcraft-hap/entry/build/default/outputs/default/entry-default-unsigned.hap`.
Neither script connects to, installs on, or launches a device. Omit `--features ohos-control`
for a build without the loopback validation server. When enabled, the host listens on port
7878 and writes `control.json` in the Ability preferences directory.

`DEVECO_HOME` overrides the DevEco installation directory. `OPENHARMONY_ABILITY_DIR` selects
the ArkTS bridge source (default `../openharmony-ability`), as in both sibling build scripts.
Rust bridge dependencies come from crates.io at `1.0.0-beta.5`; keep the ArkTS bridge compatible
with that API. Generated ArkTS, plugin patches, media and binaries stay under `target/`.
The app icon is copied from VectorCraft's existing 256 px icon, with no new asset added.

The host provides persistent picker grants, folder authorization before atomic writes,
background open/place, native pasteboard formats and permission requests, launch Want opening,
URL launch, snapshot color picking, rotating logs plus HiLog, system CJK fonts and recovery.
`ui.json`, `prefs.json`, `ui.ron`, `file-grants.json`, `logs/` and `recovery/` live under the
Ability preferences directory. GLES is the default wgpu backend unless `WGPU_BACKEND` is set.
