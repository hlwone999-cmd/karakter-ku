# Arsitektur MiraiMirror

Prinsip PRD bagian 5 dipegang teguh: **UI tipis di atas kernel domain**, semua
"otak" lokal, modul bicara lewat kontrak (Store/Engine) — bukan saling menembus.

```text
┌───────────────────────────── Aplikasi (crates/miraimirror) ────────────────────────────┐
│  Router (/ , /chat/:id, /studio, /rak, /ingatan/:id, /cerita, /galeri/:id,           │
│          /data, /atur) + Shell (sidebar & nav bawah) + Toast + Gate PIN/Sambutan     │
│  state.rs: Ctx — semua Signal + aksi domain (award, send_chat, vault, packs…)        │
│  ui.rs: widget bersama + renderer CSS art dari imagegen::Scene                       │
└───────────────────────────────────┬──────────────────────────────────────────────────┘
                                    │ panggilan langsung (satu thread UI)
┌───────────────────────────────────▼──────────────────────────────────────────────────┐
│  mirai-core — kernel domain (bebas framework, 44 unit test)                          │
│                                                                                      │
│  chat.rs (persona + chunk stream)   story.rs (pohon cabang + peta)                   │
│  memory.rs (ekstraksi + relevansi)  levels.rs (XP/level/streak/unlock)               │
│  imagegen.rs (Scene → CSS art / PNG) vault.rs (ZIP ekspor/impor)                     │
│  state.rs (seed bawaan + PIN)       llama.rs / speech.rs (mesin opsional, desktop)   │
└───────────────────────────────────┬──────────────────────────────────────────────────┘
                                    │ trait Store
┌───────────────────────────────────▼──────────────────────────────────────────────────┐
│  Penyimpanan: SqliteStore (rusqlite bundled, WAL, PRAGMA user_version)   MemStore    │
│  9 tabel PRD: characters · conversations · messages · memories · images ·            │
│               story_nodes · progress · settings · model_packs                        │
│  Folder aset: gallery/*.png · avatars · audio · arsip ekspor                         │
└──────────────────────────────────────────────────────────────────────────────────────┘
        ▲                                                    ▲
        │                                                    │
   Mesin lokal (opsional, desktop)                    Mesin bawaan (selalu ada)
   llama-server (HTTP 127.0.0.1) — teks               persona engine — teks
   piper CLI — teks→suara                             Web Speech (webview) — suara
   whisper + arecord — suara→teks                     Scene prosedural — gambar
```

## Alur satu pesan (mode obrolan)

1. Pengguna mengetik → `Enter` → `Ctx::send_chat`.
2. Pesan pengguna masuk SQLite; XP `MessageSent` (global + per karakter);
   ingatan diekstrak & dideduplikasi; bila sesi ≥18 pesan → ringkasan otomatis;
   bila persis 5 pesan → kartu "Mau bikin karakter sendiri?".
3. Mesin dipilih: `llama` (bila server nyala) atau persona. Panggilan llama
   berjalan di task async framework (thread UI tidak blok).
4. Balasan tampil bertahap (potongan 3 kata / 45 ms) — "aliran bertahap" PRD.
5. Pesan karakter final masuk SQLite; bubble + tombol "Dengar" (TTS lokal).

## Mengapa tampilan gambar = CSS art?

Kebijakan keamanan framework menolak `data:` URL non-raster (hanya PNG/JPEG/
WebP…) dan membatasi 8 KB. Karena itu `Scene` dirender dua kali dari data yang
SAMA: sebagai lapisan div (gradien + `clip-path`) untuk UI, dan sebagai PNG
asli lewat encoder sendiri untuk berkas/ekspor. Deterministik — seed sama,
hasil sama (diuji).

## Web (wasm32)

Kompilasi web memakai renderer `transcendence-web` dan `MemStore` (data
dalam memori; `rusqlite` tidak hadir di target wasm). Fitur proses anak
(llama-server, whisper) adalah jalur desktop — di web tombolnya memberi
pesan penjelasan, bukan error diam-diam.

## Folder data (desktop)

```text
<NUSA_DATA_DIR atau data-dir OS>/com.hlwone.miraimirror/
├── miraimirror.db        # seluruh basis data (satu berkas, mudah dicadangkan)
├── miraimirror.db-wal/-shm
├── gallery/              # PNG hasil galeri
└── arsip-miraimirror-YYYY-MM-DD.zip   # hasil ekspor
```
