// miraimirror — screens.rs: seluruh layar aplikasi (PRD bagian 4: User Flow).
//
// Semua layar fungsi biasa (&Ctx) -> Node. Handler memanggil
// `get_ctx()` saat diklik (thread-local) sehingga tidak perlu
// menangkap referensi — bebas 'static issue. Pemuatan data dilakukan route
// closure di main.rs SEBELUM layar dirender (aturan framework: jangan
// membaca lalu menulis sinyal yang sama dalam satu render pass).

use mirai_core::{chat::persona, levels, story, Character};
use transcendence::prelude::*;

use crate::state::{Ctx, VOICES};
use crate::state::ctx as get_ctx;
use crate::ui::*;

// ---------------------------------------------------------------------------
// 1) Beranda — streak, level, progres besok, lanjutkan cerita (R7)
// ---------------------------------------------------------------------------

pub fn home(ctx: &Ctx) -> Element {
    let p = ctx.progress.get();
    let (lvl, into, need) = levels::level_from_total(p.xp);
    let unlocks = levels::unlocks_for(lvl);
    let next = levels::next_unlock(lvl);

    let mut body = vec![
        div().class("hero").children(vec![
            div().class("hero-chip").child("MIRAIMIRROR · LOKAL"),
            div().class("hero-t").child(format!("Halo! Level {lvl} tercapai")),
            div().class("hero-s").child(format!(
                "{} XP menuju level {} · streak {} hari",
                need - into,
                lvl + 1,
                p.streak_days
            )),
            xp_bar(into, need),
        ]),
    ];

    // Kartu "progres besok" (PRD Core Features).
    body.push(card(vec![
        div().class("card-t").child("Progres besok"),
        match next {
            Some((lv, item)) => div().class("card-s").child(format!(
                "{into} XP lagi ke level {lv} → {item}"
            )),
            None => div().class("card-s")
                .child("Semua tingkatan terbuka. Kamu legenda lokal!"),
        },
        xp_bar(into, need),
    ]));

    // Lanjutkan cerita (langkah 8 user flow).
    let story_conv = ctx
        .store
        .recent_conversations(50)
        .unwrap_or_default()
        .into_iter()
        .find(|c| c.mode == "story");
    if story_conv.is_some() {
        body.push(card(vec![
            div().class("card-t").child("Lanjutkan cerita"),
            div().class("card-s").child(
                "Cabang terakhirmu masih menunggu keputusan berikutnya.",
            ),
            btn("Buka mode cerita", "primary", || {
                get_ctx().load_story(None);
                navigate("/cerita");
            }),
        ]));
    }

    // Obrolan terakhir.
    let recents: Vec<(String, String, String)> = ctx
        .store
        .recent_conversations(6)
        .unwrap_or_default()
        .iter()
        .map(|c| {
            let name = ctx
                .store
                .character(&c.character_id)
                .ok()
                .flatten()
                .map(|ch| ch.name)
                .unwrap_or_else(|| "?".into());
            (c.character_id.clone(), name, c.title.clone())
        })
        .collect();
    if !recents.is_empty() {
        let mut items = vec![div().class("card-t").child("Lanjutkan ngobrol")];
        for (cid, name, title) in recents {
            items.push(
                div()
                    .class("row-item")
                    .on_click(move || navigate(&format!("/chat/{cid}")))
                    .children(vec![
                        div().class("row-t").child(name),
                        div().class("row-s").child(title),
                    ]),
            );
        }
        body.push(card(items));
    }

    body.push(card(vec![
        div().class("card-t").child("Bikin karakter sendiri"),
        div().class("card-s").child(
            "Enam bagian: identitas, sifat, gaya bicara, latar cerita, suara, dan sapaan pembuka.",
        ),
        btn("Buka Studio Karakter", "ghost", || navigate("/studio")),
    ]));
    if !unlocks.is_empty() {
        let mut v = vec![div().class("card-t").child("Sudah terbuka")];
        for u in &unlocks {
            v.push(div().class("card-s").child(format!("✓ {u}")));
        }
        body.push(card(v));
    }
    div().class("stack").children(body)
}

// ---------------------------------------------------------------------------
// 2) Obrolan — streaming, ingatan, suara, latar (R1, R3, R4)
// ---------------------------------------------------------------------------

