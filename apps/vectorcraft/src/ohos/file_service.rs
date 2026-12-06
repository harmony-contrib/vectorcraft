//! The framework's asynchronous file tickets over the Ability's picker and persistent grants.

use craft::host::{FileError, Files, PendingPick, PickId, PickKind, PickRequest, Picked, WriteIntent};
use openharmony_ability::OpenHarmonyApp;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
};
use winit::platform::ohos::task::CommandQueue;

use super::files::{self, Grants};

#[derive(Default)]
struct Tickets {
    next: u64,
    pending: BTreeMap<PickId, PickRequest>,
    answers: BTreeMap<PickId, Picked>,
    folders: BTreeMap<String, PathBuf>,
}

pub struct FileService {
    ability: OpenHarmonyApp,
    grants: Arc<Grants>,
    ctx: egui::Context,
    queue: CommandQueue,
    tickets: Arc<Mutex<Tickets>>,
}

impl FileService {
    pub fn new(ability: OpenHarmonyApp, grants: Arc<Grants>, ctx: egui::Context) -> Self {
        Self { ability, grants, ctx, queue: CommandQueue::default(), tickets: Arc::default() }
    }

    fn enqueue(&self, mut request: PickRequest, bytes: Option<Vec<u8>>) -> PickId {
        let mut tickets = self.tickets.lock().unwrap_or_else(PoisonError::into_inner);
        tickets.next = tickets.next.wrapping_add(1);
        let id = PickId(tickets.next);
        if request.directory.is_none() {
            request.directory = tickets.folders.get(&request.purpose).cloned();
        }
        tickets.pending.insert(id, request.clone());
        let (state, ability, grants, ctx) = (self.tickets.clone(), self.ability.clone(), self.grants.clone(), self.ctx.clone());
        self.queue.push(async move {
            if !state.lock().unwrap_or_else(PoisonError::into_inner).pending.contains_key(&id) {
                return;
            }
            let mut picked = files::pick(&ability, &grants, &request).await.unwrap_or_else(Picked::Unavailable);
            // The owner may have closed while the system sheet was open.
            if !state.lock().unwrap_or_else(PoisonError::into_inner).pending.contains_key(&id) {
                return;
            }
            if let (Some(bytes), Picked::Saved { path, .. }) = (bytes, &picked)
                && let Err(e) = vectorcraft_format::write_atomic(path, &bytes)
            {
                picked = Picked::Failed(e.to_string());
            }
            let mut tickets = state.lock().unwrap_or_else(PoisonError::into_inner);
            if tickets.pending.remove(&id).is_some() {
                if let Some(path) = picked.first_path() {
                    let folder = if request.kind == PickKind::Folder { Some(path.as_path()) } else { path.parent() };
                    if let Some(folder) = folder {
                        tickets.folders.insert(request.purpose, folder.to_owned());
                    }
                }
                tickets.answers.insert(id, picked);
                ctx.request_repaint();
            }
        });
        id
    }
}

impl Files for FileService {
    fn pick(&self, request: PickRequest) -> PickId {
        self.enqueue(request, None)
    }

    fn save(&self, request: PickRequest, bytes: Vec<u8>) -> PickId {
        self.enqueue(request, Some(bytes))
    }

    fn pending_pick(&self) -> Option<PendingPick> {
        let tickets = self.tickets.lock().unwrap_or_else(PoisonError::into_inner);
        tickets.pending.values().next().cloned().map(|request| PendingPick { request, sheet: true })
    }

    fn take_answer(&self, id: PickId) -> Option<Picked> {
        self.tickets.lock().unwrap_or_else(PoisonError::into_inner).answers.remove(&id)
    }

    fn forget(&self, id: PickId) {
        let mut tickets = self.tickets.lock().unwrap_or_else(PoisonError::into_inner);
        tickets.pending.remove(&id);
        tickets.answers.remove(&id);
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        files::read_limited(path, 512 << 20).map_err(FileError::Other)
    }

    fn write(&self, path: &Path, bytes: &[u8], _intent: WriteIntent) -> Result<bool, FileError> {
        files::authorize(&self.ability, &self.grants, &path.to_string_lossy()).map_err(FileError::Other)?;
        vectorcraft_format::write_atomic(path, bytes).map_err(|e| FileError::Other(e.to_string()))?;
        Ok(false)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn last_folder(&self, purpose: &str) -> Option<PathBuf> {
        self.tickets.lock().unwrap_or_else(PoisonError::into_inner).folders.get(purpose).cloned()
    }

    fn can_pick(&self) -> bool {
        true
    }
    fn browser_saves(&self) -> bool {
        false
    }
}
