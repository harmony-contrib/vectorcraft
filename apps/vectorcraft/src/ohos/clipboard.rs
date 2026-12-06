//! Native pasteboard formats through the same Ability plugins as the sibling apps.

use craft::platform::clipboard::{ClipboardBackend, ClipboardError, ClipboardImage, Flavor, RGBA8, TryLaterRead};
use openharmony_ability::OpenHarmonyApp;
use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicUsize, Ordering},
};
use winit::platform::ohos::{
    plugins::{
        clipboard::{ClipboardBridgePlugin, ClipboardClient, ClipboardMimeContent},
        permission::PermissionExt as _,
    },
    task::CommandQueue,
};

use super::files::{self, Errors, block_on};

pub struct Clipboard {
    ability: OpenHarmonyApp,
    commands: Arc<CommandQueue>,
    revision: Arc<Mutex<Option<u32>>>,
    pending: Arc<AtomicUsize>,
    errors: Errors,
}

fn revision(ability: &OpenHarmonyApp) -> Option<u32> {
    ability.registered_plugin::<ClipboardBridgePlugin>().ok().flatten()?.revision().ok()
}

impl Clipboard {
    pub fn new(ability: OpenHarmonyApp, errors: Errors) -> Self {
        Self { ability, errors, commands: Arc::default(), revision: Arc::default(), pending: Arc::default() }
    }
}

fn read(ability: &OpenHarmonyApp, mimes: &[&str], limit: u64) -> Result<Option<Flavor>, ClipboardError> {
    block_on(async {
        ability.request_permission("ohos.permission.READ_PASTEBOARD").await.map_err(|e| e.to_string())?;
        let client = ClipboardClient::new(ability).map_err(|e| e.to_string())?;
        let requested = mimes.iter().map(|mime| (*mime).to_owned()).collect();
        let response = client.read_mime(requested, false).await.map_err(|e| e.to_string())?;
        Ok(response)
    })
    .map_err(ClipboardError::Other)
    .and_then(|response| {
        for mime in mimes {
            if let Some(content) = response.contents.iter().find(|c| c.mime == *mime || *mime == "image/*" && c.mime.starts_with("image/")) {
                if content.data.len() as u64 > limit {
                    return Err(ClipboardError::TooLarge { limit });
                }
                // The engine accepts encoded bitmap flavours under its static image/* key.
                let mime = if *mime == "image/*" { std::borrow::Cow::Borrowed("image/*") } else { std::borrow::Cow::Owned(content.mime.clone()) };
                return Ok(Some(Flavor::new(mime, content.data.clone())));
            }
        }
        Ok(None)
    })
}

impl ClipboardBackend for Clipboard {
    fn write(&mut self, flavours: &[Flavor]) -> Result<usize, ClipboardError> {
        let contents = flavours.iter().map(|f| ClipboardMimeContent { mime: f.mime.to_string(), data: f.data.clone() }).collect();
        let (ability, revision_slot, errors) = (self.ability.clone(), self.revision.clone(), self.errors.clone());
        let pending = self.pending.clone();
        pending.fetch_add(1, Ordering::SeqCst);
        *self.revision.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.commands.push(async move {
            let result = async { ClipboardClient::new(&ability)?.write_mime(contents).await }.await;
            match result {
                Ok(()) => *revision_slot.lock().unwrap_or_else(PoisonError::into_inner) = revision(&ability),
                Err(error) => files::report(&errors, format!("Clipboard write failed: {error}")),
            }
            pending.fetch_sub(1, Ordering::SeqCst);
        });
        Ok(0)
    }

    fn owns(&mut self) -> Option<bool> {
        Some(
            self.pending.load(Ordering::SeqCst) > 0
                || self.revision.lock().unwrap_or_else(PoisonError::into_inner).is_some_and(|ours| Some(ours) == revision(&self.ability)),
        )
    }

    fn read(&mut self, mimes: &[&str], limit: u64) -> Result<Option<Flavor>, ClipboardError> {
        read(&self.ability, mimes, limit)
    }

    fn try_read_later(&mut self, mimes: &[&str], limit: u64) -> Result<Option<TryLaterRead>, ClipboardError> {
        let ability = self.ability.clone();
        let mimes: Vec<_> = mimes.iter().map(|mime| mime.to_string()).collect();
        Ok(Some(Box::new(move || read(&ability, &mimes.iter().map(String::as_str).collect::<Vec<_>>(), limit))))
    }

    fn read_image(&mut self, limit: u64) -> Result<Option<ClipboardImage>, ClipboardError> {
        Ok(self.read(&[RGBA8], limit)?.and_then(|f| f.rgba8_image()))
    }

    fn read_files(&mut self, limit: usize) -> Result<Option<Vec<std::path::PathBuf>>, ClipboardError> {
        let Some(flavor) = self.read(&["text/uri-list"], 4 << 20)? else { return Ok(None) };
        let text = std::str::from_utf8(&flavor.data).map_err(|e| ClipboardError::Other(e.to_string()))?;
        let paths: Vec<_> =
            text.lines().filter_map(|uri| winit::platform::ohos::drag_drop::file_path(uri.trim())).take(limit.saturating_add(1)).collect();
        if paths.len() > limit {
            return Err(ClipboardError::TooLarge { limit: limit as u64 });
        }
        Ok(Some(paths))
    }

    fn has(&mut self, mimes: &[&str]) -> bool {
        // This is used by the UI's background probe. Metadata requires no paste permission.
        block_on(async {
            let client = ClipboardClient::new(&self.ability).ok()?;
            let response = client.read_mime(Vec::new(), true).await.ok()?;
            Some(
                response
                    .available
                    .iter()
                    .any(|available| mimes.iter().any(|mime| available == mime || *mime == "image/*" && available.starts_with("image/"))),
            )
        })
        .unwrap_or(false)
    }
}