pub fn chat(ctx: &Ctx, char_id: &str) -> Element {
    let Some(c) = ctx.store.character(char_id).ok().flatten() else {
        return empty("Karakter tidak ditemukan", "Pilih karakter dari rak.");
    };

    // Konten dewasa dipagari saklar mode dewasa (batas aman PRD).
    if c.is_adult && !ctx.adult.get() {
        return empty(
            "Karakter dewasa terkunci",
            "Aktifkan Mode Dewasa di Pengaturan beserta konfirmasi usia.",
        );
    }

    let p = ctx.progress.get();
    let (lvl, into, need) = levels::level_from_total(p.xp);
    let msgs = ctx.chat_msgs.get();
    let partial = ctx.chat_partial.get();
    let busy = ctx.chat_busy.get();
    let hint = ctx.chat_hint.get();
    let status = ctx.chat_status.get();
    let draft = ctx.chat_draft.get();
    let engine = ctx.chat_engine.get();
    let char_level = ctx
        .store
        .progress(Some(char_id))
        .map(|pp| pp.level)
        .unwrap_or(1);

    let head = vec![
        avatar_view(&c, 64),
        div().class("head-info").children(vec![
            div().class("head-t").child(c.name.clone()),
            div().class("head-s").child(format!(
                "{} · karakter Lv {} · {}",
                persona::style_label(&c.speech_style),
                char_level,
                if engine == "llama" {
                    "mesin: paket teks lokal"
                } else {
                    "mesin: persona bawaan"
                }
            )),
        ]),
        btn("Ingatan", "ghost", {
            let id = c.id.clone();
            move || navigate(&format!("/ingatan/{id}"))
        }),
        btn("Galeri", "ghost", {
            let id = c.id.clone();
            move || navigate(&format!("/galeri/{id}"))
        }),
    ];

    let mut wrap_children = Vec::new();
    if c.is_adult {
        wrap_children.push(
            div().class("adult-note")
                .child("Konten dewasa aktif — ini simulasi; semua tokoh adalah fiksi."),
        );
    }
    if !status.is_empty() {
        wrap_children.push(div().class("status-line").child(status.clone()));
    }

    // Daftar pesan (dengan tombol dengar = chat suara R4).
    for m in &msgs {
        let role = m.role.clone();
        let content = m.content.clone();
        let mut bubble = div()
            .class(format!(
                "bubble {}",
                if role == "user" { "b-user" } else { "b-char" }
            ))
            .key(m.id.clone())
            .child(content.clone());
        if role == "character" {
            let c2 = c.clone();
            let text2 = content.clone();
            bubble = div().class("bubble-row").children(vec![
                bubble,
                button()
                    .class("btn tiny ghost")
                    .child("Dengar")
                    .on_click(move || {
                        let ct = get_ctx();
                        ct.award(None, levels::Activity::VoiceReply);
                        ct.speak(&c2, &text2);
                    }),
            ]);
        }
        wrap_children.push(bubble);
    }
    if busy {
        let shown = if partial.is_empty() { "…".to_string() } else { partial };
        wrap_children.push(
            div().class("bubble-row").children(vec![
                div().class("bubble b-char typing").child(shown),
            ]),
        );
    }

    // Kartu halus setelah 5 pesan (langkah 3 user flow).
    if hint {
        wrap_children.push(card(vec![
            div().class("card-t").child("Mau bikin karakter sendiri?"),
            div().class("card-s").child(
                "Kamu sudah semangat mengobrol — waktunya menciptakan teman ciptaanmu.",
            ),
            btn("Buka Studio", "primary", || navigate("/studio")),
            btn("Nanti saja", "ghost", || get_ctx().chat_hint.set(false)),
        ]));
    }

    // Kotak ketik + mikrofon + kirim.
    let mut input_row = vec![
        textarea()
            .class("input area")
            .attr("rows", "2")
            .attr("placeholder", "Tulis pesan… (Enter mengirim)")
            .child(draft.clone())
            .on_input(|v| get_ctx().chat_draft.set(v))
            .on_key(|k| {
                if k == "Enter" {
                    get_ctx().chat_draft.update(|d| {
                        while d.ends_with('\n') {
                            d.pop();
                        }
                    });
                    get_ctx().send_chat();
                }
            }),
    ];
    #[cfg(not(target_arch = "wasm32"))]
    {
        let model = ctx
            .packs
            .get()
            .iter()
            .find(|p| p.kind == "stt")
            .map(|p| p.file_path.clone());
        input_row.push(
            button()
                .class("btn ghost")
                .attr("title", "Rekam 5 detik → teks (whisper lokal)")
                .child("Mikrofon")
                .on_click(move || get_ctx().listen(5, model.clone())),
        );
    }
    input_row.push(
        button()
            .class("btn primary")
            .attr_value("disabled", busy)
            .child(if busy { "Menjawab…" } else { "Kirim" })
            .on_click(|| get_ctx().send_chat()),
    );
    wrap_children.push(div().class("input-row").children(input_row));

    // Header + area pesan (dengan latar opsional dari galeri).
    let mut area_children = Vec::new();
    if let Some(bp) = ctx.background_of(char_id) {
        let scene = mirai_core::imagegen::Scene::generate(&bp, &c.name, 480, 320);
        area_children.push(scene_view(&scene, "chat-bg", false));
    }
    area_children.push(div().class("chat-scroll").children(wrap_children));

    div().class("chat-page").children(vec![
        div().class("chat-head").children(head),
        div().class("chat-area").children(area_children),
        div().class("mini-xp").children(vec![
            chip_color(&format!("Lv {lvl}"), "accent"),
            xp_bar(into, need),
        ]),
    ])
}

