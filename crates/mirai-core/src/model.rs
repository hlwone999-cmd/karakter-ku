// mirai-core — model.rs: struktur data sesuai skema PRD (bagian 6).
//
// Setiap struct dipetakan 1:1 ke tabel PRD. Kolom JSON (traits, tags,
// choices) disimpan sebagai teks JSON di store. Dua kolom tambahan di
// `characters` (`tags`, `builtin`) mendukung R7/Rak karakter — pencarian
// dan pemisahan karakter bawaan — didokumentasikan di docs/PRD-MAPPING.md.

use serde::{Deserialize, Serialize};

/// characters — karakter buatan pengguna maupun bawaan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Character {
    pub id: String,
    pub name: String,
    pub avatar_path: Option<String>,
    /// Daftar sifat (JSON di kolom `traits`).
    pub traits: Vec<String>,
    /// Gaya bicara: santai / formal / tsundere / petualang / bijak / jenaka.
    pub speech_style: String,
    pub backstory: String,
    pub greeting: String,
    pub voice_id: String,
    /// Konten dewasa (0/1 di kolom `is_adult`).
    pub is_adult: bool,
    /// Tambahan: tag rak untuk pencarian (JSON di kolom `tags`).
    pub tags: Vec<String>,
    /// Tambahan: karakter bawaan tidak bisa dihapus lewat UI.
    pub builtin: bool,
    pub created_at: i64,
}

/// conversations — satu sesi obrolan per karakter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Conversation {
    pub id: String,
    pub character_id: String,
    pub title: String,
    /// `chat` atau `story`.
    pub mode: String,
    /// Ringkasan otomatis untuk menghemat konteks.
    pub summary: String,
    pub last_message_at: i64,
}

/// messages — tiap pesan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub conversation_id: String,
    /// `user` / `character` / `system`.
    pub role: String,
    pub content: String,
    /// Berkas suara balasan (opsional).
    pub audio_path: Option<String>,
    /// Perkiraan panjang untuk pengelolaan konteks.
    pub tokens: i64,
    pub created_at: i64,
}

/// memories — fakta yang diingat karakter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub id: String,
    pub character_id: String,
    pub content: String,
    /// Asal fakta agar bisa ditelusuri.
    pub source_message_id: Option<String>,
    /// Bobot 1–5 untuk pemilihan konteks.
    pub importance: i64,
    pub created_at: i64,
}

/// images — galeri gambar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageItem {
    pub id: String,
    pub character_id: String,
    pub prompt: String,
    pub file_path: String,
    pub created_at: i64,
}

/// choices — JSON di kolom `choices` pada story_nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryChoice {
    pub label: String,
    /// `true` bila memilih ini mengakhiri cerita.
    pub ending: bool,
}

/// story_nodes — simpul cerita bercabang.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryNode {
    pub id: String,
    pub conversation_id: String,
    pub parent_id: Option<String>,
    pub body: String,
    /// Daftar pilihan lanjutan (JSON di kolom `choices`).
    pub choices: Vec<StoryChoice>,
    /// Pilihan yang diambil pengguna (NULL bila belum memilih).
    pub chosen_index: Option<i64>,
}

/// progress — progres & level (baris global `character_id = NULL` dan
/// baris per karakter).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub id: String,
    pub character_id: Option<String>,
    pub xp: i64,
    pub level: i64,
    pub streak_days: i64,
    /// `YYYY-MM-DD`, untuk hitung streak.
    pub last_active_date: String,
}

/// model_packs — paket model yang terpasang.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelPack {
    pub id: String,
    /// `text` / `tts` / `stt` / `image`.
    pub kind: String,
    pub name: String,
    pub file_path: String,
    pub size_bytes: i64,
    pub installed_at: i64,
}

/// settings — pasangan kunci/nilai (value berupa JSON bila perlu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    pub value: String,
}

/// Dump lengkap seluruh tabel — dipakai ekspor/impor arsip (R8) dan tes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Dump {
    pub characters: Vec<Character>,
    pub conversations: Vec<Conversation>,
    pub messages: Vec<Message>,
    pub memories: Vec<Memory>,
    pub images: Vec<ImageItem>,
    pub story_nodes: Vec<StoryNode>,
    pub progresses: Vec<Progress>,
    pub settings: Vec<Setting>,
    pub model_packs: Vec<ModelPack>,
}

/// Perkiraan jumlah token (untuk kolom `tokens`): ~1 token per 4 karakter
/// untuk bahasa Indonesia — cukup untuk pengelolaan konteks lokal.
pub fn estimate_tokens(text: &str) -> i64 {
    (text.chars().count() as i64 / 4).max(1)
}

/// Format ukuran berkas yang ramah dibaca ("1,2 MB").
pub fn format_bytes(n: i64) -> String {
    let n = n.max(0);
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{:.1} MB", n as f64 / (1024.0 * 1024.0))
    }
}
