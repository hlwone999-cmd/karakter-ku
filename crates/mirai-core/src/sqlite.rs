// mirai-core — sqlite.rs: penyimpanan SQLite lokal (PRD bagian 6).
//
// Satu berkas SQLite di folder data aplikasi + folder berkas untuk
// avatar/gambar/audio/paket model. Skema = tabel & kolom utama PRD;
// `characters` ditambah `tags` (rak: pencarian/tag) dan `builtin`
// (pemisahan karakter bawaan) — ekstensi aditif, didokumentasikan di
// docs/PRD-MAPPING.md. Migrasi memakai `PRAGMA user_version`.

#![cfg(all(feature = "sqlite", not(target_arch = "wasm32")))]

use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

use crate::model::*;
use crate::store::{SResult, Store, StoreError};

const SCHEMA_V1: &str = "
CREATE TABLE IF NOT EXISTS characters (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  avatar_path TEXT,
  traits TEXT NOT NULL DEFAULT '[]',
  speech_style TEXT NOT NULL DEFAULT 'santai',
  backstory TEXT NOT NULL DEFAULT '',
  greeting TEXT NOT NULL DEFAULT '',
  voice_id TEXT NOT NULL DEFAULT '',
  is_adult INTEGER NOT NULL DEFAULT 0,
  tags TEXT NOT NULL DEFAULT '[]',
  builtin INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS conversations (
  id TEXT PRIMARY KEY,
  character_id TEXT NOT NULL,
  title TEXT NOT NULL DEFAULT '',
  mode TEXT NOT NULL DEFAULT 'chat',
  summary TEXT NOT NULL DEFAULT '',
  last_message_at INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_conversations_char ON conversations(character_id);
CREATE TABLE IF NOT EXISTS messages (
  id TEXT PRIMARY KEY,
  conversation_id TEXT NOT NULL,
  role TEXT NOT NULL,
  content TEXT NOT NULL DEFAULT '',
  audio_path TEXT,
  tokens INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_messages_conv ON messages(conversation_id);
CREATE TABLE IF NOT EXISTS memories (
  id TEXT PRIMARY KEY,
  character_id TEXT NOT NULL,
  content TEXT NOT NULL,
  source_message_id TEXT,
  importance INTEGER NOT NULL DEFAULT 1,
  created_at INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_memories_char ON memories(character_id);
CREATE TABLE IF NOT EXISTS images (
  id TEXT PRIMARY KEY,
  character_id TEXT NOT NULL,
  prompt TEXT NOT NULL DEFAULT '',
  file_path TEXT NOT NULL DEFAULT '',
  created_at INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_images_char ON images(character_id);
CREATE TABLE IF NOT EXISTS story_nodes (
  id TEXT PRIMARY KEY,
  conversation_id TEXT NOT NULL,
  parent_id TEXT,
  body TEXT NOT NULL DEFAULT '',
  choices TEXT NOT NULL DEFAULT '[]',
  chosen_index INTEGER
);
CREATE INDEX IF NOT EXISTS idx_story_conv ON story_nodes(conversation_id);
CREATE TABLE IF NOT EXISTS progress (
  id TEXT PRIMARY KEY,
  character_id TEXT,
  xp INTEGER NOT NULL DEFAULT 0,
  level INTEGER NOT NULL DEFAULT 1,
  streak_days INTEGER NOT NULL DEFAULT 0,
  last_active_date TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS model_packs (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,
  name TEXT NOT NULL DEFAULT '',
  file_path TEXT NOT NULL DEFAULT '',
  size_bytes INTEGER NOT NULL DEFAULT 0,
  installed_at INTEGER NOT NULL DEFAULT 0
);
";

pub struct SqliteStore {
    conn: Connection,
}

impl SqliteStore {
    /// Buka (atau buat) berkas SQLite di `path` dan jalankan migrasi.
    pub fn open(path: &Path) -> SResult<Self> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)
            .map_err(|e| StoreError::new(format!("buka SQLite gagal: {e}")))?;
        Self::with_conn(conn)
    }

    /// Versi dalam memori — dipakai tes.
    pub fn in_memory() -> SResult<Self> {
        let conn = Connection::open_in_memory()
            .map_err(|e| StoreError::new(format!("SQLite memori gagal: {e}")))?;
        Self::with_conn(conn)
    }

    fn with_conn(conn: Connection) -> SResult<Self> {
        // PRAGMA journal_mode mengembalikan baris → pakai query_row;
        // foreign_keys tidak mengembalikan apa pun → execute_batch aman.
        let _ = conn.query_row("PRAGMA journal_mode=WAL;", [], |r| r.get::<_, String>(0));
        let _ = conn.execute_batch("PRAGMA foreign_keys=ON;");
        let v: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap_or(0);
        if v < 1 {
            conn.execute_batch(SCHEMA_V1)
                .map_err(|e| StoreError::new(format!("migrasi gagal: {e}")))?;
            conn.execute_batch("PRAGMA user_version=1;")
                .map_err(|e| StoreError::new(format!("set versi gagal: {e}")))?;
        }
        Ok(Self { conn })
    }

    fn err(e: rusqlite::Error) -> StoreError {
        StoreError::new(format!("SQLite: {e}"))
    }
}

// ---- mapping baris -> struct -------------------------------------------------

fn row_char(r: &rusqlite::Row) -> rusqlite::Result<Character> {
    Ok(Character {
        id: r.get(0)?,
        name: r.get(1)?,
        avatar_path: r.get(2)?,
        traits: crate::store::parse_list(&r.get::<_, String>(3)?),
        speech_style: r.get(4)?,
        backstory: r.get(5)?,
        greeting: r.get(6)?,
        voice_id: r.get(7)?,
        is_adult: r.get::<_, i64>(8)? != 0,
        tags: crate::store::parse_list(&r.get::<_, String>(9)?),
        builtin: r.get::<_, i64>(10)? != 0,
        created_at: r.get(11)?,
    })
}

const CHAR_COLS: &str = "id,name,avatar_path,traits,speech_style,backstory,greeting,voice_id,is_adult,tags,builtin,created_at";

fn row_conv(r: &rusqlite::Row) -> rusqlite::Result<Conversation> {
    Ok(Conversation {
        id: r.get(0)?,
        character_id: r.get(1)?,
        title: r.get(2)?,
        mode: r.get(3)?,
        summary: r.get(4)?,
        last_message_at: r.get(5)?,
    })
}

fn row_msg(r: &rusqlite::Row) -> rusqlite::Result<Message> {
    Ok(Message {
        id: r.get(0)?,
        conversation_id: r.get(1)?,
        role: r.get(2)?,
        content: r.get(3)?,
        audio_path: r.get(4)?,
        tokens: r.get(5)?,
        created_at: r.get(6)?,
    })
}

fn row_mem(r: &rusqlite::Row) -> rusqlite::Result<Memory> {
    Ok(Memory {
        id: r.get(0)?,
        character_id: r.get(1)?,
        content: r.get(2)?,
        source_message_id: r.get(3)?,
        importance: r.get(4)?,
        created_at: r.get(5)?,
    })
}

fn row_img(r: &rusqlite::Row) -> rusqlite::Result<ImageItem> {
    Ok(ImageItem {
        id: r.get(0)?,
        character_id: r.get(1)?,
        prompt: r.get(2)?,
        file_path: r.get(3)?,
        created_at: r.get(4)?,
    })
}

fn row_node(r: &rusqlite::Row) -> rusqlite::Result<StoryNode> {
    Ok(StoryNode {
        id: r.get(0)?,
        conversation_id: r.get(1)?,
        parent_id: r.get(2)?,
        body: r.get(3)?,
        choices: serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or_default(),
        chosen_index: r.get(5)?,
    })
}

fn row_prog(r: &rusqlite::Row) -> rusqlite::Result<Progress> {
    Ok(Progress {
        id: r.get(0)?,
        character_id: r.get(1)?,
        xp: r.get(2)?,
        level: r.get(3)?,
        streak_days: r.get(4)?,
        last_active_date: r.get(5)?,
    })
}

impl Store for SqliteStore {
    fn put_character(&self, c: &Character) -> SResult<()> {
        self.conn
            .execute(
                &format!(
                    "INSERT INTO characters ({CHAR_COLS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)
                     ON CONFLICT(id) DO UPDATE SET name=?2, avatar_path=?3, traits=?4,
                     speech_style=?5, backstory=?6, greeting=?7, voice_id=?8, is_adult=?9,
                     tags=?10, builtin=?11, created_at=?12"
                ),
                params![
                    c.id, c.name, c.avatar_path, crate::store::json_list(&c.traits),
                    c.speech_style, c.backstory, c.greeting, c.voice_id,
                    c.is_adult as i64, crate::store::json_list(&c.tags),
                    c.builtin as i64, c.created_at,
                ],
            )
            .map_err(Self::err)?;
        Ok(())
    }
    fn character(&self, id: &str) -> SResult<Option<Character>> {
        self.conn
            .query_row(
                &format!("SELECT {CHAR_COLS} FROM characters WHERE id=?1"),
                params![id],
                row_char,
            )
            .optional()
            .map_err(Self::err)
    }
    fn characters(&self) -> SResult<Vec<Character>> {
        let mut st = self
            .conn
            .prepare(&format!(
                "SELECT {CHAR_COLS} FROM characters ORDER BY created_at DESC"
            ))
            .map_err(Self::err)?;
        let v = st
            .query_map([], row_char)
            .map_err(Self::err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Self::err)?;
        Ok(v)
    }
    fn delete_character(&self, id: &str) -> SResult<()> {
        // Kaskade manual (SQLite tanpa FK lintas tabel di skema PRD).
        self.conn
            .execute(
                "DELETE FROM messages WHERE conversation_id IN
                   (SELECT id FROM conversations WHERE character_id=?1)",
                params![id],
            )
            .map_err(Self::err)?;
        self.conn
            .execute(
                "DELETE FROM story_nodes WHERE conversation_id IN
                   (SELECT id FROM conversations WHERE character_id=?1)",
                params![id],
            )
            .map_err(Self::err)?;
        self.conn
            .execute("DELETE FROM conversations WHERE character_id=?1", params![id])
            .map_err(Self::err)?;
        self.conn
            .execute("DELETE FROM memories WHERE character_id=?1", params![id])
            .map_err(Self::err)?;
        self.conn
            .execute("DELETE FROM images WHERE character_id=?1", params![id])
            .map_err(Self::err)?;
        self.conn
            .execute("DELETE FROM progress WHERE character_id=?1", params![id])
            .map_err(Self::err)?;
        self.conn
            .execute("DELETE FROM characters WHERE id=?1", params![id])
            .map_err(Self::err)?;
        Ok(())
    }

    fn put_conversation(&self, c: &Conversation) -> SResult<()> {
        self.conn
            .execute(
                "INSERT INTO conversations (id,character_id,title,mode,summary,last_message_at)
                 VALUES (?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(id) DO UPDATE SET character_id=?2, title=?3, mode=?4,
                 summary=?5, last_message_at=?6",
                params![c.id, c.character_id, c.title, c.mode, c.summary, c.last_message_at],
            )
            .map_err(Self::err)?;
        Ok(())
    }
    fn conversation(&self, id: &str) -> SResult<Option<Conversation>> {
        self.conn
            .query_row(
                "SELECT id,character_id,title,mode,summary,last_message_at
                 FROM conversations WHERE id=?1",
                params![id],
                row_conv,
            )
            .optional()
            .map_err(Self::err)
    }
    fn conversations_of(&self, character_id: &str) -> SResult<Vec<Conversation>> {
        let mut st = self
            .conn
            .prepare(
                "SELECT id,character_id,title,mode,summary,last_message_at
                 FROM conversations WHERE character_id=?1 ORDER BY last_message_at DESC",
            )
            .map_err(Self::err)?;
        let v = st
            .query_map(params![character_id], row_conv)
            .map_err(Self::err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Self::err)?;
        Ok(v)
    }
    fn recent_conversations(&self, limit: usize) -> SResult<Vec<Conversation>> {
        let mut st = self
            .conn
            .prepare(
                "SELECT id,character_id,title,mode,summary,last_message_at
                 FROM conversations ORDER BY last_message_at DESC LIMIT ?1",
            )
            .map_err(Self::err)?;
        let v = st
            .query_map(params![limit as i64], row_conv)
            .map_err(Self::err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Self::err)?;
        Ok(v)
    }
    fn delete_conversation(&self, id: &str) -> SResult<()> {
        self.conn
            .execute("DELETE FROM messages WHERE conversation_id=?1", params![id])
            .map_err(Self::err)?;
        self.conn
            .execute("DELETE FROM story_nodes WHERE conversation_id=?1", params![id])
            .map_err(Self::err)?;
        self.conn
            .execute("DELETE FROM conversations WHERE id=?1", params![id])
            .map_err(Self::err)?;
        Ok(())
    }

    fn add_message(&self, m: &Message) -> SResult<()> {
        self.conn
            .execute(
                "INSERT INTO messages (id,conversation_id,role,content,audio_path,tokens,created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![m.id, m.conversation_id, m.role, m.content, m.audio_path, m.tokens, m.created_at],
            )
            .map_err(Self::err)?;
        self.conn
            .execute(
                "UPDATE conversations SET last_message_at=?2 WHERE id=?1",
                params![m.conversation_id, m.created_at],
            )
            .map_err(Self::err)?;
        Ok(())
    }
    fn messages_of(&self, conversation_id: &str) -> SResult<Vec<Message>> {
        let mut st = self
            .conn
            .prepare(
                "SELECT id,conversation_id,role,content,audio_path,tokens,created_at
                 FROM messages WHERE conversation_id=?1 ORDER BY created_at ASC, id ASC",
            )
            .map_err(Self::err)?;
        let v = st
            .query_map(params![conversation_id], row_msg)
            .map_err(Self::err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Self::err)?;
        Ok(v)
    }
    fn message_count(&self, conversation_id: &str) -> SResult<i64> {
        self.conn
            .query_row(
                "SELECT COUNT(*) FROM messages WHERE conversation_id=?1",
                params![conversation_id],
                |r| r.get(0),
            )
            .map_err(Self::err)
    }
    fn delete_messages_of(&self, conversation_id: &str) -> SResult<()> {
        self.conn
            .execute("DELETE FROM messages WHERE conversation_id=?1", params![conversation_id])
            .map_err(Self::err)?;
        Ok(())
    }

    fn put_memory(&self, m: &Memory) -> SResult<()> {
        self.conn
            .execute(
                "INSERT INTO memories (id,character_id,content,source_message_id,importance,created_at)
                 VALUES (?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(id) DO UPDATE SET character_id=?2, content=?3,
                 source_message_id=?4, importance=?5, created_at=?6",
                params![m.id, m.character_id, m.content, m.source_message_id, m.importance, m.created_at],
            )
            .map_err(Self::err)?;
        Ok(())
    }
    fn memories_of(&self, character_id: &str) -> SResult<Vec<Memory>> {
        let mut st = self
            .conn
            .prepare(
                "SELECT id,character_id,content,source_message_id,importance,created_at
                 FROM memories WHERE character_id=?1 ORDER BY created_at DESC",
            )
            .map_err(Self::err)?;
        let v = st
            .query_map(params![character_id], row_mem)
            .map_err(Self::err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Self::err)?;
        Ok(v)
    }
    fn delete_memory(&self, id: &str) -> SResult<()> {
        self.conn
            .execute("DELETE FROM memories WHERE id=?1", params![id])
            .map_err(Self::err)?;
        Ok(())
    }
    fn delete_memories_of(&self, character_id: &str) -> SResult<()> {
        self.conn
            .execute("DELETE FROM memories WHERE character_id=?1", params![character_id])
            .map_err(Self::err)?;
        Ok(())
    }

    fn put_image(&self, i: &ImageItem) -> SResult<()> {
        self.conn
            .execute(
                "INSERT INTO images (id,character_id,prompt,file_path,created_at)
                 VALUES (?1,?2,?3,?4,?5)
                 ON CONFLICT(id) DO UPDATE SET character_id=?2, prompt=?3,
                 file_path=?4, created_at=?5",
                params![i.id, i.character_id, i.prompt, i.file_path, i.created_at],
            )
            .map_err(Self::err)?;
        Ok(())
    }
    fn images_of(&self, character_id: &str) -> SResult<Vec<ImageItem>> {
        let mut st = self
            .conn
            .prepare(
                "SELECT id,character_id,prompt,file_path,created_at
                 FROM images WHERE character_id=?1 ORDER BY created_at DESC",
            )
            .map_err(Self::err)?;
        let v = st
            .query_map(params![character_id], row_img)
            .map_err(Self::err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Self::err)?;
        Ok(v)
    }
    fn delete_image(&self, id: &str) -> SResult<()> {
        self.conn
            .execute("DELETE FROM images WHERE id=?1", params![id])
            .map_err(Self::err)?;
        Ok(())
    }
    fn delete_images_of(&self, character_id: &str) -> SResult<()> {
        self.conn
            .execute("DELETE FROM images WHERE character_id=?1", params![character_id])
            .map_err(Self::err)?;
        Ok(())
    }

    fn put_node(&self, n: &StoryNode) -> SResult<()> {
        let choices = serde_json::to_string(&n.choices)
            .map_err(|e| StoreError::new(format!("JSON choices: {e}")))?;
        self.conn
            .execute(
                "INSERT INTO story_nodes (id,conversation_id,parent_id,body,choices,chosen_index)
                 VALUES (?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(id) DO UPDATE SET conversation_id=?2, parent_id=?3,
                 body=?4, choices=?5, chosen_index=?6",
                params![n.id, n.conversation_id, n.parent_id, n.body, choices, n.chosen_index],
            )
            .map_err(Self::err)?;
        Ok(())
    }
    fn node(&self, id: &str) -> SResult<Option<StoryNode>> {
        self.conn
            .query_row(
                "SELECT id,conversation_id,parent_id,body,choices,chosen_index
                 FROM story_nodes WHERE id=?1",
                params![id],
                row_node,
            )
            .optional()
            .map_err(Self::err)
    }
    fn nodes_of(&self, conversation_id: &str) -> SResult<Vec<StoryNode>> {
        let mut st = self
            .conn
            .prepare(
                "SELECT id,conversation_id,parent_id,body,choices,chosen_index
                 FROM story_nodes WHERE conversation_id=?1",
            )
            .map_err(Self::err)?;
        let v = st
            .query_map(params![conversation_id], row_node)
            .map_err(Self::err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Self::err)?;
        Ok(v)
    }
    fn set_chosen(&self, node_id: &str, index: i64) -> SResult<()> {
        self.conn
            .execute(
                "UPDATE story_nodes SET chosen_index=?2 WHERE id=?1",
                params![node_id, index],
            )
            .map_err(Self::err)?;
        Ok(())
    }

    fn progress(&self, character_id: Option<&str>) -> SResult<Progress> {
        let existing: Option<Progress> = self
            .conn
            .query_row(
                "SELECT id,character_id,xp,level,streak_days,last_active_date
                 FROM progress WHERE character_id IS ?1",
                params![character_id],
                row_prog,
            )
            .optional()
            .map_err(Self::err)?;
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
        self.save_progress(&p)?;
        Ok(p)
    }
    fn save_progress(&self, p: &Progress) -> SResult<()> {
        self.conn
            .execute(
                "INSERT INTO progress (id,character_id,xp,level,streak_days,last_active_date)
                 VALUES (?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(id) DO UPDATE SET character_id=?2, xp=?3, level=?4,
                 streak_days=?5, last_active_date=?6",
                params![p.id, p.character_id, p.xp, p.level, p.streak_days, p.last_active_date],
            )
            .map_err(Self::err)?;
        Ok(())
    }

    fn setting(&self, key: &str) -> SResult<Option<String>> {
        self.conn
            .query_row("SELECT value FROM settings WHERE key=?1", params![key], |r| r.get(0))
            .optional()
            .map_err(Self::err)
    }
    fn set_setting(&self, key: &str, value: &str) -> SResult<()> {
        self.conn
            .execute(
                "INSERT INTO settings (key,value) VALUES (?1,?2)
                 ON CONFLICT(key) DO UPDATE SET value=?2",
                params![key, value],
            )
            .map_err(Self::err)?;
        Ok(())
    }
    fn delete_setting(&self, key: &str) -> SResult<()> {
        self.conn
            .execute("DELETE FROM settings WHERE key=?1", params![key])
            .map_err(Self::err)?;
        Ok(())
    }

    fn put_pack(&self, p: &ModelPack) -> SResult<()> {
        self.conn
            .execute(
                "INSERT INTO model_packs (id,kind,name,file_path,size_bytes,installed_at)
                 VALUES (?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(id) DO UPDATE SET kind=?2, name=?3, file_path=?4,
                 size_bytes=?5, installed_at=?6",
                params![p.id, p.kind, p.name, p.file_path, p.size_bytes, p.installed_at],
            )
            .map_err(Self::err)?;
        Ok(())
    }
    fn packs(&self) -> SResult<Vec<ModelPack>> {
        let mut st = self
            .conn
            .prepare(
                "SELECT id,kind,name,file_path,size_bytes,installed_at
                 FROM model_packs ORDER BY installed_at DESC",
            )
            .map_err(Self::err)?;
        let v = st
            .query_map([], |r| {
                Ok(ModelPack {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    name: r.get(2)?,
                    file_path: r.get(3)?,
                    size_bytes: r.get(4)?,
                    installed_at: r.get(5)?,
                })
            })
            .map_err(Self::err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Self::err)?;
        Ok(v)
    }
    fn delete_pack(&self, id: &str) -> SResult<()> {
        self.conn
            .execute("DELETE FROM model_packs WHERE id=?1", params![id])
            .map_err(Self::err)?;
        Ok(())
    }

    fn dump(&self) -> SResult<Dump> {
        Ok(Dump {
            characters: self.characters()?,
            conversations: self.recent_conversations(usize::MAX)?,
            messages: {
                let mut st = self
                    .conn
                    .prepare(
                        "SELECT id,conversation_id,role,content,audio_path,tokens,created_at
                         FROM messages ORDER BY created_at ASC, id ASC",
                    )
                    .map_err(Self::err)?;
                let v = st
                    .query_map([], row_msg)
                    .map_err(Self::err)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(Self::err)?;
                v
            },
            memories: {
                let mut st = self
                    .conn
                    .prepare(
                        "SELECT id,character_id,content,source_message_id,importance,created_at
                         FROM memories ORDER BY created_at ASC",
                    )
                    .map_err(Self::err)?;
                let v = st
                    .query_map([], row_mem)
                    .map_err(Self::err)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(Self::err)?;
                v
            },
            images: {
                let mut st = self
                    .conn
                    .prepare(
                        "SELECT id,character_id,prompt,file_path,created_at FROM images",
                    )
                    .map_err(Self::err)?;
                let v = st
                    .query_map([], row_img)
                    .map_err(Self::err)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(Self::err)?;
                v
            },
            story_nodes: {
                let mut st = self
                    .conn
                    .prepare(
                        "SELECT id,conversation_id,parent_id,body,choices,chosen_index
                         FROM story_nodes",
                    )
                    .map_err(Self::err)?;
                let v = st
                    .query_map([], row_node)
                    .map_err(Self::err)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(Self::err)?;
                v
            },
            progresses: {
                let mut st = self
                    .conn
                    .prepare(
                        "SELECT id,character_id,xp,level,streak_days,last_active_date FROM progress",
                    )
                    .map_err(Self::err)?;
                let v = st
                    .query_map([], row_prog)
                    .map_err(Self::err)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(Self::err)?;
                v
            },
            settings: {
                let mut st = self
                    .conn
                    .prepare("SELECT key,value FROM settings ORDER BY key")
                    .map_err(Self::err)?;
                let v = st
                    .query_map([], |r| {
                        Ok(Setting { key: r.get(0)?, value: r.get(1)? })
                    })
                    .map_err(Self::err)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(Self::err)?;
                v
            },
            model_packs: self.packs()?,
        })
    }

    fn restore(&self, d: &Dump) -> SResult<()> {
        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(Self::err)?;
        tx.execute_batch(
            "DELETE FROM messages; DELETE FROM story_nodes; DELETE FROM conversations;
             DELETE FROM memories; DELETE FROM images; DELETE FROM progress;
             DELETE FROM settings; DELETE FROM model_packs; DELETE FROM characters;",
        )
        .map_err(Self::err)?;
        for c in &d.characters {
            tx.execute(
                "INSERT INTO characters (id,name,avatar_path,traits,speech_style,backstory,greeting,voice_id,is_adult,tags,builtin,created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                params![
                    c.id, c.name, c.avatar_path, crate::store::json_list(&c.traits),
                    c.speech_style, c.backstory, c.greeting, c.voice_id,
                    c.is_adult as i64, crate::store::json_list(&c.tags),
                    c.builtin as i64, c.created_at,
                ],
            )
            .map_err(Self::err)?;
        }
        for c in &d.conversations {
            tx.execute(
                "INSERT INTO conversations (id,character_id,title,mode,summary,last_message_at)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                params![c.id, c.character_id, c.title, c.mode, c.summary, c.last_message_at],
            )
            .map_err(Self::err)?;
        }
        for m in &d.messages {
            tx.execute(
                "INSERT INTO messages (id,conversation_id,role,content,audio_path,tokens,created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![m.id, m.conversation_id, m.role, m.content, m.audio_path, m.tokens, m.created_at],
            )
            .map_err(Self::err)?;
        }
        for m in &d.memories {
            tx.execute(
                "INSERT INTO memories (id,character_id,content,source_message_id,importance,created_at)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                params![m.id, m.character_id, m.content, m.source_message_id, m.importance, m.created_at],
            )
            .map_err(Self::err)?;
        }
        for i in &d.images {
            tx.execute(
                "INSERT INTO images (id,character_id,prompt,file_path,created_at)
                 VALUES (?1,?2,?3,?4,?5)",
                params![i.id, i.character_id, i.prompt, i.file_path, i.created_at],
            )
            .map_err(Self::err)?;
        }
        for n in &d.story_nodes {
            let choices = serde_json::to_string(&n.choices)
                .map_err(|e| StoreError::new(format!("JSON choices: {e}")))?;
            tx.execute(
                "INSERT INTO story_nodes (id,conversation_id,parent_id,body,choices,chosen_index)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                params![n.id, n.conversation_id, n.parent_id, n.body, choices, n.chosen_index],
            )
            .map_err(Self::err)?;
        }
        for p in &d.progresses {
            tx.execute(
                "INSERT INTO progress (id,character_id,xp,level,streak_days,last_active_date)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                params![p.id, p.character_id, p.xp, p.level, p.streak_days, p.last_active_date],
            )
            .map_err(Self::err)?;
        }
        for s in &d.settings {
            tx.execute(
                "INSERT INTO settings (key,value) VALUES (?1,?2)",
                params![s.key, s.value],
            )
            .map_err(Self::err)?;
        }
        for p in &d.model_packs {
            tx.execute(
                "INSERT INTO model_packs (id,kind,name,file_path,size_bytes,installed_at)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                params![p.id, p.kind, p.name, p.file_path, p.size_bytes, p.installed_at],
            )
            .map_err(Self::err)?;
        }
        tx.commit().map_err(Self::err)?;
        Ok(())
    }
}