// ---------------------------------------------------------------------------
// 3) Rak karakter — pencarian, tag, bawaan + buatan (Core Features)
// ---------------------------------------------------------------------------

pub fn rack(ctx: &Ctx) -> Element {
    let q = ctx.rack_q.get().to_lowercase();
    let adult_ok = ctx.adult.get();
    let chars: Vec<Character> = ctx
        .rack_chars
        .get()
        .iter()
        .filter(|c| {
            if c.is_adult && !adult_ok {
                return false;
            }
            q.is_empty()
                || c.name.to_lowercase().contains(&q)
                || c.tags.iter().any(|t| t.to_lowercase().contains(&q))
        })
        .cloned()
        .collect();

    let mut cards = Vec::new();
    for c in &chars {
        let (id, id2, id3, id4) = (
            c.id.clone(),
            c.id.clone(),
            c.id.clone(),
            c.id.clone(),
        );
        let id5 = c.id.clone();
        let built = c.builtin;
        let mut actions = vec![
            btn("Ngobrol", "primary", move || {
                navigate(&format!("/chat/{id}"))
            }),
            btn("Ingatan", "ghost", move || {
                navigate(&format!("/ingatan/{id2}"))
            }),
            btn("Galeri", "ghost", move || {
                navigate(&format!("/galeri/{id3}"))
            }),
            btn("Sunting", "ghost", move || {
                navigate(&format!("/studio/{id4}"))
            }),
        ];
        if !built {
            actions.push(btn("Hapus", "danger", move || {
                get_ctx().delete_character(&id5);
            }));
        }
        cards.push(card(vec![
            div().class("char-row").children(vec![
                avatar_view(c, 64),
                div().class("head-info").children(vec![
                    div().class("head-t").child(c.name.clone()),
                    div().class("head-s").child(format!(
                        "{} · {}{}",
                        persona::style_label(&c.speech_style),
                        if built { "bawaan · " } else { "" },
                        if c.is_adult { "dewasa" } else { "semua umur" },
                    )),
                ]),
            ]),
            div().class("chip-row").children(
                c.tags.iter().map(|t| chip(t)).collect::<Vec<_>>(),
            ),
            div().class("btn-row").children(actions),
        ]));
    }

    div().class("stack").children(vec![
        page_head(
            "Rak karakter",
            "Karakter buatanmu dan bawaan — cari lewat nama atau tag.",
            Some(
                div().class("field inline").children(vec![
                    input()
                        .attr("type", "search")
                        .class("input")
                        .attr("placeholder", "Cari nama / tag…")
                        .attr("value", ctx.rack_q.get())
                        .on_input(|v| get_ctx().rack_q.set(v)),
                ]),
            ),
        ),
        if cards.is_empty() {
            empty("Rak masih sepi", "Bikin karakter pertamamu di Studio.")
        } else {
            div().class("grid-2").children(cards)
        },
    ])
}

// ---------------------------------------------------------------------------
// 4) Studio karakter — 6 bagian + pratinjau 3 balasan (R2)
// ---------------------------------------------------------------------------

