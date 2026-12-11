// mirai-core — logika domain MiraiMirror, bebas framework.
//
// Semua modul di sini murni Rust std + serde: bisa diuji cepat tanpa UI,
// dipakai baik oleh aplikasi desktop (Transcendence Framework) maupun
// langsung dari tes. PRD: "kernel Transcendence Framework" diwujudkan
// sebagai lapisan domain ini + framework UI di crates/miraimirror.
pub mod chat;
pub mod ids;
pub mod imagegen;
pub mod levels;
pub mod llama;
pub mod memory;
pub mod model;
pub mod speech;
pub mod sqlite;
pub mod state;
pub mod store;
pub mod story;
pub mod vault;

pub use ids::{new_id, now_ms, today_utc, yesterday_utc};
pub use model::*;
pub use store::{MemStore, Store, StoreError};

pub use chat::{generate_reply, preview_replies, persona, summarize, title_for};
pub use levels::{
    apply_activity, level_from_total, progress_at, today_progress, unlocks_for, Activity,
};
pub use memory::{extract_memories, score_relevance, top_memories};
pub use story::{build_tree, story_map, StoryTemplate};

/// Buat penyimpanan default untuk target ini:
/// SQLite di desktop/mobile, memori + snapshot di web.
pub fn open_default_store(path: &std::path::Path) -> Result<Box<dyn Store>, StoreError> {
    #[cfg(all(feature = "sqlite", not(target_arch = "wasm32")))]
    {
        let _ = path;
        return Ok(Box::new(sqlite::SqliteStore::open(path)?));
    }
    #[cfg(any(not(feature = "sqlite"), target_arch = "wasm32"))]
    {
        let _ = path;
        Ok(Box::new(store::MemStore::new()))
    }
}

/// Folder data aplikasi (selaras konvensi framework: `NUSA_DATA_DIR`
/// bisa menimpanya; default mengikuti direktori data per platform).
pub fn data_dir(app_id: &str) -> std::path::PathBuf {
    if let Some(d) = std::env::var_os("NUSA_DATA_DIR") {
        return std::path::PathBuf::from(d).join(app_id);
    }
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(|h| std::path::PathBuf::from(h).join("Library/Application Support"))
            .unwrap_or_else(std::env::temp_dir)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| {
                    std::path::PathBuf::from(h).join(".local/share")
                })
            })
            .unwrap_or_else(std::env::temp_dir)
    };
    base.join(app_id)
}
