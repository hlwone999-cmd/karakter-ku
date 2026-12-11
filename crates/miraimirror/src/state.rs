// miraimirror — state.rs: konteks aplikasi (semua sinyal + aksi).
//
// Pola mengikuti template framework: setup dijalankan sekali di `app()`,
// sinyal dibaca render root; setiap perubahan di-diff oleh framework.
// Aksi domain (XP, ekspor, paket, suara) hidup di sini dan memakai
// mirai-core — UI tetap tipis.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use mirai_core::*;
use transcendence::{js, spawn, Signal};

use transcendence::time;

pub const APP_ID: &str = "com.hlwone.miraimirror";
#[cfg(not(target_arch = "wasm32"))]
pub const DB_FILE: &str = "miraimirror.db";

/// Form Studio Karakter.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioForm {
    pub name: String,
    pub traits: String,
    pub style: String,
    pub backstory: String,
    pub greeting: String,
    pub voice: String,
    pub tags: String,
    pub adult: bool,
}

impl StudioForm {
    pub fn empty() -> Self {
        StudioForm {
            name: String::new(),
            traits: String::new(),
            style: "santai".into(),
            backstory: String::new(),
            greeting: String::new(),
            voice: "lembut-1".into(),
            tags: String::new(),
            adult: false,
        }
    }

    pub fn from(c: &Character) -> Self {
        StudioForm {
            name: c.name.clone(),
            traits: c.traits.join(", "),
            style: c.speech_style.clone(),
            backstory: c.backstory.clone(),
            greeting: c.greeting.clone(),
            voice: c.voice_id.clone(),
            tags: c.tags.join(", "),
            adult: c.is_adult,
        }
    }
}

/// Pilihan suara TTS: (id, label, pengali pitch, pengali rate).
pub const VOICES: &[(&str, &str, f64, f64)] = &[
    ("lembut-1", "Lembut", 1.0, 0.95),
    ("tegas-1", "Tegas", 0.85, 1.05),
    ("cerah-1", "Cerah", 1.2, 1.0),
    ("dalam-1", "Dalam", 0.7, 0.9),
];

pub struct Ctx {
    pub store: Rc<dyn Store>,
    /// Folder berkas aset (desktop). `None` di web.
    pub files_root: Option<PathBuf>,
    // Preferensi (tersimpan di tabel settings).
    pub light: Signal<bool>,
    pub scale: Signal<u32>,
    pub contrast: Signal<bool>,
    pub adult: Signal<bool>,
    pub adult_agree: Signal<bool>,
    pub saw_welcome_cell: Cell<bool>,
    pub pin_set_cell: Cell<bool>,
    // Progres global (R7).
    pub progress: Signal<Progress>,
    pub toast: Signal<(i64, String)>,
    // Layar obrolan.
    pub chat_char: Signal<String>,
    pub chat_conv: Signal<Option<Conversation>>,
    pub chat_msgs: Signal<Vec<Message>>,
    pub chat_draft: Signal<String>,
    pub chat_busy: Signal<bool>,
    pub chat_partial: Signal<String>,
    pub chat_hint: Signal<bool>,
    pub chat_engine: Signal<String>,
    pub chat_status: Signal<String>,
    // Rak.
    pub rack_chars: Signal<Vec<Character>>,
    pub rack_q: Signal<String>,
    // Studio.
    pub st_form: Signal<StudioForm>,
    pub st_preview: Signal<Vec<String>>,
    pub st_editing: Signal<String>,
    // Ingatan.
    pub mem_char: Signal<String>,
    pub mem_list: Signal<Vec<Memory>>,
    pub mem_edit: Signal<(String, String)>,
    // Cerita.
    pub story_conv: Signal<Option<Conversation>>,
    pub story_nodes: Signal<Vec<StoryNode>>,
    // Galeri.
    pub gal_char: Signal<String>,
    pub gal_items: Signal<Vec<ImageItem>>,
    pub gal_prompt: Signal<String>,
    // Pusat data.
    pub packs: Signal<Vec<ModelPack>>,
    pub pack_kind: Signal<String>,
    pub pack_name: Signal<String>,
    pub pack_path: Signal<String>,
    pub llama_status: Signal<String>,
    pub export_info: Signal<String>,
    pub import_path: Signal<String>,
    pub port_input: Signal<String>,
    // Kunci PIN.
    pub unlocked: Signal<bool>,
    pub pin_input: Signal<String>,
    // Alat suara & server llama (desktop).
    #[cfg(not(target_arch = "wasm32"))]
    pub tools: RefCell<Option<mirai_core::speech::VoiceTools>>,
    #[cfg(not(target_arch = "wasm32"))]
    pub llama: RefCell<Option<mirai_core::llama::LlamaServer>>,
}

thread_local! {
    static CTX: RefCell<Option<Rc<Ctx>>> = RefCell::new(None);
}