pub fn studio(ctx: &Ctx) -> Element {
    let f = ctx.st_form.get();
    let previews = ctx.st_preview.get();
    let editing = ctx.st_editing.get();

    let set =
        |pick: fn(&mut crate::state::StudioForm, String)| move |v: String| {
            get_ctx().st_form.update(|f| pick(f, v));
        };

    div().class("stack").children(vec![
        page_head(
            if editing.is_empty() {
                "Karakter baru"
            } else {
                "Sunting karakter"
            },
            "Enam bagian; pratinjau dulu sebelum disimpan ke rak.",
            None,
        ),
        card(vec![
            div().class("card-t").child("1 · Identitas"),
            field("Nama", f.name.clone(), set(|f, v| f.name = v)),
        ]),
        card(vec![
            div().class("card-t").child("2 · Sifat"),
            field("Sifat (pisah dengan koma)", f.traits.clone(), set(|f, v| f.traits = v)),
        ]),
        card(vec![
            div().class("card-t").child("3 · Gaya bicara"),
            select_field("Gaya", persona::STYLE_LIST, &f.style, set(|f, v| f.style = v)),
            div().class("card-s").child(format!("Pratinjau kepribadian: {}.", persona::style_label(&f.style))),
        ]),
        card(vec![
            div().class("card-t").child("4 · Latar cerita"),
            area("Latar / riwayat singkat", f.backstory.clone(), 3, set(|f, v| f.backstory = v)),
        ]),
        card(vec![
            div().class("card-t").child("5 · Suara"),
            select_field(
                "Suara",
                &VOICES.iter().map(|v| (v.0, v.1)).collect::<Vec<_>>(),
                &f.voice,
                set(|f, v| f.voice = v),
            ),
        ]),
        card(vec![
            div().class("card-t").child("6 · Sapaan pembuka"),
            area(
                "Kalimat pertama saat obrolan dimulai",
                f.greeting.clone(),
                2,
                set(|f, v| f.greeting = v),
            ),
            field("Tag rak (pisah dengan koma)", f.tags.clone(), set(|f, v| f.tags = v)),
            div().class("check-row").children(vec![
                input()
                    .attr("type", "checkbox")
                    .attr_value("checked", f.adult)
                    .on_toggle(|v| {
                        get_ctx().st_form.update(|f| f.adult = v);
                    }),
                div().class("card-s")
                    .child("Tandai sebagai karakter dewasa (terkunci tanpa Mode Dewasa)."),
            ]),
        ]),
        card(vec![
            div().class("card-t").child("Pratinjau — coba 3 balasan"),
            div().class("card-s").child("Lihat kepribadianmu hidup sebelum disimpan."),
            btn("Coba 3 balasan", "ghost", || get_ctx().preview()),
            if previews.is_empty() {
                span().child("")
            } else {
                div().class("preview-list").children(
                    previews
                        .iter()
                        .map(|p| div().class("bubble b-char").child(p.clone()))
                        .collect::<Vec<_>>(),
                )
            },
            btn("Simpan ke rak", "primary", || {
                let c = get_ctx();
                match c.save_character() {
                    Ok(_) => navigate("/rak"),
                    Err(e) => c.notify(e),
                }
            }),
        ]),
    ])
}

// ---------------------------------------------------------------------------
// 5) Panel "Yang Dia Ingat" — lihat, sunting, hapus (R3)
// ---------------------------------------------------------------------------

pub fn memories(ctx: &Ctx, char_id: &str) -> Element {
    let name = ctx
        .store
        .character(char_id)
        .ok()
        .flatten()
        .map(|c| c.name)
        .unwrap_or_else(|| "Karakter".into());
    let list = ctx.mem_list.get();
    let (edit_id, edit_draft) = ctx.mem_edit.get();

    let mut items = Vec::new();
    for m in &list {
        if edit_id == m.id {
            items.push(card(vec![
                field("Sunting ingatan", edit_draft.clone(), {
                    let mid = m.id.clone();
                    move |v| {
                        get_ctx().mem_edit.update(|(i, d)| {
                            *i = mid.clone();
                            *d = v.clone();
                        });
                    }
                }),
                div().class("btn-row").children(vec![
                    btn("Simpan", "primary", {
                        let cid = char_id.to_string();
                        move || {
                            let c = get_ctx();
                            let (id, draft) = c.mem_edit.get();
                            if let Some(m) = c
                                .mem_list
                                .get()
                                .iter()
                                .find(|m| m.id == id)
                                .cloned()
                            {
                                let mut m2 = m;
                                m2.content = draft;
                                let _ = c.store.put_memory(&m2);
                            }
                            c.load_memories(&cid);
                        }
                    }),
                    btn("Batal", "ghost", || {
                        get_ctx().mem_edit.set((String::new(), String::new()))
                    }),
                ]),
            ]));
        } else {
            let mid = m.id.clone();
            let mid2 = mid.clone();
            let cid2 = char_id.to_string();
            items.push(card(vec![
                div().class("mem-content").child(m.content.clone()),
                div().class("chip-row").children(vec![
                    chip_color(&format!("bobot {}", m.importance), "accent"),
                    chip("dari obrolan"),
                ]),
                div().class("btn-row").children(vec![
                    btn("Sunting", "ghost", {
                        let cid = m.id.clone();
                        let content = m.content.clone();
                        move || get_ctx().mem_edit.set((cid.clone(), content.clone()))
                    }),
                    btn("Hapus", "danger", move || {
                        let c = get_ctx();
                        let _ = c.store.delete_memory(&mid2);
                        c.load_memories(&cid2);
                    }),
                ]),
            ]));
        }
    }

    div().class("stack").children(vec![
        page_head(
            &format!("Yang {} ingat", name),
            "Fakta dari obrolanmu — betulkan bila keliru; semuanya tersimpan lokal.",
            None,
        ),
        if items.is_empty() {
            empty(
                "Belum ada ingatan",
                "Fakta muncul otomatis saat mengobrol (contoh: \"aku suka kopi pahit\").",
            )
        } else {
            div().class("stack-sm").children(items)
        },
    ])
}

