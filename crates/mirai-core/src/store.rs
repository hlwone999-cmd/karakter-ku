// mirai-core — store.rs: kontrak penyimpanan lokal + implementasi memori.
//
// Semua modul (obrolan, ingatan, cerita, progres, galeri, paket) hanya
// bicara ke kontrak ini — sesuai PRD bagian Arsitektur ("tiap modul hanya
// bicara lewat lapisan simpan"), sehingga SQLite bisa diganti tanpa
// menyentuh modul. `MemStore` dipakai di web (wasm) dan di tes.

use crate::model::*;
use serde_json::json;

pub type SResult<T> = Result<T, StoreError>;

#[derive(Debug, Clone, PartialEq)]
pub struct StoreError {
    pub message: String,
}

impl StoreError {
    pub fn new(msg: impl Into<String>) -> Self {
        Self { message: msg.into() }
    }
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for StoreError {}

/// Kontrak lapisan simpan lokal (sinkron, dipanggil dari thread UI).
pub trait Store {
    // -- characters -------------------------------------------------------
    fn put_character(&self, c: &Character) -> SResult<()>;
    fn character(&self, id: &str) -> SResult<Option<Character>>;
    fn characters(&self) -> SResult<Vec<Character>>;
    fn delete_character(&self, id: &str) -> SResult<()>;

    // -- conversations ----------------------------------------------------
    fn put_conversation(&self, c: &Conversation) -> SResult<()>;
    fn conversation(&self, id: &str) -> SResult<Option<Conversation>>;
    fn conversations_of(&self, character_id: &str) -> SResult<Vec<Conversation>>;
    fn recent_conversations(&self, limit: usize) -> SResult<Vec<Conversation>>;
    fn delete_conversation(&self, id: &str) -> SResult<()>;

    // -- messages ---------------------------------------------------------
    fn add_message(&self, m: &Message) -> SResult<()>;
    fn messages_of(&self, conversation_id: &str) -> SResult<Vec<Message>>;
    fn message_count(&self, conversation_id: &str) -> SResult<i64>;
    fn delete_messages_of(&self, conversation_id: &str) -> SResult<()>;

    // -- memories ---------------------------------------------------------
    fn put_memory(&self, m: &Memory) -> SResult<()>;
    fn memories_of(&self, character_id: &str) -> SResult<Vec<Memory>>;
    fn delete_memory(&self, id: &str) -> SResult<()>;
    fn delete_memories_of(&self, character_id: &str) -> SResult<()>;

    // -- images -----------------------------------------------------------
    fn put_image(&self, i: &ImageItem) -> SResult<()>;
    fn images_of(&self, character_id: &str) -> SResult<Vec<ImageItem>>;
    fn delete_image(&self, id: &str) -> SResult<()>;
    fn delete_images_of(&self, character_id: &str) -> SResult<()>;

    // -- story nodes ------------------------------------------------------
    fn put_node(&self, n: &StoryNode) -> SResult<()>;
    fn node(&self, id: &str) -> SResult<Option<StoryNode>>;
    fn nodes_of(&self, conversation_id: &str) -> SResult<Vec<StoryNode>>;
    fn set_chosen(&self, node_id: &str, index: i64) -> SResult<()>;

    // -- progress ---------------------------------------------------------
    /// Baris progres; dibuat otomatis bila belum ada (global: `None`).
    fn progress(&self, character_id: Option<&str>) -> SResult<Progress>;
    fn save_progress(&self, p: &Progress) -> SResult<()>;

    // -- settings ---------------------------------------------------------
    fn setting(&self, key: &str) -> SResult<Option<String>>;
    fn set_setting(&self, key: &str, value: &str) -> SResult<()>;
    fn delete_setting(&self, key: &str) -> SResult<()>;

    // -- model packs ------------------------------------------------------
    fn put_pack(&self, p: &ModelPack) -> SResult<()>;
    fn packs(&self) -> SResult<Vec<ModelPack>>;
    fn delete_pack(&self, id: &str) -> SResult<()>;

