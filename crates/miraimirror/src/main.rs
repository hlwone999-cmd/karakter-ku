// MiraiMirror — aplikasi karakter AI lokal di atas Transcendence Framework.
//
// PRD: R1 ngobrol instan · R2 studio karakter · R3 ingatan · R4 chat suara
// · R5 galeri gambar · R6 cerita bercabang · R7 level · R8 ekspor/impor
// · R9 paket model lokal. Seluruh data lokal (SQLite), tanpa server.

mod screens;
mod state;
mod ui;

use state::{Ctx, APP_ID};
use transcendence::prelude::*;

const CSS: &str = r#"
:root {
  --bg: #07080B; --surface: #0E1015; --card: #13161C; --card-hi: #1B1F27;
  --card-top: #252A34; --line: #272C36; --line-soft: #1D2129;
  --ink: #F5F7FB; --muted: #A6AEBD; --dim: #6E7685;
  --accent: #2F6BFF; --accent-text: #6EA8FF; --accent-soft: rgba(47,107,255,.16);
  --good: #4ADE9F; --red: #FF8A86; --radius: 16px;
}
.tema-terang {
  --bg: #FFFFFF; --surface: #F4F6FA; --card: #FFFFFF; --card-hi: #F2F5FA;
  --card-top: #E6EBF3; --line: #E2E7EF; --line-soft: #ECEFF5;
  --ink: #0D1321; --muted: #5A6475; --dim: #8790A0;
  --accent: #2563EB; --accent-text: #1F56D6; --accent-soft: rgba(37,99,235,.12);
}
.kontras { --ink: #FFFFFF; --muted: #D6DCE6; --line: #4A5364; }
.tema-terang.kontras { --ink: #000000; --muted: #333B49; --line: #909AA9; }

* { box-sizing: border-box; }
html, body { margin: 0; padding: 0; }
body { background: var(--bg); color: var(--ink); font-family: system-ui, sans-serif; }
.app { display: flex; min-height: 100vh; }

/* Sidebar (desktop) */
.side { width: 220px; padding: 18px 14px; border-right: 1px solid var(--line-soft);
  position: sticky; top: 0; height: 100vh; display: flex; flex-direction: column; gap: 6px; }
.brand { font-weight: 700; font-size: 1.15em; letter-spacing: .3px; margin: 4px 8px 2px; }
.brand-sub { color: var(--dim); font-size: .78em; margin: 0 8px 14px; }
.side a { display: block; padding: 9px 14px; border-radius: 999px; color: var(--muted);
  text-decoration: none; font-size: .92em; font-weight: 600; }
.side a.aktif { background: var(--accent); color: #fff; }
.side a:hover { background: var(--card-hi); }
.side-foot { margin-top: auto; color: var(--dim); font-size: .72em; padding: 0 10px; }

/* Konten */
.page { flex: 1; padding: 26px clamp(14px, 4vw, 42px); max-width: 1060px; margin: 0 auto; }
.stack { display: flex; flex-direction: column; gap: 14px; }
.stack-sm { display: flex; flex-direction: column; gap: 10px; }
.page-head { display: flex; align-items: baseline; gap: 12px; flex-wrap: wrap; margin: 4px 0 8px; }
.page-title { font-size: 1.45em; font-weight: 700; }
.page-sub { color: var(--muted); font-size: .9em; flex: 1; min-width: 200px; }
.field.inline { min-width: 240px; }

/* Kartu */
.card { background: var(--card); border: 1px solid var(--line-soft);
  border-radius: var(--radius); padding: 16px 18px; }
.card-t { font-weight: 700; font-size: 1.02em; margin-bottom: 6px; }
.card-s { color: var(--muted); font-size: .88em; line-height: 1.5; margin: 4px 0; }
.card-s.mono { font-family: ui-monospace, monospace; font-size: .8em; }

/* Hero beranda */
.hero { background: linear-gradient(135deg, #1C3FAA, #2F6BFF); color: #fff;
  border-radius: 20px; padding: 22px; box-shadow: 0 10px 30px -10px rgba(47,107,255,.5); }
.hero-chip { display: inline-block; background: rgba(255,255,255,.18); color: #fff;
  font-size: .68em; font-weight: 700; letter-spacing: 1.2px; padding: 4px 10px;
  border-radius: 999px; margin-bottom: 10px; }
.hero-t { font-size: 1.5em; font-weight: 700; }
.hero-s { opacity: .92; font-size: .92em; margin: 4px 0 12px; }

/* Bar XP */
.xp-track { background: var(--card-top); border-radius: 999px; height: 10px; overflow: hidden; }
.hero .xp-track { background: rgba(255,255,255,.25); }
.xp-fill { background: var(--good); height: 100%; border-radius: 999px; transition: width .4s; }
.mini-xp { display: flex; align-items: center; gap: 10px; padding: 4px 2px; }
.mini-xp .xp-track { flex: 1; }

/* Chip & badge */
.chip { display: inline-block; background: var(--card-hi); color: var(--muted);
  font-size: .74em; font-weight: 600; padding: 3px 10px; border-radius: 999px; margin: 2px 4px 2px 0; }
.chip.accent { background: var(--accent-soft); color: var(--accent-text); }
.chip-row { margin: 6px 0; }

/* Tombol */
.btn { border: 0; cursor: pointer; font-family: inherit; font-weight: 600;
  font-size: .88em; padding: 9px 16px; border-radius: 999px; background: var(--card-hi);
  color: var(--ink); }
.btn:hover { filter: brightness(1.15); }
.btn.primary { background: var(--accent); color: #fff; }
.btn.danger { background: rgba(239,68,68,.16); color: var(--red); }
.btn.ghost { background: transparent; border: 1px solid var(--line); color: var(--ink); }
.btn.tiny { font-size: .72em; padding: 4px 10px; }
.btn.big { font-size: 1.05em; padding: 13px 26px; }
.btn-row { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 8px; }
.btn:disabled { opacity: .5; cursor: wait; }

/* Form */
.field { margin: 8px 0; }
.label-sm { color: var(--muted); font-size: .74em; font-weight: 600;
  letter-spacing: .8px; text-transform: uppercase; margin-bottom: 4px; }
.input { width: 100%; background: var(--surface); color: var(--ink);
  border: 1px solid var(--line-soft); border-radius: 12px; padding: 10px 12px;
  font-family: inherit; font-size: .92em; }
.input.area { resize: vertical; min-height: 44px; }
.check-row { display: flex; align-items: center; gap: 10px; margin: 8px 0; }
select.input option.picked { font-weight: 700; }
input[type="range"] { width: 100%; accent-color: var(--accent); }

/* Obrolan */
.chat-page { display: flex; flex-direction: column; min-height: calc(100vh - 60px); }
.chat-head { display: flex; align-items: center; gap: 12px; padding-bottom: 12px;
  border-bottom: 1px solid var(--line-soft); margin-bottom: 10px; flex-wrap: wrap; }
.head-info { flex: 1; min-width: 160px; }
.head-t { font-weight: 700; font-size: 1.1em; }
.head-s { color: var(--muted); font-size: .8em; }
.chat-area { position: relative; flex: 1; }
.chat-bg { position: absolute; inset: 0; opacity: .18; pointer-events: none;
  border-radius: var(--radius); overflow: hidden; }
.chat-scroll { position: relative; display: flex; flex-direction: column; gap: 10px;
  max-height: calc(100vh - 260px); overflow-y: auto; padding: 6px 2px 14px; }
.bubble-row { display: flex; flex-direction: column; align-items: flex-start; gap: 4px; }
.bubble { max-width: min(78%, 560px); padding: 10px 14px; border-radius: 16px;
  font-size: .95em; line-height: 1.55; white-space: pre-line; }
.b-user { background: var(--accent); color: #fff; align-self: flex-end; }
.b-char { background: var(--card); border: 1px solid var(--line-soft); }
.bubble.typing { color: var(--muted); font-style: italic; }
.adult-note { background: rgba(239,68,68,.1); color: var(--red); font-size: .8em;
  padding: 8px 12px; border-radius: 12px; }
.status-line { color: var(--accent-text); font-size: .8em; padding: 4px 2px; }
.input-row { display: flex; gap: 8px; align-items: flex-end; padding-top: 10px;
  border-top: 1px solid var(--line-soft); }
.input-row .input.area { flex: 1; }

/* Art prosedural */
.art-canvas { position: relative; width: 100%; height: 100%; overflow: hidden;
  border-radius: inherit; }
.art-orb, .art-sun, .art-suncore, .art-star, .art-poly, .art-rect { position: absolute; }
.art-orb { border-radius: 50%; }
.art-sun { border-radius: 50%; opacity: .35; }
.art-suncore { border-radius: 50%; background: #FFF7E0; opacity: .9; }
.art-star { border-radius: 50%; background: #fff; opacity: .85; }
.scene, .thumb { position: relative; width: 100%; aspect-ratio: 3/2; border-radius: var(--radius); overflow: hidden; }
.avatar { position: relative; border-radius: 18px; overflow: hidden; flex-shrink: 0; }
.avatar.size-64 { width: 64px; height: 64px; }
.avatar.size-96 { width: 96px; height: 96px; }
.avatar .art-canvas { aspect-ratio: 1/1; }
.art-initials { position: absolute; inset: 0; display: flex; align-items: center;
  justify-content: center; font-size: 1.6em; font-weight: 700; color: var(--accent);
  text-shadow: 0 1px 8px rgba(0,0,0,.35); }
.chat-wrap { display: none; }

/* Rak & galeri */
.grid-2 { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 14px; }
.char-row { display: flex; align-items: center; gap: 12px; }
.gal-item { background: var(--card); border: 1px solid var(--line-soft);
  border-radius: var(--radius); padding: 12px; }
.gal-prompt { color: var(--muted); font-size: .8em; margin: 8px 0 2px; }

/* Baris umum */
.row-item { display: flex; align-items: center; gap: 10px; padding: 8px 4px;
  border-bottom: 1px solid var(--line-soft); cursor: pointer; flex-wrap: wrap; }
.row-item:last-child { border-bottom: 0; }
.row-t { font-weight: 600; font-size: .95em; }
.row-s { color: var(--muted); font-size: .8em; flex: 1; min-width: 140px; }
.empty { text-align: center; padding: 40px 16px; color: var(--muted); }
.empty-ico { font-size: 2em; }
.empty-t { font-weight: 700; color: var(--ink); margin-top: 8px; }
.empty-s { font-size: .86em; margin-top: 4px; max-width: 420px; margin-left: auto; margin-right: auto; }

/* Cerita */
.story-body { white-space: pre-line; line-height: 1.65; font-size: 1.02em; }
.choice-list { display: flex; flex-direction: column; gap: 8px; }
.choice { background: var(--card-hi); border: 1px solid var(--line); border-radius: 12px;
  padding: 11px 14px; cursor: pointer; font-size: .95em; }
.choice:hover { background: var(--accent-soft); border-color: var(--accent); }
.map { display: flex; flex-direction: column; gap: 8px; }
.map-row { display: flex; align-items: center; gap: 10px; }
.map-depth { color: var(--dim); font-size: .74em; width: 52px; }
.map-chips { display: flex; gap: 6px; flex-wrap: wrap; }
.map-chip { width: 26px; height: 26px; border-radius: 8px; background: var(--card-top);
  color: var(--dim); display: flex; align-items: center; justify-content: center;
  font-size: .9em; }
.map-chip.on-path { background: var(--accent); color: #fff; }
.preview-list { display: flex; flex-direction: column; gap: 8px; margin: 10px 0; }

/* Memori */
.mem-content { line-height: 1.55; }

/* Toast */
.toast { position: fixed; bottom: 18px; right: 18px; background: var(--card-top);
  color: var(--ink); border: 1px solid var(--line); border-radius: 14px;
  padding: 12px 18px; font-size: .88em; box-shadow: 0 8px 30px rgba(0,0,0,.35);
  max-width: 320px; z-index: 50; }

/* Kunci & sambutan */
.lock { display: flex; align-items: center; justify-content: center; min-height: 100vh; }
.lock-card { background: var(--card); border: 1px solid var(--line-soft);
  border-radius: 24px; padding: 34px; max-width: 460px; width: 92%; display: flex;
  flex-direction: column; gap: 12px; }
.lock-t { font-size: 1.6em; font-weight: 700; }
.lock-s { color: var(--muted); font-size: .92em; line-height: 1.55; }
.welcome-list { display: flex; flex-direction: column; gap: 6px; margin: 8px 0; }

/* Nav bawah (mobile) */
.bottom { display: none; position: fixed; bottom: 0; left: 0; right: 0;
  background: #15181F; border-top: 1px solid #262B35; padding: 8px 6px calc(8px + env(safe-area-inset-bottom));
  justify-content: space-around; z-index: 40; }
.bottom a { color: #8A93A3; text-decoration: none; font-size: .68em; font-weight: 600;
  display: flex; flex-direction: column; align-items: center; gap: 2px; padding: 4px 10px;
  border-radius: 999px; }
.bottom a.aktif { background: var(--accent); color: #fff; }

@media (max-width: 760px) {
  .side { display: none; }
  .bottom { display: flex; }
  .page { padding: 16px 14px 90px; }
  .bubble { max-width: 88%; }
  .chat-scroll { max-height: calc(100vh - 300px); }
}
"#;

fn shell(content: impl IntoChildren) -> Node {
    let ctx = state::ctx();
    let light = ctx.light.get();
    let contrast = ctx.contrast.get();
    let scale = ctx.scale.get();
    let toast = ctx.toast.get();

    // Obrolan nav: karakter aktif atau bawaan pertama.
    let chat_path = {
        let c = ctx.chat_char.get();
        if c.is_empty() {
            "/chat/builtin-aria".to_string()
        } else {
            format!("/chat/{c}")
        }
    };

    let mut root = div()
        .class("app")
        .class_if("tema-terang", light)
        .class_if("kontras", contrast)
        .attr("style", format!("font-size:{scale}%"))
        .children(vec![
            aside().class("side").children(vec![
                div().class("brand").child("MiraiMirror"),
                div().class("brand-sub").child("karakter AI lokal · Transcendence"),
                link("/", "Beranda"),
                link(&chat_path, "Obrolan"),
                link("/rak", "Karakter"),
                link("/cerita", "Cerita"),
                link("/data", "Pusat Data"),
                link("/atur", "Pengaturan"),
                div().class("side-foot").child(
                    "100% offline · data di perangkat ini",
                ),
            ]),
            main_().class("page").child(content),
            nav().class("bottom").children(vec![
                link("/", "Beranda"),
                link(&chat_path, "Obrolan"),
                link("/rak", "Karakter"),
                link("/cerita", "Cerita"),
                link("/atur", "Atur"),
            ]),
        ]);
    if !toast.1.is_empty() {
        root = root.child(div().class("toast").child(toast.1));
    }
    root.into()
}

fn app() -> impl FnMut() -> Node {
    let ctx = Ctx::init();
    ctx.load_rack();
    ctx.load_packs();

    move || {
        // Gerbang kunci PIN.
        if ctx.pin_set() && !ctx.unlocked.get() {
            return shell(screens::lock(&ctx));
        }
        let path = transcendence::router::path();

        // Sambutan hanya sekali (langkah 1 user flow).
        if path == "/" && !ctx.saw_welcome() {
            return shell(screens::welcome(&ctx));
        }

        // Setiap route closure memegang salinan Rc<Ctx> sendiri.
        let c_home = ctx.clone();
        let c_chat = ctx.clone();
        let c_studio_new = ctx.clone();
        let c_studio_edit = ctx.clone();
        let c_rack = ctx.clone();
        let c_mem = ctx.clone();
        let c_story = ctx.clone();
        let c_gal = ctx.clone();
        let c_data = ctx.clone();
        let c_set = ctx.clone();

        let router = Router::new()
            .route("/", move |_| screens::home(&c_home).into())
            .route("/chat/:id", move |p| {
                let id = p.get("id").to_string();
                // Muat SEBELUM layar dirender (aturan sinyal framework).
                c_chat.load_chat(&id);
                screens::chat(&c_chat, &id).into()
            })
            .route("/studio", move |_| {
                if !c_studio_new.st_editing.get().is_empty() {
                    c_studio_new.st_editing.set(String::new());
                    c_studio_new.st_form.set(state::StudioForm::empty());
                    c_studio_new.st_preview.set(Vec::new());
                }
                screens::studio(&c_studio_new).into()
            })
            .route("/studio/:id", move |p| {
                let id = p.get("id").to_string();
                if c_studio_edit.st_editing.get() != id {
                    c_studio_edit.st_editing.set(id.clone());
                    if let Some(ch) = c_studio_edit.store.character(&id).ok().flatten() {
                        c_studio_edit.st_form.set(state::StudioForm::from(&ch));
                    }
                }
                screens::studio(&c_studio_edit).into()
            })
            .route("/rak", move |_| {
                c_rack.load_rack();
                screens::rack(&c_rack).into()
            })
            .route("/ingatan/:id", move |p| {
                let id = p.get("id").to_string();
                c_mem.load_memories(&id);
                screens::memories(&c_mem, &id).into()
            })
            .route("/cerita", move |_| screens::story(&c_story).into())
            .route("/galeri/:id", move |p| {
                let id = p.get("id").to_string();
                c_gal.load_gallery(&id);
                screens::gallery(&c_gal, &id).into()
            })
            .route("/data", move |_| {
                c_data.load_packs();
                screens::data_center(&c_data).into()
            })
            .route("/atur", move |_| screens::settings(&c_set).into())
            .fallback(|| ui::empty("404", "Halaman tidak ditemukan.").into());

        shell(router.view())  // Node masuk lewat IntoChildren
    }
}

fn main() {
    let config = Config::new("MiraiMirror")
        .app_id(APP_ID)
        .size(1000.0, 760.0)
        .css(CSS);
    transcendence::launch(config, app);
}