// ---------------------------------------------------------------------------
// 6) Mode cerita — hub + pemutar + peta cabang (R6)
// ---------------------------------------------------------------------------

pub fn story(ctx: &Ctx) -> Element {
    let nodes = ctx.story_nodes.get();
    if nodes.is_empty() {
        let mut cards = Vec::new();
        for t in story::TEMPLATES {
            let tid = t.id.to_string();
            cards.push(card(vec![
                div().class("card-t").child(t.title.to_string()),
                div().class("card-s")
                    .child(t.premise.replace("{name}", "karakter pilihanmu")),
                btn("Mulai cerita ini", "primary", move || {
                    get_ctx().start_story(&tid);
                }),
            ]));
        }
        return div().class("stack").children(vec![
            page_head(
                "Cerita bercabang",
                "Setiap pilihan mengubah jalan cerita; peta cabang mengingat langkahmu.",
                None,
            ),
            card(vec![
                div().class("card-t").child("Lanjutkan"),
                div().class("card-s").child("Ada sesi cerita yang belum tuntas?"),
                btn("Muat cerita terakhir", "ghost", || {
                    get_ctx().load_story(None);
                }),
            ]),
            div().class("grid-2").children(cards),
        ]);
    }

    // Pemutar: telusuri pilihan terpilih dari akar → simpul aktif.
    let mut current = nodes.iter().find(|n| n.parent_id.is_none()).cloned();
    loop {
        let Some(n) = current.clone() else { break };
        match n.chosen_index {
            Some(i) => match story::child_of(&nodes, &n, i) {
                Some(child) => current = Some(child.clone()),
                None => break,
            },
            None => break,
        }
    }
    let Some(cur) = current else {
        return empty("Simpul hilang", "Muat ulang cerita dari beranda.");
    };

    let mut parts = vec![
        page_head(
            "Cerita bercabang",
            "Pilih jalanmu — setiap pilihan tercatat di peta cabang.",
            None,
        ),
        card(vec![div().class("story-body").child(cur.body.clone())]),
    ];

    if story::reached_end(&cur) {
        parts.push(card(vec![
            div().class("card-t").child("Epilog tercapai"),
            div().class("card-s").child(
                "Kamu menyelesaikan satu jalur cerita. Jalur lain masih terbuka.",
            ),
            btn("Mulai cerita lain", "primary", || {
                let c = get_ctx();
                c.story_nodes.set(Vec::new());
                c.story_conv.set(None);
            }),
        ]));
    } else {
        let choices: Vec<Element> = cur
            .choices
            .iter()
            .enumerate()
            .map(|(i, ch)| {
                let nid = cur.id.clone();
                let idx = i as i64;
                div()
                    .class("choice")
                    .on_click(move || get_ctx().choose_branch(&nid, idx))
                    .child(ch.label.clone())
            })
            .collect();
        parts.push(card(vec![
            div().class("card-t").child("Pilihan jalan"),
            div().class("choice-list").children(choices),
        ]));
    }

    // Peta cabang: baris per kedalaman, jalur pilihanmu disorot.
    let map = story::story_map(&nodes);
    let mut map_rows = Vec::new();
    for (depth, row) in map.iter().enumerate() {
        let chips: Vec<Element> = row
            .iter()
            .map(|(n, on_path)| {
                div()
                    .class(format!("map-chip {}", if *on_path { "on-path" } else { "" }))
                    .attr(
                        "title",
                        n.body.chars().take(60).collect::<String>(),
                    )
                    .child(if *on_path { "●" } else { "○" })
            })
            .collect();
        map_rows.push(div().class("map-row").children(vec![
            div().class("map-depth").child(format!("Bab {}", depth + 1)),
            div().class("map-chips").children(chips),
        ]));
    }
    parts.push(card(vec![
        div().class("card-t").child("Peta cabang"),
        div().class("map").children(map_rows),
    ]));

    div().class("stack").children(parts)
}

// ---------------------------------------------------------------------------
// 7) Galeri gambar (R5)
// ---------------------------------------------------------------------------

