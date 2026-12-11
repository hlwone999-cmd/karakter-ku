// mirai-core — speech.rs: jembatan mesin suara lokal via biner terpasang
// (R4, jalur desktop).
//
// Dua jalur TTS/STT didukung aplikasi:
//  1. Web Speech API di webview lewat `transcendence::js::eval` (tanpa
//     berkas tambahan; tersedia di WebView2/Chromium).
//  2. Binari lokal opsional: **piper** (TTS) dan **whisper** (STT) bila
//     terpasang di PATH — direkam via `arecord`, transkrip lokal penuh.
//
// Berkas ini hanya menangani jalur biner (proses anak) dan deteksi
// ketersediaan. UI memilih jalur dari hasil deteksi.

#![cfg(not(target_arch = "wasm32"))]

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Hasil deteksi alat suara di perangkat.
#[derive(Debug, Clone, Default)]
pub struct VoiceTools {
    pub piper: Option<PathBuf>,
    pub whisper: Option<PathBuf>,
    pub arecord: Option<PathBuf>,
}

impl VoiceTools {
    /// Deteksi biner di PATH (sekali di awal; hasil di-cache UI).
    pub fn detect() -> Self {
        Self {
            piper: find_binary("piper"),
            whisper: find_binary("whisper-cli").or_else(|| find_binary("whisper")),
            arecord: find_binary("arecord"),
        }
    }

    /// TTS penuh via piper: teks → berkas WAV.
    /// Membutuhkan paket suara (.onnx) dari Pusat Data.
    pub fn synthesize(&self, model_path: &str, text: &str, out_wav: &std::path::Path) -> Result<(), String> {
        let piper = self.piper.as_ref().ok_or("piper tidak terpasang")?;
        let mut child = Command::new(piper)
            .arg("--model")
            .arg(model_path)
            .arg("--output_file")
            .arg(out_wav)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("jalankan piper gagal: {e}"))?;
        use std::io::Write;
        child
            .stdin
            .take()
            .ok_or("stdin piper tertutup")?
            .write_all(text.as_bytes())
            .map_err(|e| format!("kirim teks ke piper gagal: {e}"))?;
        let status = child.wait().map_err(|e| format!("tunggu piper: {e}"))?;
        if !status.success() {
            return Err(format!("piper keluar dengan status {status}"));
        }
        Ok(())
    }

    /// Rekam WAV via arecord (Linux/ALSA), `secs` detik.
    pub fn record(&self, out_wav: &std::path::Path, secs: u32) -> Result<(), String> {
        let arecord = self.arecord.as_ref().ok_or("arecord tidak terpasang")?;
        let status = Command::new(arecord)
            .args(["-f", "cd", "-t", "wav", "-d", &secs.to_string(), "-q"])
            .arg(out_wav)
            .status()
            .map_err(|e| format!("jalankan arecord gagal: {e}"))?;
        if !status.success() {
            return Err(format!("arecord keluar dengan status {status}"));
        }
        Ok(())
    }

    /// STT via whisper: WAV → teks.
    pub fn transcribe(&self, model_path: &str, wav: &std::path::Path) -> Result<String, String> {
        let bin = self.whisper.as_ref().ok_or("whisper tidak terpasang")?;
        let dir = wav.parent().unwrap_or_else(|| std::path::Path::new("."));
        let stem = wav
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "rekaman".into());
        let status = Command::new(bin)
            .args(["-m", model_path, "-otxt", "-of"])
            .arg(dir.join(&stem))
            .arg("-f")
            .arg(wav)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| format!("jalankan whisper gagal: {e}"))?;
        if !status.success() {
            return Err(format!("whisper keluar dengan status {status}"));
        }
        let txt = dir.join(format!("{stem}.txt"));
        let body = std::fs::read_to_string(&txt)
            .map_err(|e| format!("baca hasil transkrip gagal: {e}"))?;
        let _ = std::fs::remove_file(&txt);
        Ok(body.trim().to_string())
    }
}

/// Cari program bernama `name` di PATH.
pub fn find_binary(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deteksi_tidak_panik() {
        let t = VoiceTools::detect();
        // Boleh ada atau tidak; yang penting tidak crash dan tipe benar.
        let _ = format!("{t:?}");
    }

    #[test]
    fn find_binary_sesuatu_yang_pasti_ada() {
        // sh/selalu ada di PATH pada lingkungan uji POSIX; di Windows test
        // ini tidak dijalankan (binary unix).
        if cfg!(target_os = "windows") {
            return;
        }
        assert!(find_binary("sh").is_some() || find_binary("sh.exe").is_some());
    }
}