/// Ambil konteks aplikasi (dipanggil dari layar).
pub fn ctx() -> Rc<Ctx> {
    CTX.with(|c| c.borrow().as_ref().expect("ctx belum di-init").clone())
}

impl Ctx {
    /// Buka penyimpanan, seed karakter bawaan, muat preferensi.
    pub fn init() -> Rc<Ctx> {
        #[cfg(not(target_arch = "wasm32"))]
        let (store, files_root): (Rc<dyn Store>, Option<PathBuf>) = {
            let dir = mirai_core::data_dir(APP_ID);
            let boxed: Box<dyn Store> = mirai_core::open_default_store(&dir.join(DB_FILE))
                .expect("buka SQLite gagal");
            (Rc::from(boxed), Some(dir))
        };
        #[cfg(target_arch = "wasm32")]
        let (store, files_root): (Rc<dyn Store>, Option<PathBuf>) =
            (Rc::new(store::MemStore::new()), None);

        let _ = mirai_core::state::ensure_seed(store.as_ref());

        let get = |k: &str| store.setting(k).ok().flatten().unwrap_or_default();
        let light = get("tema_terang") == "1";
        let scale: u32 = get("skala_teks").parse().unwrap_or(100);
        let contrast = get("kontras") == "1";
        let adult = get("mode_dewasa") == "1";
        let saw_welcome = get("sudah_sambutan") == "1";
        let pin_set = !get("pin_hash").is_empty();
        let progress = store.progress(None).unwrap_or_else(|_| levels::progress_at(None));

        let ctx = Rc::new(Ctx {
            store,
            files_root,
            light: Signal::new(light),
            scale: Signal::new(scale.clamp(85, 150)),
            contrast: Signal::new(contrast),
            adult: Signal::new(adult),
            adult_agree: Signal::new(false),
            saw_welcome_cell: Cell::new(saw_welcome),
            pin_set_cell: Cell::new(pin_set),
            progress: Signal::new(progress),
            toast: Signal::new((0i64, String::new())),
            chat_char: Signal::new(String::new()),
            chat_conv: Signal::new(None),
            chat_msgs: Signal::new(Vec::new()),
            chat_draft: Signal::new(String::new()),
            chat_busy: Signal::new(false),
            chat_partial: Signal::new(String::new()),
            chat_hint: Signal::new(false),
            chat_engine: Signal::new("persona".into()),
            chat_status: Signal::new(String::new()),
            rack_chars: Signal::new(Vec::new()),
            rack_q: Signal::new(String::new()),
            st_form: Signal::new(StudioForm::empty()),
            st_preview: Signal::new(Vec::new()),
            st_editing: Signal::new(String::new()),
            mem_char: Signal::new(String::new()),
            mem_list: Signal::new(Vec::new()),
            mem_edit: Signal::new((String::new(), String::new())),
            story_conv: Signal::new(None),
            story_nodes: Signal::new(Vec::new()),
            gal_char: Signal::new(String::new()),
            gal_items: Signal::new(Vec::new()),
            gal_prompt: Signal::new(String::new()),
            packs: Signal::new(Vec::new()),
            pack_kind: Signal::new("text".into()),
            pack_name: Signal::new(String::new()),
            pack_path: Signal::new(String::new()),
            llama_status: Signal::new("off".into()),
            export_info: Signal::new(String::new()),
            import_path: Signal::new(String::new()),
            port_input: Signal::new(llama::DEFAULT_PORT.to_string()),
            unlocked: Signal::new(false),
            pin_input: Signal::new(String::new()),
            #[cfg(not(target_arch = "wasm32"))]
            tools: RefCell::new(None),
            #[cfg(not(target_arch = "wasm32"))]
            llama: RefCell::new(None),
        });

        CTX.with(|c| *c.borrow_mut() = Some(ctx.clone()));
        ctx
    }

    // ---- preferensi -------------------------------------------------------

    /// Simpan satu preferensi ke settings.
    pub fn pref(&self, key: &str, value: &str) {
        let _ = self.store.set_setting(key, value);
    }

    pub fn pin_set(&self) -> bool {
        self.pin_set_cell.get()
    }

    pub fn set_pin_set(&self, v: bool) {
        self.pin_set_cell.set(v);
    }

    pub fn saw_welcome(&self) -> bool {
        self.saw_welcome_cell.get()
    }

    pub fn set_saw_welcome(&self, v: bool) {
        self.saw_welcome_cell.set(v);
    }

    /// Coba buka kunci dengan PIN yang diketik.
    pub fn try_unlock(&self) {
        let pin = self.pin_input.get();
        let stored = self
            .store
            .setting("pin_hash")
            .ok()
            .flatten()
            .unwrap_or_default();
        if mirai_core::state::verify_pin(&pin, &stored) {
            self.unlocked.set(true);
            self.pin_input.set(String::new());
        } else {
            self.notify("PIN salah.".into());
        }
    }