pub fn gallery(ctx: &Ctx, char_id: &str) -> Element {
    let Some(c) = ctx.store.character(char_id).ok().flatten() else {
        return empty("Karakter tidak ditemukan", "");
    };
    let items = ctx.gal_items.get();
    let prompt = ctx.gal_prompt.get();

    let mut cards = Vec::new();
    for it in &items {
        let iid = it.id.clone();
        let it2 = it.clone();
        cards.push(
            div().class("gal-item").children(vec![
                gallery_view(it, &c.name),
                div().class("gal-prompt").child(it.prompt.clone()),
                div().class("btn-row").children(vec![
                    btn("Jadikan avatar", "ghost", {
                        let it = it2.clone();
                        move || get_ctx().use_as_avatar(&it)
                    }),
                    btn("Jadikan latar", "ghost", {
                        let it = it2.clone();
                        move || get_ctx().use_as_background(&it)
                    }),
                    btn("Hapus", "danger", {
                        let cid = char_id.to_string();
                        move || {
                            let ct = get_ctx();
                            let _ = ct.store.delete_image(&iid.clone());
                            if let Some(root) = &ct.files_root {
                                if let Some(x) =
                                    ct.gal_items.get().iter().find(|x| x.id == iid)
                                {
                                    let _ = std::fs::remove_file(root.join(&x.file_path));
                                }
                            }
                            ct.load_gallery(&cid);
                        }
                    }),
                ]),
            ]),
        );
    }

    div().class("stack").children(vec![
        page_head(
            &format!("Galeri {}", c.name),
            "Gambar prosedural lokal dari deskripsi teks — tersimpan per karakter.",
            None,
        ),
        card(vec![
            field("Deskripsi gambar", prompt, |v| get_ctx().gal_prompt.set(v)),
            btn("Buat gambar", "primary", {
                let cid = char_id.to_string();
                move || {
                    let c = get_ctx();
                    if let Err(e) = c.generate_image(&cid) {
                        c.notify(e);
                    }
                }
            }),
        ]),
        if cards.is_empty() {
            empty(
                "Galeri masih kosong",
                "Coba: \"malam berbintang di atas pelabuhan\"",
            )
        } else {
            div().class("grid-2").children(cards)
        },
    ])
}

// ---------------------------------------------------------------------------
// 8) Pusat data — ekspor/impor, paket model, ruang disk (R8, R9)
// ---------------------------------------------------------------------------

pub fn data_center(ctx: &Ctx) -> Element {
    let packs = ctx.packs.get();
    let export_info = ctx.export_info.get();
    let import_path = ctx.import_path.get();
    let status = ctx.llama_status.get();
    let engine = ctx.chat_engine.get();
    let port = ctx.port_input.get();

    let mut pack_rows: Vec<Element> = Vec::new();
    for p in &packs {
        let pid = p.id.clone();
        pack_rows.push(div().class("row-item").children(vec![
            div().class("row-t").child(format!("{} · {}", p.kind, p.name)),
            div().class("row-s").child(format!(
                "{} · dipasang {}",
                mirai_core::model::format_bytes(p.size_bytes),
                mirai_core::today_utc()
            )),
            btn("Hapus", "danger", move || get_ctx().delete_pack(&pid)),
        ]));
    }

    let status_text = match status.as_str() {
        "ready" => "llama-server: menyala — obrolan memakai paket teks",
        "off" => "llama-server: mati — persona bawaan aktif",
        "belum-ada-paket" => "llama-server: pasang dulu paket teks (.gguf)",
        "tidak-ada-biner" => "llama-server: biner tidak ditemukan di PATH",
        s if s.starts_with("gagal") => s,
        s if s.is_empty() => "",
        s => s,
    };

    let mut rows: Vec<Element> = Vec::new();
    for c in ctx.rack_chars.get() {
        let sz = ctx.char_disk_size(&c.id);
        let cid = c.id.clone();
        rows.push(div().class("row-item").children(vec![
            div().class("row-t").child(c.name.clone()),
            div().class("row-s").child(format!(
                "{} tersimpan · {} memori · {} gambar",
                mirai_core::model::format_bytes(sz),
                ctx.store.memories_of(&c.id).map(|v| v.len()).unwrap_or(0),
                ctx.store.images_of(&c.id).map(|v| v.len()).unwrap_or(0),
            )),
            btn("Galeri", "ghost", move || {
                navigate(&format!("/galeri/{cid}"));
            }),
        ]));
    }

    div().class("stack").children(vec![
        page_head(
            "Pusat data",
            "Semua milikmu: ekspor satu berkas, kelola paket model, pantau ruang disk.",
            None,
        ),
        card(vec![
            div().class("card-t").child("Ekspor arsip"),
            div().class("card-s").child(
                "Karakter, obrolan, ingatan, galeri, dan progres dikemas menjadi satu berkas ZIP.",
            ),
            btn("Ekspor sekarang", "primary", || {
                let c = get_ctx();
                if let Err(e) = c.export_archive() {
                    c.notify(e);
                }
            }),
            if export_info.is_empty() {
                span().child("")
            } else {
                div().class("card-s mono").child(export_info.clone())
            },
        ]),
        card(vec![
            div().class("card-t").child("Impor arsip"),
            div().class("card-s").child(
                "Isi data saat ini DITUKAR dengan isi arsip. Pindah perangkat: ekspor dulu di perangkat lama.",
            ),
            field("Path berkas arsip", import_path, |v| get_ctx().import_path.set(v)),
            btn("Impor", "danger", || {
                let c = get_ctx();
                match c.import_archive(&c.import_path.get()) {
                    Ok(msg) => c.notify(msg),
                    Err(e) => c.notify(e),
                }
            }),
        ]),
        card(vec![
            div().class("card-t").child("Paket model lokal"),
            div().class("card-s").child(format!(
                "Mesin aktif: {}. {}",
                if engine == "llama" {
                    "paket teks (llama.cpp)"
                } else {
                    "persona bawaan (tanpa paket)"
                },
                status_text,
            )),
            div().class("stack-sm").children(pack_rows),
            select_field(
                "Jenis paket",
                &[
                    ("text", "Teks (.gguf)"),
                    ("stt", "Dengar (whisper)"),
                    ("tts", "Suara (piper)"),
                    ("image", "Gambar"),
                ],
                &ctx.pack_kind.get(),
                |v| get_ctx().pack_kind.set(v),
            ),
            field("Nama (opsional)", ctx.pack_name.get(), |v| get_ctx().pack_name.set(v)),
            field("Path berkas", ctx.pack_path.get(), |v| get_ctx().pack_path.set(v)),
            btn("Pasang paket", "primary", || {
                let c = get_ctx();
                let kind = c.pack_kind.get();
                let name = c.pack_name.get();
                let path = c.pack_path.get();
                if let Err(e) = c.add_pack(&kind, &name, &path) {
                    c.notify(e);
                } else {
                    c.pack_path.set(String::new());
                    c.pack_name.set(String::new());
                }
            }),
        ]),
        card(vec![
            div().class("card-t").child("Mesin teks llama.cpp (opsional)"),
            div().class("card-s").child(format!(
                "Biner `llama-server` dicari di PATH; paket .gguf di atas dipakai sebagai model. Status: {}",
                status,
            )),
            field("Port", port, |v| get_ctx().port_input.set(v)),
            div().class("btn-row").children(vec![
                btn("Jalankan", "primary", || get_ctx().start_llama()),
                btn("Hentikan", "ghost", || get_ctx().stop_llama()),
            ]),
        ]),
        card(vec![
            div().class("card-t").child("Ruang disk per karakter"),
            div().class("card-s").child(
                "Transparansi penuh: gambar dan berkas tersimpan di folder data aplikasi.",
            ),
            div().class("stack-sm").children(rows),
        ]),
    ])
}

