//! Pastebin with threading support.

use serde::{Serialize, Deserialize};
use sha2::{Sha256, Digest};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Serialize, Deserialize)]
pub struct Paste {
    pub id: String,
    pub content: String,
    pub timestamp: i64,
    pub parent_id: Option<String>,
    pub reply_count: u32,
    pub thread_root: Option<String>,
}

pub struct PasteStore {
    pub pastes: Mutex<HashMap<String, Paste>>,
}

impl PasteStore {
    pub fn new() -> Self { Self { pastes: Mutex::new(HashMap::new()) } }

    pub fn create(&self, content: String, parent_id: Option<String>) -> Paste {
        let hash = Sha256::digest(content.as_bytes());
        let id = hex::encode(&hash[..8]);
        let thread_root = parent_id.as_ref().and_then(|pid| {
            self.pastes.lock().unwrap().get(pid).and_then(|p| p.thread_root.clone().or(Some(pid.clone())))
        });
        let paste = Paste { id: id.clone(), content, timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64, parent_id: parent_id.clone(), reply_count: 0, thread_root };
        let mut store = self.pastes.lock().unwrap();
        if let Some(pid) = &parent_id {
            if let Some(parent) = store.get_mut(pid) { parent.reply_count += 1; }
        }
        store.insert(id, paste.clone());
        paste
    }

    pub fn get(&self, id: &str) -> Option<Paste> { self.pastes.lock().unwrap().get(id).cloned() }

    pub fn thread(&self, root_id: &str) -> Vec<Paste> {
        self.pastes.lock().unwrap().values()
            .filter(|p| p.thread_root.as_deref() == Some(root_id) || p.id == root_id)
            .cloned().collect()
    }

    pub fn recent(&self, limit: usize) -> Vec<Paste> {
        let mut v: Vec<_> = self.pastes.lock().unwrap().values().cloned().collect();
        v.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        v.truncate(limit);
        v
    }
}
