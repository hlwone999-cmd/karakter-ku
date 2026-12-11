# Paket Model Lokal (R9)

Aplikasi berjalan penuh **tanpa paket apa pun** — persona bawaan, CSS art,
Web Speech. Paket di bawah adalah *upgrade* opsional yang tetap 100% lokal.
Semua dipasang lewat **Pusat Data → Paket model lokal** (pilih jenis, isi
path berkas, tekan "Pasang paket").

## 1. Teks — llama.cpp (`kind: text`)

1. Unduh biner `llama-server` (rilis resmi llama.cpp) dan pastikan ada di
   `PATH`, atau catat lokasinya (aplikasi mencari nama `llama-server` di PATH).
2. Unduh satu berkas model **GGUF** kecil (kelas 1–4B, bobot terkuantisasi,
   mis. Q4_K_M) sesuai PRD "model bobot terkuantisasi".
3. Pusat Data → Pasang paket → jenis "Teks (.gguf)" → path berkas `.gguf`.
4. Isi port (bawaan `8731`) → **Jalankan**. Status berubah menjadi
   "menyala"; header obrolan menunjukkan "mesin: paket teks lokal".
5. Obrolan memakai `http://127.0.0.1:<port>/v1/chat/completions`
   (kompatibel OpenAI, `stream:false`, timeout 180 dtk, konteks 2048).
   Bila server mati/tidak merespons → otomatis kembali ke persona bawaan,
   obrolan tidak pernah gagal (R1).

Riwayat yang dikirim: system persona + 10 pesan terakhir + pesan baru.

## 2. Dengar — Whisper (`kind: stt`)

* Terpasang di PATH: `whisper-cli` (whisper.cpp) atau `whisper`.
* Pasang paket jenis "Dengar (whisper)" berisi path model `.bin` whisper.cpp.
* Tombol **Mikrofon** di obrolan merekam 5 detik via `arecord` (ALSA) lalu
  mentranskrip lokal; hasil mengisi kotak ketik.
* Tanpa alat ini, tombol memberi pesan penjelasan (bukan crash).

## 3. Suara — Piper (`kind: tts`)

* Terpasang di PATH: `piper` + satu model suara `.onnx` (paket jenis
  "Suara (piper)").
* `VoiceTools::synthesize` menulis WAV lokal dari balasan karakter.
* Jalur utama TTS tetap Web Speech API (suara OS, nol unduhan) — piper
  dipakai bila webview tidak menyediakan `speechSynthesis` (mis. sebagian
  Linux) atau bila pengguna ingin suara model khusus.

## 4. Gambar (`kind: image`)

Bawaan: generator prosedural (CSS art + PNG nyata) — instan, tanpa unduhan.
Slot paket `image` disediakan sebagai tempat integrasi Stable Diffusion
ringan di masa depan; kontrak yang sama (`file_path` + ukuran) sudah
terdaftar di Pusat Data, mengikuti PRD "mesin bisa diganti tanpa mengubah
modul".

## Ruang disk & kebersihan

* Ukuran setiap paket tampil di Pusat Data (`size_bytes` diambil dari
  metadata berkas).
* Hapus paket hanya menghapus entri (berkas asli tidak disentuh) — pengguna
  tetap memegang berkasnya.
* Gambar galeri bisa dihapus per item; hapus karakter menghapus semua data
  + berkasnya.

## Privasi

Semua jalur di atas adalah proses/HTTP **localhost** — tidak ada byte data
pengguna yang keluar perangkat. Kebijakan privasi PRD: "tidak ada koneksi,
bila pengguna tidak menekan tombol unduh/pasang".