// ---------------------------------------------------------------------------
// 9) Pengaturan — PIN, mode dewasa, tema, aksesibilitas
// ---------------------------------------------------------------------------

pub fn settings(ctx: &Ctx) -> Element {
    let scale = ctx.scale.get();
    let light = ctx.light.get();
    let contrast = ctx.contrast.get();
    let adult = ctx.adult.get();

    div().class("stack").children(vec![
        page_head(
            "Pengaturan",
            "Kunci aplikasi, batasan konten, tema, dan aksesibilitas.",
            None,
        ),
        card(vec![
            div().class("card-t").child("Kunci aplikasi (PIN)"),
            if ctx.pin_set() {
                div().class("card-s")
                    .child("PIN aktif — aplikasi terkunci setiap kali dibuka.")
            } else {
                div().class("card-s").child("Atur PIN agar data pribadimu butuh kunci.")
            },
            field("PIN (4–8 angka)", ctx.pin_input.get(), |v| {
                get_ctx().pin_input.set(v);
            }),
            div().class("btn-row").children(vec![
                btn("Simpan / ganti PIN", "primary", || {
                    let c = get_ctx();
                    let pin = c.pin_input.get();
                    if pin.chars().count() < 4 {
                        c.notify("PIN minimal 4 angka.".into());
                    } else {
                        let _ = c
                            .store
                            .set_setting("pin_hash", &mirai_core::state::pin_hash(&pin));
                        c.pin_input.set(String::new());
                        c.set_pin_set(true);
                        c.notify("PIN tersimpan.".into());
                    }
                }),
                btn("Hapus PIN", "ghost", || {
                    let c = get_ctx();
                    let _ = c.store.delete_setting("pin_hash");
                    c.set_pin_set(false);
                    c.unlocked.set(true);
                    c.notify("PIN dihapus.".into());
                }),
            ]),
        ]),
        card(vec![
            div().class("card-t").child("Mode dewasa"),
            div().class("card-s").child(
                "Karakter bertanda dewasa hanya terbuka di balik saklar ini + konfirmasi usia. Ini simulasi; semua tokoh fiksi.",
            ),
            div().class("check-row").children(vec![
                input()
                    .attr("type", "checkbox")
                    .attr_value("checked", ctx.adult_agree.get())
                    .on_toggle(|v| get_ctx().adult_agree.set(v)),
                div().class("card-s").child("Saya 18+ dan memahami ini simulasi."),
            ]),
            btn(
                if adult { "Matikan mode dewasa" } else { "Aktifkan mode dewasa" },
                "ghost",
                || {
                    let c = get_ctx();
                    if c.adult.get() {
                        c.adult.set(false);
                        c.pref("mode_dewasa", "0");
                        c.notify("Mode dewasa mati.".into());
                    } else if c.adult_agree.get() {
                        c.adult.set(true);
                        c.pref("mode_dewasa", "1");
                        c.notify("Mode dewasa aktif — gunakan dengan bijak.".into());
                    } else {
                        c.notify("Centang konfirmasi usia dulu.".into());
                    }
                },
            ),
        ]),
        card(vec![
            div().class("card-t").child("Tampilan"),
            div().class("btn-row").children(vec![
                btn("Tema gelap", if !light { "primary" } else { "ghost" }, || {
                    let c = get_ctx();
                    c.light.set(false);
                    c.pref("tema_terang", "0");
                }),
                btn("Tema terang", if light { "primary" } else { "ghost" }, || {
                    let c = get_ctx();
                    c.light.set(true);
                    c.pref("tema_terang", "1");
                }),
            ]),
            div().class("check-row").children(vec![
                input()
                    .attr("type", "checkbox")
                    .attr_value("checked", contrast)
                    .on_toggle(|v| {
                        let c = get_ctx();
                        c.contrast.set(v);
                        c.pref("kontras", if v { "1" } else { "0" });
                    }),
                div().class("card-s").child("Kontras tinggi (teks lebih tegas)."),
            ]),
            div().class("field").children(vec![
                div().class("label-sm").child(format!("Ukuran teks: {scale}%")),
                input()
                    .attr("type", "range")
                    .attr("min", "85")
                    .attr("max", "150")
                    .attr("value", scale.to_string())
                    .on_input(|v| {
                        let c = get_ctx();
                        if let Ok(n) = v.parse::<u32>() {
                            let n = n.clamp(85, 150);
                            c.scale.set(n);
                            c.pref("skala_teks", &n.to_string());
                        }
                    }),
            ]),
        ]),
        card(vec![
            div().class("card-t").child("Aksesibilitas & papan ketik"),
            div().class("card-s").child(
                "Enter mengirim pesan di obrolan; semua tombol bisa dijangkau lewat Tab; ukuran teks dan kontras diatur di atas.",
            ),
        ]),
    ])
}