    // ---- progres & XP (R7) -------------------------------------------------

    /// Beri XP ke baris progres (global atau per karakter). Streak harian
    /// diberikan pada baris global sekali per hari.
    pub fn award(&self, target: Option<&str>, a: levels::Activity) {
        let today = today_utc();
        let p = self
            .store
            .progress(target)
            .unwrap_or_else(|_| levels::progress_at(target));
        let (p2, eligible) = levels::today_progress(&p, &today);
        let (p3, rose) = levels::apply_activity(&p2, a, &today, eligible);
        let _ = self.store.save_progress(&p3);
        if target.is_none() {
            self.progress.set(p3.clone());
            if eligible {
                let (p4, _) =
                    levels::apply_activity(&p3, levels::Activity::DailyStreak, &today, true);
                let _ = self.store.save_progress(&p4);
                self.progress.set(p4);
            }
        }
        if let Some(lvl) = rose {
            self.notify(format!("Naik level {lvl}! Hal baru menantimu."));
        }
    }

    /// Notifikasi kecil (hilang sendiri).
    pub fn notify(&self, msg: String) {
        let key = now_ms();
        self.toast.set((key, msg));
        let t = self.toast.clone();
        spawn(async move {
            time::sleep(2800).await;
            if t.get().0 == key {
                t.set((0, String::new()));
            }
        });
    }

    // ---- obrolan -----------------------------------------------------------

    /// Pastikan ada sesi obrolan untuk karakter; sesi baru diberi pesan
    /// sapaan dari karakter (R1: langsung bisa mengobrol).
    pub fn ensure_chat_conv(&self, char_id: &str) -> Conversation {
        if let Some(c) = self
            .store
            .conversations_of(char_id)
            .unwrap_or_default()
            .into_iter()
            .find(|c| c.mode == "chat")
        {
            return c;
        }
        let now = now_ms();
        let conv = Conversation {
            id: new_id(),
            character_id: char_id.into(),
            title: "Obrolan baru".into(),
            mode: "chat".into(),
            summary: String::new(),
            last_message_at: now,
        };
        let _ = self.store.put_conversation(&conv);
        if let Some(ch) = self.store.character(char_id).ok().flatten() {
            let g = Message {
                id: new_id(),
                conversation_id: conv.id.clone(),
                role: "character".into(),
                content: ch.greeting.clone(),
                audio_path: None,
                tokens: estimate_tokens(&ch.greeting),
                created_at: now,
            };
            let _ = self.store.add_message(&g);
        }
        conv
    }

    /// Muat layar obrolan untuk karakter (dipanggil saat route berubah).
    pub fn load_chat(&self, char_id: &str) {
        if self.chat_char.get() == char_id && !self.chat_msgs.get().is_empty() {
            return;
        }
        self.chat_char.set(char_id.into());
        self.chat_hint.set(false);
        self.chat_partial.set(String::new());
        let conv = self.ensure_chat_conv(char_id);
        let msgs = self.store.messages_of(&conv.id).unwrap_or_default();
        self.chat_conv.set(Some(conv));
        self.chat_msgs.set(msgs);
        self.chat_status.set(String::new());
        self.daily_streak_if_eligible();
    }

    /// Bonus streak harian bila hari ini belum aktif (sekali per hari).
    pub fn daily_streak_if_eligible(&self) {
        let today = today_utc();
        let p = self
            .store
            .progress(None)
            .unwrap_or_else(|_| levels::progress_at(None));
        let (_, eligible) = levels::today_progress(&p, &today);
        if eligible {
            let (p2, _) = levels::apply_activity(&p, levels::Activity::DailyStreak, &today, true);
            let _ = self.store.save_progress(&p2);
            self.progress.set(p2);
            self.notify(format!("Streak harian: {} hari!", self.progress.get().streak_days));
        }
    }