    // -- arsip ------------------------------------------------------------
    fn dump(&self) -> SResult<Dump>;
    fn restore(&self, d: &Dump) -> SResult<()>;
}

/// Penyimpanan dalam memori — dipakai di web (wasm) dan seluruh tes.
#[derive(Default)]
pub struct MemStore {
    data: std::cell::RefCell<Dump>,
}

impl MemStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn with<T>(&self, f: impl FnOnce(&mut Dump) -> T) -> T {
        let mut d = self.data.borrow_mut();
        f(&mut d)
    }
}

impl Store for MemStore {
    fn put_character(&self, c: &Character) -> SResult<()> {
        self.with(|d| {
            if let Some(slot) = d.characters.iter_mut().find(|x| x.id == c.id) {
                *slot = c.clone();
            } else {
                d.characters.push(c.clone());
            }
        });
        Ok(())
    }
    fn character(&self, id: &str) -> SResult<Option<Character>> {
        Ok(self.data.borrow().characters.iter().find(|c| c.id == id).cloned())
    }
    fn characters(&self) -> SResult<Vec<Character>> {
        let mut v = self.data.borrow().characters.clone();
        v.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(v)
    }
    fn delete_character(&self, id: &str) -> SResult<()> {
        self.with(|d| {
            d.characters.retain(|c| c.id != id);
            // Hapus data terkait (PRD: hapus data per karakter).
            d.conversations.retain(|c| c.character_id != id);
            // Pesan & simpul cerita hanya milik sesi yang masih ada.
            d.messages.retain(|m| {
                d.conversations.iter().any(|c| c.id == m.conversation_id)
            });
            d.story_nodes.retain(|n| {
                d.conversations.iter().any(|c| c.id == n.conversation_id)
            });
            d.memories.retain(|m| m.character_id != id);
            d.images.retain(|i| i.character_id != id);
            d.progresses.retain(|p| p.character_id.as_deref() != Some(id));
        });
        Ok(())
    }

    fn put_conversation(&self, c: &Conversation) -> SResult<()> {
        self.with(|d| {
            if let Some(slot) = d.conversations.iter_mut().find(|x| x.id == c.id) {
                *slot = c.clone();
            } else {
                d.conversations.push(c.clone());
            }
        });
        Ok(())
    }
    fn conversation(&self, id: &str) -> SResult<Option<Conversation>> {
        Ok(self.data.borrow().conversations.iter().find(|c| c.id == id).cloned())
    }
    fn conversations_of(&self, character_id: &str) -> SResult<Vec<Conversation>> {
        let mut v: Vec<Conversation> = self
            .data
            .borrow()
            .conversations
            .iter()
            .filter(|c| c.character_id == character_id)
            .cloned()
            .collect();
        v.sort_by(|a, b| b.last_message_at.cmp(&a.last_message_at));
        Ok(v)
    }
    fn recent_conversations(&self, limit: usize) -> SResult<Vec<Conversation>> {
        let mut v = self.data.borrow().conversations.clone();
        v.sort_by(|a, b| b.last_message_at.cmp(&a.last_message_at));
        v.truncate(limit);
        Ok(v)
    }
    fn delete_conversation(&self, id: &str) -> SResult<()> {
        self.with(|d| {
            d.conversations.retain(|c| c.id != id);
            d.messages.retain(|m| m.conversation_id != id);
            d.story_nodes.retain(|n| n.conversation_id != id);
        });
        Ok(())
    }

