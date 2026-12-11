# Pemetaan PRD → Implementasi

Referensi: `PRD — Aplikasi Karakter AI Lokal (Transcendence Framework, Rust).md`.
Path relatif terhadap root proyek `crates/`.

## R1 — Ngobrol pertama < 60 detik

* Layar sambutan satu halaman + tombol "Mulai Ngobrol" → `mirai-app/src/screens.rs::welcome`.
* Seed 3 karakter bawaan (Aria, Kael, Nao) saat pertama jalan: `mirai-core/src/state.rs::ensure_seed`.
* Sesi obrolan otomatis dibuat berisi sapaan karakter: `mirai-app/src/state.rs::ensure_chat_conv`.
* Tanpa paket: mesin persona bawaan langsung membalas — `mirai-core/src/chat.rs::generate_reply`.

## R2 — Studio karakter (6 bagian + pratinjau)

* Form 6 bagian (identitas, sifat, gaya bicara, latar, suara, sapaan) + tag + tanda dewasa:
  `mirai-app/src/screens.rs::studio` dan `mirai-app/src/state.rs::StudioForm`.
* Pratinjau "coba 3 balasan": `mirai-core/src/chat.rs::preview_replies` (deterministik).
* Simpan → rak: `mirai-app/src/state.rs::save_character` (+XP `NewCharacter`).

## R3 — Ingatan obrolan

* Ekstraksi fakta (bahasa Indonesia): `mirai-core/src/memory.rs::extract_memories`
  ("ingat:", "namaku", "aku suka…", "aku tinggal di…", "aku punya kucing…", dst.).
* Deduplikasi: `memory.rs::is_duplicate`; relevansi: `memory.rs::score_relevance` /
  `top_memories` (kata kunci ×2 + bobot ×0.6 + kebaruan).
* Panel "Yang Dia Ingat" (lihat/sunting/hapus, bobot, sumber): `screens.rs::memories`.
* Ringkasan otomatis sesi panjang (≥18 pesan): `chat.rs::summarize` → kolom
  `conversations.summary`.

## R4 — Chat suara

* TTS: suara OS via Web Speech API webview (`transcendence::js::eval`);
  pitch/kecepatan dari gaya bicara (`chat/persona.rs::PersonaStyle`) + pilihan suara
  karakter (`mirai-app/src/state.rs::VOICES`); tombol "Dengar" memberi XP `VoiceReply`.
* STT: `arecord` → `whisper` CLI (`mirai-core/src/speech.rs::VoiceTools`), dijalankan
  di thread terpisah, hasil mengisi kotak ketik; model dari paket `stt` di Pusat Data.
* Keduanya lokal penuh — tidak ada audio keluar perangkat.

## R5 — Bikin gambar

* Generator: `mirai-core/src/imagegen.rs::Scene::generate` (hash prompt+karakter →
  adegan berlapis; lanskap dipilih kata kunci: malam/hutan/kota/laut/gunung).
* Tampilan UI: CSS art (`mirai-app/src/ui.rs::scene_view`) — kebijakan resource
  framework menolak `data:` non-raster, jadi tampilan memakai div + clip-path.
* Berkas asli: `imagegen.rs::encode_png`/`save_png` (encoder PNG + flate2) →
  galeri per karakter, jadi avatar (`prompt:` di `avatar_path`) atau latar obrolan.
* XP `ImageGenerated`; penghapusan berkas nyata di Pusat Data/rak.

## R6 — Cerita bercabang

* Templat orisinal ×3 (`mirai-core/src/story.rs::TEMPLATES`); pohon deterministik
  kedalaman 4: 1 akar + 2 + 6 + 12 simpul akhir, pilihan 2–3 (`build_tree`).
* Pilihan tersimpan (`chosen_index`) → peta cabang menyorot jalan yang dilewati
  (`story.rs::story_map`, UI `screens.rs::story`).