    /// Kirim pesan pengguna dan hasilkan balasan (streaming bertahap).
    pub fn send_chat(&self) {
        if self.chat_busy.get() {
            return;
        }
        let Some(conv) = self.chat_conv.get() else { return };
        let text = self.chat_draft.get().trim().to_string();
        if text.is_empty() {
            return;
        }
        self.chat_draft.set(String::new());
        self.chat_busy.set(true);

        let now = now_ms();
        let user_msg = Message {
            id: new_id(),
            conversation_id: conv.id.clone(),
            role: "user".into(),
            content: text.clone(),
            audio_path: None,
            tokens: estimate_tokens(&text),
            created_at: now,
        };
        let _ = self.store.add_message(&user_msg);
        self.chat_msgs.update(|v| v.push(user_msg.clone()));
        self.award(None, levels::Activity::MessageSent);
        self.award(Some(&conv.character_id), levels::Activity::MessageSent);

        // R3: ekstrak ingatan dari pesan pengguna.
        let mems_existing = self
            .store
            .memories_of(&conv.character_id)
            .unwrap_or_default();
        for e in memory::extract_memories(&text) {
            if !memory::is_duplicate(&e.content, &mems_existing) {
                let _ = self.store.put_memory(&Memory {
                    id: new_id(),
                    character_id: conv.character_id.clone(),
                    content: e.content,
                    source_message_id: Some(user_msg.id.clone()),
                    importance: e.importance.clamp(1, 5),
                    created_at: now_ms(),
                });
            }
        }

        // Ringkasan otomatis ketika percakapan panjang (PRD Core Features).
        let count = self.store.message_count(&conv.id).unwrap_or(0);
        if count >= 18 && conv.summary.is_empty() {
            let all = self.store.messages_of(&conv.id).unwrap_or_default();
            let s = chat::summarize(&all);
            let mut c2 = conv.clone();
            c2.summary = s;
            let _ = self.store.put_conversation(&c2);
        }
        if count == 5 {
            self.chat_hint.set(true);
        }

        // Balasan: pilih mesin (llama lokal bila aktif, selain itu persona).
        let char = self
            .store
            .character(&conv.character_id)
            .ok()
            .flatten()
            .expect("karakter hilang");
        let all_mems = self
            .store
            .memories_of(&conv.character_id)
            .unwrap_or_default();
        let relevant: Vec<Memory> = memory::top_memories(&all_mems, &text, 8)
            .into_iter()
            .cloned()
            .collect();
        let turn = self.chat_msgs.get().len();

        let use_llama = self.chat_engine.get() == "llama";
        let port: u16 = self.port_input.get().parse().unwrap_or(llama::DEFAULT_PORT);

        let (ctx_chat, ctx_partial, ctx_busy, ctx_status) = (
            self.chat_msgs.clone(),
            self.chat_partial.clone(),
            self.chat_busy.clone(),
            self.chat_status.clone(),
        );
        let conv2 = conv.clone();
        let store = self.store.clone();
        let history: Vec<(String, String)> = self
            .chat_msgs
            .get()
            .iter()
            .rev()
            .take(10)
            .rev()
            .filter(|m| m.role != "system")
            .map(|m| {
                (
                    if m.role == "user" { "user" } else { "assistant" }.to_string(),
                    m.content.clone(),
                )
            })
            .collect();

        spawn(async move {
            let reply: Result<String, String> = if use_llama {
                let body = llama::chat_request_json(
                    &format!(
                        "Kamu {} — {}. Gaya bicara: {}. Jawab singkat, hangat, dalam bahasa Indonesia.",
                        char.name, char.backstory, char.speech_style
                    ),
                    &history
                        .iter()
                        .map(|(r, c)| (r.as_str(), c.as_str()))
                        .collect::<Vec<_>>(),
                    &text,
                    0.8,
                );
                ctx_status.set("menunggu llama-server…".into());
                match transcendence::http::send(
                    transcendence::http::Request::new("POST", &llama::endpoint(port))
                        .header("Content-Type", "application/json")
                        .body(&body)
                        .timeout(std::time::Duration::from_secs(180)),
                )
                .await
                {
                    Ok(r) if r.ok() => llama::parse_chat_reply(&r.body)
                        .ok_or_else(|| "balasan llama kosong".into()),
                    Ok(r) => Err(format!("llama-server: HTTP {}", r.status)),
                    Err(e) => Err(format!("llama-server tidak merespons: {e}")),
                }
            } else {
                Ok(chat::generate_reply(&char, &text, &relevant, turn))
            };

            match reply {
                Ok(full) => {
                    ctx_status.set(String::new());
                    // Aliran bertahap: tampilkan potongan demi potongan.
                    for chunk in chat::chunk_stream(&full, 3) {
                        ctx_partial.update(|s| {
                            if !s.is_empty() {
                                s.push(' ');
                            }
                            s.push_str(&chunk);
                        });
                        time::sleep(45).await;
                    }
                    let tk = estimate_tokens(&full);
                    let msg = Message {
                        id: new_id(),
                        conversation_id: conv2.id.clone(),
                        role: "character".into(),
                        content: full,
                        audio_path: None,
                        tokens: tk,
                        created_at: now_ms(),
                    };
                    let _ = store.add_message(&msg);
                    ctx_msgs_update(&ctx_chat, msg);
                    ctx_partial.set(String::new());
                }
                Err(e) => {
                    ctx_status.set(e);
                    // R1: selalu ada balasan — jatuh ke persona.
                    let full = chat::generate_reply(&char, &text, &relevant, turn);
                    let msg = Message {
                        id: new_id(),
                        conversation_id: conv2.id.clone(),
                        role: "character".into(),
                        content: full,
                        audio_path: None,
                        tokens: 1,
                        created_at: now_ms(),
                    };
                    let _ = store.add_message(&msg);
                    ctx_msgs_update(&ctx_chat, msg);
                }
            }
            ctx_busy.set(false);
        });
    }

