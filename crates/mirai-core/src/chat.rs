// mirai-core — chat.rs: mesin teks lokal bawaan (persona engine).
//
// R1 "ngobrol pertama < 60 detik": aplikasi bisa membalas SEKARANG juga,
// tanpa paket model, 100% offline dan deterministik (seed = nomor giliran).
// Karakter lain (llama.cpp server lokal) dipasang lewat lapisan paket —
// lihat llama.rs / docs/MODEL-PACKS.md; gaya keluaran keduanya disamakan.
//
// Komposisi balasan: akuan → kalimat cermin (kata kunci pengguna) →
// callback ingatan → gema latar → pertanyaan lanjutan, semua dibumbui
// khas gaya bicara karakter.

pub mod persona;

use crate::model::{Character, Memory, Message};
use persona::style;

/// Kata kunci terbaik dari pesan pengguna (kata benda umum: panjang & bukan
/// stopword). Mengembalikan `None` bila pesan hanya sapaan.
pub fn keyword_of(text: &str) -> Option<String> {
    let stop = [
        "halo", "hai", "hei", "kamu", "kita", "aku", "saya", "yang", "dan", "atau", "tapi",
        "apa", "gimana", "bagaimana", "kenapa", "kok", "dengan", "untuk", "dari", "itu",
        "ini", "adalah", "bisa", "mau", "ingin", "banget", "saja", "aja", "dulu", "nanti",
        "hari", "lagi", "udah", "sudah", "belum", "kalau", "kalo", "biar", "gemana",
    ];
    text.chars()
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 5 && !stop.contains(w))
        .max_by_key(|w| w.chars().count())
        .map(|w| w.to_string())
}

/// Gema dari latar cerita: potong kalimat pertama backstory jadi referensi.
fn backstory_hook(c: &Character) -> Option<String> {
    let first = c.backstory.split(['.', '!', '?']).next()?.trim();
    if first.chars().count() > 12 {
        Some(first.to_string())
    } else {
        None
    }
}

/// Balasan karakter untuk satu pesan pengguna.
///
/// * `turn` — nomor pesan dalam sesi (dipakai sebagai seed agar balasan
///   bervariasi antar-giliran tapi tetap deterministik → bisa diuji).
/// * `memories` — ingatan karakter (sudah difilter relevansi oleh pemanggil
///   bila perlu; fungsi ini memilih sendiri 1 fakta paling relevan).
pub fn generate_reply(
    c: &Character,
    user_text: &str,
    memories: &[Memory],
    turn: usize,
) -> String {
    let s = style(&c.speech_style);
    let seed = turn;

    // 1) Akuan khas gaya.
    let mut out = s.ack[seed % s.ack.len()].to_string();

    // 2) Kalimat cermin dari kata kunci pengguna.
    if let Some(kw) = keyword_of(user_text) {
        out.push(' ');
        out.push_str(&s.mirror[seed % s.mirror.len()].replace("{kw}", &kw));
    }

    // 3) Callback ingatan paling relevan (sekali tiap 2 giliran).
    if seed % 2 == 1 && !memories.is_empty() {
        if let Some(m) = crate::memory::top_memories(memories, user_text, 1).first() {
            out.push(' ');
            out.push_str(&s.recall.replace("{fact}", &m.content));
        }
    }

    // 4) Gema latar cerita (tiap 3 giliran).
    if seed % 3 == 0 {
        if let Some(hook) = backstory_hook(c) {
            out.push(' ');
            out.push_str(&s.origin.replace("{origin}", &hook));
        }
    }

    // 5) Pertanyaan lanjutan (penjaga aliran percakapan).
    out.push(' ');
    out.push_str(s.questions[seed % s.questions.len()]);

    // 6) Sentuhan gaya penutup.
    if !s.tail.is_empty() && seed % 2 == 0 {
        out.push(' ');
        out.push_str(s.tail[seed % s.tail.len()]);
    }
    out
}

/// Tiga pratinjau balasan untuk Studio Karakter ("coba 3 balasan").
pub fn preview_replies(c: &Character, sample_text: &str, n: usize) -> Vec<String> {
    (0..n.max(1))
        .map(|i| generate_reply(c, sample_text, &[], i))
        .collect()
}

