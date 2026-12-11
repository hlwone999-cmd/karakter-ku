# MiraiMirror 🪞🦀

**Aplikasi karakter AI yang berjalan 100% di perangkatmu** — dibangun di atas
[Transcendence Framework](https://github.com/hlwone999-cmd/nusa-framework-)
(framework UI Rust satu basis kode untuk desktop & web).

Tanpa server, tanpa akun, tanpa langganan. Buka aplikasi, langsung mengobrol.

```text
┌──────────────────────────────────────────────────────────────┐
│  MiraiMirror (UI tipis: view! + Signal + Router)             │
│──────────────────────────────────────────────────────────────│
│  mirai-core (kernel domain)                                  │
│  persona engine · ingatan · cerita · level · galeri · arsip  │
│──────────────────────────────────────────────────────────────│
│  SQLite (satu berkas) + folder berkas aset                   │
│  Mesin opsional: llama.cpp · piper · whisper (semuanya lokal)│
└──────────────────────────────────────────────────────────────┘
```

## Mulai cepat

```bash
# 1. Framework-nya di-clone sebagai folder tetangga proyek
git clone https://github.com/hlwone999-cmd/nusa-framework-.git
git clone https://github.com/hlwone999-cmd/karakter-ku.git   # repo ini
cd karakter-ku

# 2. Prasyarat desktop Linux (sekali saja)
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libxdo-dev

# 3. Jalankan
cargo run -p miraimirror
```

> **Catatan Cargo.toml.** Dependensi framework memakai jalur
> `../nusa-framework/crates/transcendence` — cara yang sama dengan
> `transcendence new` bila dijalankan di dalam repo. Alternatif via git
> tersedia dalam komentar; repo framework saat ini berformat objek
> SHA-256 sehingga versi cargo dengan libgit2 lama menolaknya
> (`unknown remote object format 'sha256'`) — jalur path menghindari itu.

## Unduh aplikasi siap pakai (GitHub Actions)

Setiap push ke `main` menjalankan **Build MiraiMirror** — buka tab
**Actions → Build MiraiMirror → run terbaru → bagian Artifacts**:

| Artefak | Isi | Cara pakai |
|---|---|---|
| `MiraiMirror-Linux` | biner `miraimirror` | `chmod +x miraimirror && ./miraimirror` (butuh libwebkit2gtk-4.1 terpasang) |
| `MiraiMirror-Windows` | `miraimirror.exe` | klik dua kali (WebView2 bawaan Windows) |
| `MiraiMirror-Web` | folder `dist/` | sajikan dengan server statis; data memakai mode memori |

**Tentang APK:** CLI framework (`transcendence build android`) **belum
didukung** — jalur Android via cargo-mobile2 didokumentasikan sebagai
eksperimental dan "belum diuji sampai jadi APK" (ADR-007). Begitu framework
mendukungnya, job APK tinggal ditambahkan ke workflow.

Versi web manual (opsional):

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130   # versi persis dari Cargo.lock
cargo install --path ../nusa-framework/crates/transcendence-cli
transcendence build web -p miraimirror               # hasil di dist/
```

## Fitur (pemetaan PRD)

| PRD | Fitur | Di mana |
|---|---|---|
| R1 | Obrolan pertama < 60 detik — tanpa pendaftaran | layar sambutan → `/chat/builtin-aria` |
| R2 | Studio karakter 6 bagian + pratinjau 3 balasan | layar Studio |
| R3 | Ingatan obrolan yang bisa dilihat/diedit | panel "Yang Dia Ingat" |
| R4 | Chat suara (TTS + STT lokal) | tombol Dengar / Mikrofon |
| R5 | Bikin gambar dari deskripsi, galeri per karakter | layar Galeri |
| R6 | Cerita bercabang 2–3 pilihan + peta cabang | layar Cerita |
| R7 | XP, level, streak, pembukaan fitur, "progres besok" | beranda |
| R8 | Ekspor/impor satu berkas arsip ZIP | Pusat Data |
| R9 | Paket model lokal (gguf / whisper / piper) | Pusat Data + [docs/MODEL-PACKS.md](docs/MODEL-PACKS.md) |

Rincian lokasi kode per persyaratan: [docs/PRD-MAPPING.md](docs/PRD-MAPPING.md).

## Mesin & privasi

* **Tanpa paket apa pun**, aplikasi sudah bisa mengobrol memakai *persona
  engine* bawaan — deterministik, gaya bicara dihormati, ingatan dipakai.
* **Paket teks (opsional):** pasang `llama-server` (llama.cpp) + berkas
  `.gguf`, tekan Jalankan di Pusat Data → obrolan pindah ke model lokal.
* TTS memakai suara OS lewat Web Speech API webview; STT memakai
  `arecord` + `whisper` bila terpasang. Tidak ada audio yang keluar
  perangkat.
* Semua data di satu folder data aplikasi (`NUSA_DATA_DIR` bisa menimpanya),
  kunci layar PIN (hash salted SHA-256), konten dewasa di balik saklar +
  konfirmasi usia.

## Struktur kode

| Berkas | Isi |
|---|---|
| `crates/mirai-core/` | kernel domain bebas framework |
| ├─ `model.rs` `store.rs` `sqlite.rs` | skema 9 tabel PRD, kontrak Store, SQLite (rusqlite bundled) |
| ├─ `chat.rs` `persona.rs` | mesin persona + 6 gaya bicara + ringkasan + streaming |
| ├─ `memory.rs` | ekstraksi fakta Indonesia + skor relevansi |
| ├─ `story.rs` | templat cerita, pohon bercabang deterministik, peta jalur |
| ├─ `levels.rs` | XP per aktivitas, kurva level, streak, pembukaan |
| ├─ `imagegen.rs` | Scene prosedural → CSS art (UI) + PNG asli (berkas) |
| ├─ `vault.rs` | penulis/pembaca ZIP sendiri (stored + CRC32) |
| ├─ `state.rs` | seed 3 karakter bawaan, PIN hash |
| ├─ `speech.rs` `llama.rs` | hook piper/whisper + llama-server lokal |
| `crates/miraimirror/src/` | UI: `main.rs` (CSS+router), `state.rs` (sinyal+aksi), `ui.rs` (widget), `screens.rs` (11 layar) |
| `.github/workflows/build.yml` | CI: tes domain, cek wasm32, build desktop |

## Pengujian

```bash
cargo test -p mirai-core                              # 44 tes: XP, ingatan,
cargo check --target wasm32-unknown-unknown --workspace  #  cerita, arsip ZIP,
                                                      #  PNG, SQLite, persona
```

PNG yang dihasilkan sudah divalidasi dengan dekoder eksternal (CRC per
chunk, ukuran IDAT, baris filter). ZIP ekspor/impor diuji memutar balik.

## Batas & catatan jujur

* Build desktop butuh pustaka webview per OS (lihat CI untuk daftar Linux).
* Di web (wasm) data memakai mode memori — SQLite adalah jalur desktop;
  ekspor/impor dan paket model juga desktop.
* Persona engine dirancang "cukup bagus dan terasa hidup", bukan pesaing
  model raksasa cloud — sesuai tujuan PRD.
* Aset, karakter bawaan, dan seluruh teks dibuat orisinal untuk proyek ini.

## Lisensi

MIT OR Apache-2.0 — selaras dengan Transcendence Framework.