    // ---- suara (R4) ---------------------------------------------------------

    /// Ucapkan teks dengan suara sesuai karakter (Web Speech API di webview;
    /// lokal penuh — tidak ada audio yang dikirim ke mana pun).
    pub fn speak(&self, char: &Character, text: &str) {
        let style = chat::persona::style(&char.speech_style);
        let (mut pitch, mut rate) = (style.voice_pitch, style.voice_rate);
        if let Some((_, _, p, r)) =
            VOICES.iter().find(|v| v.0 == char.voice_id)
        {
            pitch *= *p;
            rate *= *r;
        }
        let code = format!(
            "if (!('speechSynthesis' in window)) return 'tidak tersedia';\
             const u = new SpeechSynthesisUtterance({});\
             u.lang = 'id-ID'; u.pitch = {}; u.rate = {};\
             speechSynthesis.cancel(); speechSynthesis.speak(u); return 'ok';",
            js::quote(text),
            (pitch * 100.0).round() / 100.0,
            (rate * 100.0).round() / 100.0,
        );
        let status = self.chat_status.clone();
        spawn(async move {
            match js::eval(&code).await {
                Ok(s) if s == "ok" => {}
                Ok(_) => status.set("Suara tidak tersedia di perangkat ini.".into()),
                Err(e) => status.set(format!("Suara gagal: {e}")),
            }
        });
    }