    fn add_message(&self, m: &Message) -> SResult<()> {
        self.with(|d| {
            d.messages.push(m.clone());
            if let Some(c) = d.conversations.iter_mut().find(|c| c.id == m.conversation_id) {
                c.last_message_at = m.created_at;
            }
        });
        Ok(())
    }
    fn messages_of(&self, conversation_id: &str) -> SResult<Vec<Message>> {
        let mut v: Vec<Message> = self
            .data
            .borrow()
            .messages
            .iter()
            .filter(|m| m.conversation_id == conversation_id)
            .cloned()
            .collect();
        v.sort_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)));
        Ok(v)
    }
    fn message_count(&self, conversation_id: &str) -> SResult<i64> {
        Ok(self
            .data
            .borrow()
            .messages
            .iter()
            .filter(|m| m.conversation_id == conversation_id)
            .count() as i64)
    }
    fn delete_messages_of(&self, conversation_id: &str) -> SResult<()> {
        self.with(|d| d.messages.retain(|m| m.conversation_id != conversation_id));
        Ok(())
    }

    fn put_memory(&self, m: &Memory) -> SResult<()> {
        self.with(|d| {
            if let Some(slot) = d.memories.iter_mut().find(|x| x.id == m.id) {
                *slot = m.clone();
            } else {
                d.memories.push(m.clone());
            }
        });
        Ok(())
    }
    fn memories_of(&self, character_id: &str) -> SResult<Vec<Memory>> {
        let mut v: Vec<Memory> = self
            .data
            .borrow()
            .memories
            .iter()
            .filter(|m| m.character_id == character_id)
            .cloned()
            .collect();
        v.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(v)
    }
    fn delete_memory(&self, id: &str) -> SResult<()> {
        self.with(|d| d.memories.retain(|m| m.id != id));
        Ok(())
    }
    fn delete_memories_of(&self, character_id: &str) -> SResult<()> {
        self.with(|d| d.memories.retain(|m| m.character_id != character_id));
        Ok(())
    }

    fn put_image(&self, i: &ImageItem) -> SResult<()> {
        self.with(|d| {
            if let Some(slot) = d.images.iter_mut().find(|x| x.id == i.id) {
                *slot = i.clone();
            } else {
                d.images.push(i.clone());
            }
        });
        Ok(())
    }
    fn images_of(&self, character_id: &str) -> SResult<Vec<ImageItem>> {
        let mut v: Vec<ImageItem> = self
            .data
            .borrow()
            .images
            .iter()
            .filter(|i| i.character_id == character_id)
            .cloned()
            .collect();
        v.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(v)
    }
    fn delete_image(&self, id: &str) -> SResult<()> {
        self.with(|d| d.images.retain(|i| i.id != id));
        Ok(())
    }
    fn delete_images_of(&self, character_id: &str) -> SResult<()> {
        self.with(|d| d.images.retain(|i| i.character_id != character_id));
        Ok(())
    }

    fn put_node(&self, n: &StoryNode) -> SResult<()> {
        self.with(|d| {
            if let Some(slot) = d.story_nodes.iter_mut().find(|x| x.id == n.id) {
                *slot = n.clone();
            } else {
                d.story_nodes.push(n.clone());
            }
        });
        Ok(())
    }
    fn node(&self, id: &str) -> SResult<Option<StoryNode>> {
        Ok(self.data.borrow().story_nodes.iter().find(|n| n.id == id).cloned())
    }
    fn nodes_of(&self, conversation_id: &str) -> SResult<Vec<StoryNode>> {
        Ok(self
            .data
            .borrow()
            .story_nodes
            .iter()
            .filter(|n| n.conversation_id == conversation_id)
            .cloned()
            .collect())
    }
    fn set_chosen(&self, node_id: &str, index: i64) -> SResult<()> {
        self.with(|d| {
            if let Some(n) = d.story_nodes.iter_mut().find(|n| n.id == node_id) {
                n.chosen_index = Some(index);
            }
        });
        Ok(())
    }

    fn progress(&self, character_id: Option<&str>) -> SResult<Progress> {
        let existing = self.data.borrow().progresses.iter().find(|p| {
            p.character_id.as_deref() == character_id
        }).cloned();
        if let Some(p) = existing {
            return Ok(p);
        }
        let p = Progress {
            id: format!("prog-{}", character_id.unwrap_or("global")),
            character_id: character_id.map(|s| s.to_string()),
            xp: 0,
            level: 1,
            streak_days: 0,
            last_active_date: String::new(),
        };
        self.data.borrow_mut().progresses.push(p.clone());
        Ok(p)
    }
    fn save_progress(&self, p: &Progress) -> SResult<()> {
        self.with(|d| {
            if let Some(slot) = d
                .progresses
                .iter_mut()
                .find(|x| x.character_id == p.character_id)
            {
                *slot = p.clone();
            } else {
                d.progresses.push(p.clone());
            }
        });
        Ok(())
    }

    fn setting(&self, key: &str) -> SResult<Option<String>> {
        Ok(self
            .data
            .borrow()
            .settings
            .iter()
            .find(|s| s.key == key)
            .map(|s| s.value.clone()))
    }
    fn set_setting(&self, key: &str, value: &str) -> SResult<()> {
        self.with(|d| {
            if let Some(slot) = d.settings.iter_mut().find(|s| s.key == key) {
                slot.value = value.to_string();
            } else {
                d.settings.push(Setting { key: key.into(), value: value.into() });
            }
        });
        Ok(())
    }
    fn delete_setting(&self, key: &str) -> SResult<()> {
        self.with(|d| d.settings.retain(|s| s.key != key));
        Ok(())
    }

    fn put_pack(&self, p: &ModelPack) -> SResult<()> {
        self.with(|d| {
            if let Some(slot) = d.model_packs.iter_mut().find(|x| x.id == p.id) {
                *slot = p.clone();
            } else {
                d.model_packs.push(p.clone());
            }
        });
        Ok(())
    }
    fn packs(&self) -> SResult<Vec<ModelPack>> {
        Ok(self.data.borrow().model_packs.clone())
    }
    fn delete_pack(&self, id: &str) -> SResult<()> {
        self.with(|d| d.model_packs.retain(|p| p.id != id));
        Ok(())
    }

    fn dump(&self) -> SResult<Dump> {
        Ok(self.data.borrow().clone())
    }
    fn restore(&self, d: &Dump) -> SResult<()> {
        *self.data.borrow_mut() = d.clone();
        Ok(())
    }
}

