// mirai-core — llama.rs: jalur paket model teks (llama.cpp) — R9.
//
// Aplikasi TIDAK mengompilasi binding C++: bila pengguna memasang paket
// `.gguf` dan biner `llama-server` (dari llama.cpp) tersedia, aplikasi
// menjalankannya sebagai proses lokal di port localhost, lalu obrolan
// berpindah otomatis ke mesin itu (OpenAI-compatible /v1/chat/completions).
// Tanpa paket, persona engine bawaan yang aktif — R1 tetap terpenuhi.
//
// Bangun permintaan & urai balasan di sini murni JSON sehingga bisa diuji
// di semua target (termasuk wasm).

/// Port bawaan llama-server lokal.
pub const DEFAULT_PORT: u16 = 8731;

/// URL endpoint chat untuk port tertentu (localhost — tidak keluar
/// perangkat).
pub fn endpoint(port: u16) -> String {
    format!("http://127.0.0.1:{port}/v1/chat/completions")
}

/// Rakit isi POST JSON untuk /v1/chat/completions.
pub fn chat_request_json(
    system: &str,
    history: &[(&str, &str)],
    user: &str,
    temperature: f64,
) -> String {
    let mut list = Vec::new();
    list.push(serde_json::json!({"role": "system", "content": system}));
    for (role, content) in history {
        list.push(serde_json::json!({"role": role, "content": content}));
    }
    list.push(serde_json::json!({"role": "user", "content": user}));
    serde_json::json!({
        "model": "local",
        "messages": list,
        "stream": false,
        "temperature": temperature,
        "max_tokens": 320,
    })
    .to_string()
}

/// Ambil teks balasan dari respons /v1/chat/completions.
pub fn parse_chat_reply(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let content = v
        .pointer("/choices/0/message/content")?
        .as_str()?
        .trim()
        .to_string();
    (!content.is_empty()).then_some(content)
}

// Bagian proses anak hanya ada di desktop.
#[cfg(not(target_arch = "wasm32"))]
pub mod server {
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};

    /// Cari biner `llama-server` di PATH.
    pub fn find_llama_server() -> Option<PathBuf> {
        let path = std::env::var_os("PATH")?;
        for dir in std::env::split_paths(&path) {
            let cand = dir.join("llama-server");
            if cand.is_file() {
                return Some(cand);
            }
        }
        None
    }

    /// Handle proses `llama-server` lokal.
    pub struct LlamaServer {
        pub child: Child,
        pub port: u16,
    }

    impl LlamaServer {
        /// Jalankan llama-server dengan paket `.gguf`.
        pub fn start(binary: &PathBuf, gguf: &str, port: u16, ctx: u32) -> Result<Self, String> {
            let child = Command::new(binary)
                .arg("-m")
                .arg(gguf)
                .arg("--port")
                .arg(port.to_string())
                .arg("--ctx-size")
                .arg(ctx.to_string())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("jalankan llama-server gagal: {e}"))?;
            Ok(Self { child, port })
        }

        /// Masih hidup?
        pub fn is_alive(&mut self) -> bool {
            matches!(self.child.try_wait(), Ok(None))
        }

        /// Matikan proses.
        pub fn stop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    impl Drop for LlamaServer {
        fn drop(&mut self) {
            self.stop();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use server::find_llama_server;
#[cfg(not(target_arch = "wasm32"))]
pub use server::LlamaServer;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permintaan_json_valid() {
        let s = chat_request_json(
            "Kamu Aria.",
            &[("user", "hai"), ("assistant", "halo!")],
            "lagi sibuk?",
            0.8,
        );
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["stream"], false);
        let msgs = v["messages"].as_array().unwrap();
        assert_eq!(msgs.len(), 4);
        assert_eq!(msgs[0]["role"], "system");
        assert_eq!(msgs[3]["content"], "lagi sibuk?");
    }

    #[test]
    fn urai_balasan() {
        let ok = r#"{"choices":[{"message":{"role":"assistant","content":"  Halo juga!  "}}]}"#;
        assert_eq!(parse_chat_reply(ok).as_deref(), Some("Halo juga!"));
        assert!(parse_chat_reply("{\"error\":\"x\"}").is_none());
        assert!(parse_chat_reply("bukan json").is_none());
    }

    #[test]
    fn endpoint_lokal() {
        assert!(endpoint(DEFAULT_PORT).starts_with("http://127.0.0.1:"));
    }
}