    /// Dengar pengguna (STT lokal): desktop → arecord + whisper bila
    /// terpasang; hasil mengisi kotak teks.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn listen(&self, secs: u32, model_path: Option<String>) {
        let tools = self
            .tools
            .borrow_mut()
            .get_or_insert_with(mirai_core::speech::VoiceTools::detect)
            .clone();
        let status = self.chat_status.clone();
        let draft = self.chat_draft.clone();
        let busy = self.chat_busy.clone();
        status.set("Merekam…".into());
        let (tx, rx) = transcendence::task::oneshot::<Result<String, String>>();
        std::thread::spawn(move || {
            let tmp = std::env::temp_dir().join(format!("mirai-rek-{}.wav", now_ms()));
            let res = tools
                .record(&tmp, secs)
                .and_then(|_| {
                    let m = model_path.ok_or("paket suara (whisper) belum dipilih di Pusat Data".to_string())?;
                    tools.transcribe(&m, &tmp)
                });
            let _ = std::fs::remove_file(&tmp);
            let _ = tx.send(res);
        });
        spawn(async move {
            if let Ok(res) = rx.await {
                match res {
                    Ok(t) if !t.is_empty() => draft.set(t),
                    Ok(_) => status.set("Tidak ada suara terdeteksi.".into()),
                    Err(e) => status.set(e),
                }
            }
            busy.set(false);
        });
    }

    #[cfg(target_arch = "wasm32")]
    #[allow(dead_code)] // dipanggil dari tombol mikrofon yang hanya ada di desktop
    pub fn listen(&self, _secs: u32, _model: Option<String>) {
        self.chat_status
            .set("Dengarkan (STT) tersedia di aplikasi desktop dengan paket whisper.".into());
    }

    // ---- studio ------------------------------------------------------------

    /// Simpan karakter dari form studio. Mengembalikan id.
    pub fn save_character(&self) -> Result<String, String> {
        let f = self.st_form.get();
        if f.name.trim().is_empty() {
            return Err("Nama wajib diisi.".into());
        }
        let editing = self.st_editing.get();
        let existing = if editing.is_empty() {
            None
        } else {
            self.store.character(&editing).ok().flatten()
        };
        let avatar = existing.as_ref().and_then(|c| c.avatar_path.clone());
        let now = now_ms();
        let c = Character {
            id: existing.as_ref().map(|c| c.id.clone()).unwrap_or_else(new_id),
            name: f.name.trim().to_string(),
            avatar_path: avatar,
            traits: f
                .traits
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            speech_style: f.style.clone(),
            backstory: f.backstory.trim().to_string(),
            greeting: if f.greeting.trim().is_empty() {
                format!("Halo! Aku {}.", f.name.trim())
            } else {
                f.greeting.trim().to_string()
            },
            voice_id: f.voice.clone(),
            is_adult: f.adult,
            tags: f
                .tags
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            builtin: existing.as_ref().map(|c| c.builtin).unwrap_or(false),
            created_at: existing.as_ref().map(|c| c.created_at).unwrap_or(now),
        };
        let id = c.id.clone();
        self.store
            .put_character(&c)
            .map_err(|e| e.to_string())?;
        if existing.is_none() {
            self.award(None, levels::Activity::NewCharacter);
            self.notify("Karakter baru masuk rak!".into());
        } else {
            self.notify("Perubahan disimpan.".into());
        }
        self.load_rack();
        Ok(id)
    }

    /// Pratinjau 3 balasan (Studio).
    pub fn preview(&self) {
        let f = self.st_form.get();
        if f.name.trim().is_empty() {
            self.st_preview.set(vec![]);
            return;
        }
        let c = Character {
            id: "preview".into(),
            name: f.name.trim().to_string(),
            avatar_path: None,
            traits: vec![],
            speech_style: f.style.clone(),
            backstory: f.backstory.clone(),
            greeting: String::new(),
            voice_id: f.voice.clone(),
            is_adult: f.adult,
            tags: vec![],
            builtin: false,
            created_at: 0,
        };
        self.st_preview
            .set(chat::preview_replies(&c, "halo, aku ingin mengobrol dengamu", 3));
    }

    // ---- rak ---------------------------------------------------------------

    pub fn load_rack(&self) {
        let mut v = self.store.characters().unwrap_or_default();
        // Karakter bawaan di atas, sisanya terbaru dulu.
        v.sort_by(|a, b| b.builtin.cmp(&a.builtin).then(b.created_at.cmp(&a.created_at)));
        self.rack_chars.set(v);
    }

    /// Hapus karakter beserta datanya (PRD: hapus data per karakter).
    pub fn delete_character(&self, id: &str) {
        // Hapus berkas aset di disk (desktop).
        if let Some(root) = &self.files_root {
            for i in self.store.images_of(id).unwrap_or_default() {
                let _ = std::fs::remove_file(root.join(&i.file_path));
            }
        }
        let _ = self.store.delete_character(id);
        self.load_rack();
        self.notify("Karakter dan datanya dihapus.".into());
    }

    // ---- ingatan -----------------------------------------------------------

    pub fn load_memories(&self, char_id: &str) {
        self.mem_char.set(char_id.into());
        self.mem_edit.set((String::new(), String::new()));
        let v = self.store.memories_of(char_id).unwrap_or_default();
        self.mem_list.set(v);
    }

    // ---- cerita (R6) -------------------------------------------------------

    /// Mulai cerita baru dari templat (karakter: obrolan aktif atau yang
    /// pertama di rak).
    pub fn start_story(&self, template_id: &str) {
        let char_id = {
            let cc = self.chat_char.get();
            if cc.is_empty() {
                self.rack_first_id()
            } else {
                cc
            }
        };
        let now = now_ms();
        let conv = Conversation {
            id: new_id(),
            character_id: char_id.clone(),
            title: "Cerita".into(),
            mode: "story".into(),
            summary: String::new(),
            last_message_at: now,
        };
        let _ = self.store.put_conversation(&conv);
        let char_name = self
            .store
            .character(&char_id)
            .ok()
            .flatten()
            .map(|c| c.name)
            .unwrap_or_else(|| "Sahabat".into());
        let nodes = story::build_tree(&conv.id, template_id, &char_name, hash_seed(&conv.id), now);
        for n in &nodes {
            let _ = self.store.put_node(n);
        }
        self.story_conv.set(Some(conv));
        self.story_nodes.set(nodes);
        self.notify("Cerita dimulai — pilih cabangmu!".into());
    }

    fn rack_first_id(&self) -> String {
        self.store
            .characters()
            .ok()
            .and_then(|v| v.first().map(|c| c.id.clone()))
            .unwrap_or_else(|| "builtin-aria".into())
    }

    /// Muat sesi cerita (lanjutkan yang terakhir, atau buka tertentu).
    pub fn load_story(&self, conv_id: Option<&str>) {
        let conv = match conv_id {
            Some(id) => self.store.conversation(id).ok().flatten(),
            None => self
                .store
                .recent_conversations(50)
                .unwrap_or_default()
                .into_iter()
                .find(|c| c.mode == "story"),
        };
        if let Some(c) = conv {
            let nodes = self.store.nodes_of(&c.id).unwrap_or_default();
            if !nodes.is_empty() {
                self.story_conv.set(Some(c));
                self.story_nodes.set(nodes);
                return;
            }
        }
        self.story_conv.set(None);
        self.story_nodes.set(Vec::new());
    }

    /// Ambil pilihan pada simpul aktif.
    pub fn choose_branch(&self, node_id: &str, idx: i64) {
        let _ = self.store.set_chosen(node_id, idx);
        let nodes = self.story_nodes.get();
        if let Some(n) = nodes.iter().find(|n| n.id == node_id) {
            self.award(None, levels::Activity::StoryChoice);
            if let Some(child) = story::child_of(&nodes, n, idx) {
                if story::reached_end(child) {
                    self.award(None, levels::Activity::StoryCompleted);
                    self.notify("Cerita selesai — epilog tercapai!".into());
                }
            }
        }
        // Sinkronkan dari store agar peta cabang akurat.
        if let Some(c) = self.story_conv.get_untracked() {
            let fresh = self.store.nodes_of(&c.id).unwrap_or_default();
            self.story_nodes.set(fresh);
        }
    }

    // ---- galeri (R5) -------------------------------------------------------

    /// Buat gambar dari deskripsi; berkas PNG tersimpan di disk (desktop).
    pub fn generate_image(&self, char_id: &str) -> Result<(), String> {
        let prompt = self.gal_prompt.get().trim().to_string();
        if prompt.is_empty() {
            return Err("Tulis dulu deskripsi gambarnya.".into());
        }
        let name = self
            .store
            .character(char_id)
            .ok()
            .flatten()
            .map(|c| c.name)
            .unwrap_or_default();
        let scene = imagegen::Scene::generate(&prompt, &name, 480, 320);
        let rel = format!("gallery/{}.png", new_id());
        if let Some(root) = &self.files_root {
            imagegen::save_png(&scene, &root.join(&rel))?;
        }
        let item = ImageItem {
            id: new_id(),
            character_id: char_id.into(),
            prompt: prompt.clone(),
            file_path: rel,
            created_at: now_ms(),
        };
        self.store.put_image(&item).map_err(|e| e.to_string())?;
        self.gal_prompt.set(String::new());
        self.load_gallery(char_id);
        self.award(None, levels::Activity::ImageGenerated);
        Ok(())
    }

    pub fn load_gallery(&self, char_id: &str) {
        self.gal_char.set(char_id.into());
        let v = self.store.images_of(char_id).unwrap_or_default();
        self.gal_items.set(v);
    }

    /// Jadikan avatar: simpan prompt adegan di avatar_path (awalan
    /// `prompt:`) — tampilan avatar dirender CSS dari seed yang sama.
    pub fn use_as_avatar(&self, item: &ImageItem) {
        if let Some(mut c) = self.store.character(&item.character_id).ok().flatten() {
            c.avatar_path = Some(format!("prompt:{}", item.prompt));
            let _ = self.store.put_character(&c);
            self.notify("Avatar diperbarui.".into());
        }
    }

    /// Jadikan latar obrolan (disimpan di settings per karakter).
    pub fn use_as_background(&self, item: &ImageItem) {
        let key = format!("latar_{}", item.character_id);
        self.pref(&key, &item.prompt);
        self.notify("Latar obrolan dipasang.".into());
    }

    /// Prompt latar obrolan untuk karakter (kosong bila tidak dipasang).
    pub fn background_of(&self, char_id: &str) -> Option<String> {
        self.store.setting(&format!("latar_{char_id}"))
            .ok()
            .flatten()
            .filter(|s| !s.is_empty())
    }

    // ---- pusat data --------------------------------------------------------

    pub fn load_packs(&self) {
        let v = self.store.packs().unwrap_or_default();
        self.packs.set(v);
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn add_pack(&self, kind: &str, name: &str, path: &str) -> Result<(), String> {
        if path.trim().is_empty() {
            return Err("Path berkas wajib diisi.".into());
        }
        let meta = std::fs::metadata(path.trim()).map_err(|e| format!("berkas tidak terbaca: {e}"))?;
        let p = ModelPack {
            id: new_id(),
            kind: kind.into(),
            name: if name.trim().is_empty() {
                std::path::Path::new(path.trim())
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "paket".into())
            } else {
                name.trim().to_string()
            },
            file_path: path.trim().to_string(),
            size_bytes: meta.len() as i64,
            installed_at: now_ms(),
        };
        self.store.put_pack(&p).map_err(|e| e.to_string())?;
        self.load_packs();
        self.notify("Paket model terpasang.".into());
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn add_pack(&self, _kind: &str, _name: &str, _path: &str) -> Result<(), String> {
        Err("Pengelolaan paket tersedia di aplikasi desktop.".into())
    }

    pub fn delete_pack(&self, id: &str) {
        let _ = self.store.delete_pack(id);
        self.load_packs();
    }

    /// Ekspor seluruh data ke satu arsip ZIP (R8) — desktop.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn export_archive(&self) -> Result<String, String> {
        let root = self.files_root.as_ref().ok_or("folder data tidak ada")?;
        let dump = self.store.dump().map_err(|e| e.to_string())?;
        // Kumpulkan berkas aset yang benar-benar ada.
        let mut rels: Vec<String> = Vec::new();
        for c in &dump.characters {
            if let Some(a) = &c.avatar_path {
                if !a.starts_with("prompt:") && !a.is_empty() {
                    rels.push(a.clone());
                }
            }
        }
        for i in &dump.images {
            rels.push(i.file_path.clone());
        }
        let files = vault::collect_files(root, &rels);
        let bytes = vault::build_archive(&dump, files, env!("CARGO_PKG_VERSION"));
        let out = root.join(format!("arsip-miraimirror-{}.zip", today_utc()));
        std::fs::write(&out, &bytes).map_err(|e| format!("tulis arsip gagal: {e}"))?;
        let info = format!("{} · {}", out.display(), model::format_bytes(bytes.len() as i64));
        self.export_info.set(info.clone());
        self.notify("Arsip ekspor siap — lihat Pusat Data.".into());
        Ok(info)
    }

    #[cfg(target_arch = "wasm32")]
    pub fn export_archive(&self) -> Result<String, String> {
        Err("Ekspor arsip tersedia di aplikasi desktop.".into())
    }

    /// Impor arsip: seluruh data DITUKAR dengan isi arsip — desktop.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn import_archive(&self, path: &str) -> Result<String, String> {
        let root = self.files_root.as_ref().ok_or("folder data tidak ada")?;
        let bytes = std::fs::read(path.trim())
            .map_err(|e| format!("arsip tidak terbaca: {e}"))?;
        let imp = vault::parse_archive(&bytes)?;
        self.store.restore(&imp.dump).map_err(|e| e.to_string())?;
        let n = vault::write_files(root, &imp.files)?;
        state::ensure_seed(self.store.as_ref()).map_err(|e| e.to_string())?;
        self.load_rack();
        self.load_packs();
        let _ = self.store.progress(None);
        self.progress.set(
            self.store.progress(None).unwrap_or_else(|_| levels::progress_at(None)),
        );
        Ok(format!("Impor selesai: {} karakter, {} berkas aset.",
            imp.dump.characters.len(), n))
    }

    #[cfg(target_arch = "wasm32")]
    pub fn import_archive(&self, _path: &str) -> Result<String, String> {
        Err("Impor arsip tersedia di aplikasi desktop.".into())
    }

    // ---- llama-server (desktop) --------------------------------------------

    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_llama(&self) {
        let gguf = self
            .packs
            .get()
            .iter()
            .find(|p| p.kind == "text")
            .map(|p| p.file_path.clone());
        let Some(gguf) = gguf else {
            self.llama_status.set("belum-ada-paket".into());
            return;
        };
        let Some(bin) = mirai_core::llama::find_llama_server() else {
            self.llama_status.set("tidak-ada-biner".into());
            return;
        };
        let port: u16 = self.port_input.get().parse().unwrap_or(llama::DEFAULT_PORT);
        match mirai_core::llama::LlamaServer::start(&bin, &gguf, port, 2048) {
            Ok(srv) => {
                *self.llama.borrow_mut() = Some(srv);
                self.llama_status.set("ready".into());
                self.chat_engine.set("llama".into());
                self.notify("llama-server lokal menyala — obrolan memakai paket teks.".into());
            }
            Err(e) => {
                self.llama_status.set(format!("gagal: {e}"));
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn stop_llama(&self) {
        if let Some(s) = self.llama.borrow_mut().take() {
            let mut s = s;
            s.stop();
        }
        self.llama_status.set("off".into());
        self.chat_engine.set("persona".into());
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn llama_alive(&self) -> bool {
        self.llama.borrow_mut().as_mut().map(|s| s.is_alive()).unwrap_or(false)
    }

    #[cfg(target_arch = "wasm32")]
    pub fn start_llama(&self) {
        self.llama_status
            .set("Jalankan llama-server hanya di aplikasi desktop.".into());
    }

    #[cfg(target_arch = "wasm32")]
    pub fn stop_llama(&self) {
        self.llama_status.set("off".into());
        self.chat_engine.set("persona".into());
    }

    // ---- util ---------------------------------------------------------------

    /// Ukuran data karakter di disk (desktop) — transparansi ruang.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn char_disk_size(&self, id: &str) -> i64 {
        let Some(root) = &self.files_root else { return 0 };
        let mut total = 0i64;
        for i in self.store.images_of(id).unwrap_or_default() {
            total += vault::file_size(&root.join(&i.file_path).to_string_lossy());
        }
        if let Some(Some(a)) = self
            .store
            .character(id)
            .ok()
            .flatten()
            .map(|c| c.avatar_path)
        {
            if !a.starts_with("prompt:") && !a.is_empty() {
                total += vault::file_size(&root.join(a).to_string_lossy());
            }
        }
        total
    }

    #[cfg(target_arch = "wasm32")]
    pub fn char_disk_size(&self, _id: &str) -> i64 {
        0
    }
}

fn ctx_msgs_update(s: &Signal<Vec<Message>>, m: Message) {
    s.update(|v| v.push(m));
}

/// Seed deterministik dari string (untuk pohon cerita).
pub fn hash_seed(s: &str) -> u64 {
    imagegen::hash64(s)
}
