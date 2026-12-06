# VectorCraft for OpenHarmony

The host follows the OpenHarmony ports in the sibling repositories. The desktop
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
7878 and writes its port and session token to `control.json` in the Ability preferences directory.
Use the token for the control protocol handshake described in `docs/control-protocol.md`.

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

## Embedding from a Cargo Git dependency

Independent host applications can consume `vectorcraft-ui-egui` and the engine
crates through a pinned Git revision. Supply `Services::branding: Some(Branding
{ name, icon_png, attribution })` to replace the application title, in-app icon
and About attribution. Embed the PNG in the host with `include_bytes!`; the UI
crate does not read files outside its own checkout. Contributor and model
credits remain accessible. `None` preserves the upstream identity and community
links on every platform.

### Updating an existing Ability host

Keep the engine, text, format and UI crates on the same VectorCraft revision.
An embedder can depend on `vectorcraft-engine` with `default-features = false`
and `features = ["bundled-fonts"]`, `vectorcraft-text` with
`default-features = false`, and the defaults of `vectorcraft-ui-egui` and
`vectorcraft-format`. The engine feature enables the text crate's bundled
fonts across this graph. Add the engine's `heif` feature for HEIC/HEIF decoding.

Cargo reads registry patches from the consuming workspace root. Use VectorCraft's
egui-family, winit and Craft patches there. Use the same `storytold/craft-libs`
revision for the shared `craft` host APIs and for direct users of the font catalog
so that the UI and the Ability configure the same catalog. The bundled Ability
enables `ui`, `ui-app`, `platform` and `automation` on `craft`. It installs the
SVG image loader from `egui_extras` with its `svg` feature.

| Former host integration | Current integration |
|---|---|
| `FilePick`, `picks::{PickRequest, StartPick}`, `Services::{start_pick, dialogs_are_sheets, open_async, place_async}` | Implement `craft::host::Files` using `PickRequest`, `PickKind` and `Picked`. The host queues picks, returns tickets and keeps the native URI grants. See [file_service.rs](../../apps/vectorcraft/src/ohos/file_service.rs). |
| `PlaceArrival { drop: None, .. }` for File → Place | Return the selected paths as `Picked::Paths` from the file picker. A canvas drop still uses `PlaceArrival` and now requires a `DropAt` with the target document's `reverts` count. |
| `SystemClipboard`, `ClipboardRead`, `system_clipboard`, `clipboard_read` | Implement `craft::platform::clipboard::ClipboardBackend` and install it in `Services::clipboard`. The probe uses a second backend. The backend reads and writes `Flavor` and observes the caller's byte limit. |
| `Services::open_url`, `VectorcraftApp::install_ime_reset_hooks`, `finish_ime_logic`, `raw_input_hook` | Install the Craft host and the UI shell with `InstallSpec::open_links`, `configure_ui_fonts` and `embed::install`. Use `adopt_context`, `raw_input` with `embed::before_input`, `tick` with `embed::logic`, and `embed::before_ui` before painting. See [the Ability lifecycle](../../apps/vectorcraft/src/ohos/mod.rs). |
| `Services::exists` | Supply an `Arc` callback so background saves can check the destination. |
| `vectorcraft_ui_egui::{ControlRequest, ControlTicket}` | The optional control service uses `craft::automation::server::listen`. Keep its listener alive and pass the receiver to `VectorcraftApp::with_control`. A custom transport can clone `craft::automation::ControlRequest::dispatch` before sending the request. `Dispatch::give_up()` returns the timeout message. |

The file writers (`background::{SharedWriteFn, SharedStreamFn}`), async arrival
types (`Inbox`, `place::{PlaceArrival, PlaceInbox}`), screen sampler
(`screen_color::{Answer, StartSampler}`), recovery store and atomic format
writers are available to embedding hosts.