/// Ringkasan otomatis sesi yang panjang (PRD: dibuat tiap percakapan
/// jadi panjang). Ekstraktif: kutip isi pesan pengguna penting.
pub fn summarize(messages: &[Message]) -> String {
    let users: Vec<&Message> =
        messages.iter().filter(|m| m.role == "user").collect();
    if users.is_empty() {
        return String::new();
    }
    let mut parts: Vec<String> = Vec::new();
    for m in users.iter().take(3) {
        let snippet: String = m.content.chars().take(80).collect();
        parts.push(snippet);
    }
    if users.len() > 3 {
        parts.push(format!("(dan {} pesan lain)", users.len() - 3));
    }
    format!("Sesi sebelumnya membahas: {}.", parts.join("; "))
}

/// Judul sesi otomatis dari pesan pertama.
pub fn title_for(text: &str) -> String {
    let t = text.trim();
    if t.is_empty() {
        return "Obrolan baru".into();
    }
    let first = t.split(['.', '!', '?', '\n']).next().unwrap_or(t).trim();
    let short: String = first.chars().take(38).collect();
    if short.len() < first.len() {
        format!("{short}…")
    } else {
        short
    }
}

/// Pecah teks jadi potongan untuk tampil bertahap (PRD: "aliran bertahap").
pub fn chunk_stream(text: &str, words_per_chunk: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut n = 0usize;
    for w in text.split(' ') {
        if n >= words_per_chunk.max(1) {
            out.push(std::mem::take(&mut cur));
            n = 0;
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
        n += 1;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Character;

    fn char_with(style: &str) -> Character {
        Character {
            id: "a1".into(),
            name: "Aria".into(),
            avatar_path: None,
            traits: vec!["hangat".into(), "peka".into()],
            speech_style: style.into(),
            backstory: "Sahabat virtual yang tumbuh di kota pelabuhan dan gemar mendengarkan cerita orang lain.".into(),
            greeting: "Halo! Aku Aria.".into(),
            voice_id: "lembut-1".into(),
            is_adult: false,
            tags: vec![],
            builtin: true,
            created_at: 1,
        }
    }

    #[test]
    fn balasan_tidak_kosong_dan_sebut_kata_kunci() {
        let c = char_with("santai");
        let r = generate_reply(&c, "Aku lagi mikirin pekerjaan baru", &[], 0);
        assert!(!r.is_empty());
        assert!(r.to_lowercase().contains("pekerja"), "kata kunci harus muncul: {r}");
    }

    #[test]
    fn deterministik_per_giliran_dan_beda_antar_giliran() {
        let c = char_with("tsundere");
        let a = generate_reply(&c, "bagaimana cara belajar gitar", &[], 1);
        let b = generate_reply(&c, "bagaimana cara belajar gitar", &[], 1);
        let d = generate_reply(&c, "bagaimana cara belajar gitar", &[], 2);
        assert_eq!(a, b, "seed sama → teks sama");
        assert_ne!(a, d, "giliran beda → variasi");
    }

    #[test]
    fn callback_ingatan_muncul() {
        let c = char_with("santai");
        let mems = vec![crate::model::Memory {
            id: "m1".into(),
            character_id: "a1".into(),
            content: "Pengguna suka kopi pahit".into(),
            source_message_id: None,
            importance: 3,
            created_at: crate::now_ms(),
        }];
        // Giliran ganjil (seed % 2 == 1) memunculkan recall.
        let r = generate_reply(&c, "aku haus banget", &mems, 1);
        assert!(r.contains("kopi"), "{r}");
    }

    #[test]
    fn pratinjau_tiga_balasan() {
        let c = char_with("formal");
        let v = preview_replies(&c, "aku ingin belajar memasak", 3);
        assert_eq!(v.len(), 3);
        assert!(v.iter().all(|s| !s.is_empty()));
    }

    #[test]
    fn ringkasan_dan_judul() {
        let mk = |role: &str, txt: &str| Message {
            id: crate::new_id(),
            conversation_id: "c".into(),
            role: role.into(),
            content: txt.into(),
            audio_path: None,
            tokens: 1,
            created_at: 0,
        };
        let msgs = vec![
            mk("user", "Aku mau cerita tentang rencana liburan"),
            mk("character", "wah seru"),
            mk("user", "kupegang anggaran ketat"),
        ];
        let s = summarize(&msgs);
        assert!(s.contains("liburan"));
        assert_eq!(title_for("aku mau cerita tentang rencana liburan. seru!"), "aku mau cerita tentang rencana liburan");
    }

    #[test]
    fn potongan_stream() {
        let c = chunk_stream("satu dua tiga empat lima enam", 2);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0], "satu dua");
    }
}