* XP: `StoryChoice` per pilihan, `StoryCompleted` saat mencapai epilog.
* "Lanjutkan cerita" di beranda (langkah 8 user flow).

## R7 — Sistem level

* XP per aktivitas + kurva `100 + 50·(L−1)`: `mirai-core/src/levels.rs`.
* Streak harian sekali per hari (reset bila putus): `levels.rs::today_progress`.
* Pembukaan bertahap (gaya bicara, suara, tema, mode dewasa…): `unlocks_for` /
  `next_unlock` → beranda: kartu "Progres besok" + daftar "Sudah terbuka".
* Progres global (sinyal beranda) DAN per karakter (header obrolan) — baris tabel
  `progress` sesuai PRD.

## R8 — Ekspor/impor

* Penulis/pembaca ZIP sendiri (stored + CRC32, tanpa dependensi):
  `mirai-core/src/vault.rs`; diuji memutar balik + tolak arsip asing.
* Isi arsip: `manifest.json` + `data.json` (Dump 9 tabel) + `files/**`
  (avatar, galeri PNG).
* Ekspor ke `<folder data>/arsip-miraimirror-<tanggal>.zip`; impor menukar seluruh
  data + menulis berkas aset: `mirai-app/src/state.rs::export_archive/import_archive`.

## R9 — Paket model lokal

* Teks: daftar paket `.gguf` di Pusat Data → jalankan `llama-server` lokal
  (`mirai-core/src/llama.rs`), obrolan via `http://127.0.0.1:<port>/v1/chat/completions`
  (klien HTTP framework, timeout 180 dtk); gagal → jatuh otomatis ke persona bawaan.
* STT/TTS: paket `whisper`/`piper` (lihat [MODEL-PACKS.md](MODEL-PACKS.md)).
* Transparansi ruang: ukuran per karakter + penghapusan data per karakter.

## Persyaratan non-fungsional

| PRD | Implementasi |
|---|---|
| Performa < 3 dtk, UI tak beku | persona instan; llama via task async framework; teks tampil bertahap (`chat.rs::chunk_stream`, sleep 45 ms); semua kerja berat di thread lain (STT) |
| Ketahanan saat keluar di tengah generate | pesan tersimpan per-kejadian di SQLite (WAL); pesan parsial tidak pernah menimpa basis data |
| Ruang transparan | ukuran berkas per karakter, hapus galeri/karakter; `model.rs::format_bytes` |
| Keamanan & privasi | tanpa jaringan kecuali localhost llama; PIN hash salted (10k iterasi SHA-256, pembandingan konstan-waktu) |
| Batas aman 18+ | `is_adult` per karakter + saklar Mode Dewasa + konfirmasi usia + pengingat simulasi di obrolan |
| Aksesibilitas | skala teks 85–150%, kontras tinggi, dua tema, semua tombol keyboard-reachable, Enter kirim |

## Deviasi yang disadari (didokumentasikan, bukan lupa)

| PRD mengatakan | Diterapkan | Alasan |
|---|---|---|
| SQLite via `sqlx` | `rusqlite` (bundled) | sinkron & satu-database-berkas; antrean tugas sudah disediakan executor framework; tanpa runtime async tambahan |
| `llama-cpp-rs`/`candle` sebagai binding | proses `llama-server` + HTTP localhost | menghindari rantai kompilasi C++ yang rapuh; kontrak Engine tetap bisa ditukar |
| Antrean tugas tokio | executor + `spawn`/`oneshot` framework, thread std untuk kerja bloking | sinyal framework tidak `Send`; satu mesin dipakai bergantian tetap terjamin |
| Tauri 2 + Leptos/Dioxus | renderer bawaan framework (wry+tao / WASM) | PRD menempatkan framework buatan sendiri sebagai fondasi — inilah fondasinya; wry/tao juga fondasi Tauri |
| — | kolom tambahan `characters.tags` & `characters.builtin` | mendukung Rak (pencarian/tag) & pemisahan karakter bawaan; ekstensi aditif terhadap skema PRD |