// ---------------------------------------------------------------------------
// 10) Layar kunci PIN + sambutan pertama
// ---------------------------------------------------------------------------

pub fn lock(ctx: &Ctx) -> Element {
    div().class("lock").children(vec![
        div().class("lock-card").children(vec![
            div().class("lock-t").child("MiraiMirror"),
            div().class("lock-s").child("Masukkan PIN untuk membuka."),
            input()
                .attr("type", "password")
                .class("input")
                .attr("placeholder", "PIN")
                .attr("value", ctx.pin_input.get())
                .on_input(|v| get_ctx().pin_input.set(v))
                .on_key(|k| {
                    if k == "Enter" {
                        get_ctx().try_unlock();
                    }
                }),
            btn("Buka", "primary", || get_ctx().try_unlock()),
        ]),
    ])
}

pub fn welcome(_ctx: &Ctx) -> Element {
    div().class("lock").children(vec![
        div().class("lock-card").children(vec![
            div().class("hero-chip").child("SELAMAT DATANG"),
            div().class("lock-t").child("Karakter AI milikmu sendiri"),
            div().class("lock-s").child(
                "Berjalan sepenuhnya di perangkat ini: obrolan yang mengingat, suara, galeri gambar, cerita bercabang, dan sistem level. Tanpa akun, tanpa server.",
            ),
            div().class("welcome-list").children(vec![
                div().class("card-s").child("✓ Langsung bisa mengobrol — karakter contoh sudah menunggu"),
                div().class("card-s").child("✓ Semua data lokal; ekspor satu berkas kapan saja"),
                div().class("card-s").child("✓ Setiap aktivitas memberi XP dan membuka hal baru"),
            ]),
            btn("Mulai Ngobrol", "primary big", || {
                let c = get_ctx();
                c.pref("sudah_sambutan", "1");
                c.set_saw_welcome(true);
                navigate("/chat/builtin-aria");
            }),
        ]),
    ])
}