/// Helper: simpan `Character.traits`/`tags` sebagai JSON teks.
pub fn json_list(v: &[String]) -> String {
    json!(v).to_string()
}

/// Helper: baca JSON teks menjadi `Vec<String>` (toleran terhadap rusak).
pub fn parse_list(s: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(s).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ch(id: &str) -> Character {
        Character {
            id: id.into(),
            name: "Aria".into(),
            avatar_path: None,
            traits: vec!["hangat".into()],
            speech_style: "santai".into(),
            backstory: "Teman ngobrol harian.".into(),
            greeting: "Halo!".into(),
            voice_id: "lembut-1".into(),
            is_adult: false,
            tags: vec!["bawaan".into()],
            builtin: true,
            created_at: 1,
        }
    }

    #[test]
    fn crud_dasar_dan_kaskade() {
        let s = MemStore::new();
        s.put_character(&ch("a1")).unwrap();
        assert_eq!(s.characters().unwrap().len(), 1);
        assert_eq!(s.character("a1").unwrap().unwrap().name, "Aria");

        let conv = Conversation {
            id: "c1".into(),
            character_id: "a1".into(),
            title: "Sapaan".into(),
            mode: "chat".into(),
            summary: String::new(),
            last_message_at: 5,
        };
        s.put_conversation(&conv).unwrap();
        s.add_message(&Message {
            id: "m1".into(),
            conversation_id: "c1".into(),
            role: "user".into(),
            content: "hai".into(),
            audio_path: None,
            tokens: 1,
            created_at: 5,
        })
        .unwrap();
        assert_eq!(s.message_count("c1").unwrap(), 1);
        assert_eq!(s.conversation("c1").unwrap().unwrap().last_message_at, 5);

        // Hapus karakter → sesi + pesan ikut hilang (R: hapus data per karakter).
        s.delete_character("a1").unwrap();
        assert!(s.character("a1").unwrap().is_none());
        assert!(s.conversation("c1").unwrap().is_none());
        assert_eq!(s.message_count("c1").unwrap(), 0);
    }

    #[test]
    fn dump_restore_melingkar() {
        let s = MemStore::new();
        s.put_character(&ch("a1")).unwrap();
        let d = s.dump().unwrap();
        let t = MemStore::new();
        t.restore(&d).unwrap();
        assert_eq!(t.dump().unwrap(), d);
    }
}
