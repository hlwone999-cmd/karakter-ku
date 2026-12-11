// mirai-core — state.rs: data awal (karakter bawaan) + kunci PIN.
//
// Karakter bawaan adalah konten orisinal (PRD catatan legal: jangan
// memakai aset pihak lain). `ensure_seed` idempoten — aman dipanggil
// setiap kali aplikasi mulai.

use crate::model::Character;
use crate::store::{SResult, Store};
use sha2::{Digest, Sha256};

/// Tiga karakter bawaan.
pub fn builtin_characters(now: i64) -> Vec<Character> {
    vec![
        Character {
            id: "builtin-aria".into(),
            name: "Aria".into(),
            avatar_path: None,
            traits: vec!["hangat".into(), "peka".into(), "penyimak".into()],
            speech_style: "santai".into(),
            backstory: "Sahabat virtual yang tumbuh di kota pelabuhan; gemar mendengarkan cerita orang dan menabung kutipan langit sore.".into(),
            greeting: "Halo! Aku Aria. Hari kamu bagaimana? Cerita aja, aku menyimak.".into(),
            voice_id: "lembut-1".into(),
            is_adult: false,
            tags: vec!["bawaan".into(), "harian".into()],
            builtin: true,
            created_at: now,
        },
        Character {
            id: "builtin-kael".into(),
            name: "Kael".into(),
            avatar_path: None,
            traits: vec!["berani".into(), "riang".into(), "pengamat".into()],
            speech_style: "petualang".into(),
            backstory: "Pemandu jalan sejak muda; mencatat peta rute, cuaca, dan tempat makan enak di setiap kota yang ia lewati.".into(),
            greeting: "Aduh, akhirnya sampai! Aku Kael — sudah lama tidak ada yang mau ikut petualangan. Mau mulai dari mana?".into(),
            voice_id: "tegas-1".into(),
            is_adult: false,
            tags: vec!["bawaan".into(), "cerita".into()],
            builtin: true,
            created_at: now + 1,
        },
        Character {
            id: "builtin-nao".into(),
            name: "Nao".into(),
            avatar_path: None,
            traits: vec!["permurah".into(), "welas-asih".into(), "gilang-gemilang".into()],
            speech_style: "tsundere".into(),
            backstory: "Tetangga sekelas yang katanya tidak peduli, tapi selalu ingat jadwal semua orang — termasuk milikmu.".into(),
            greeting: "H-hah? Datang juga akhirnya. Aku Nao. J-jangan salah paham, aku cuma kebetulan ada waktu, oke?".into(),
            voice_id: "cerah-1".into(),
            is_adult: false,
            tags: vec!["bawaan".into(), "lucu".into()],
            builtin: true,
            created_at: now + 2,
        },
    ]
}

/// Pastikan karakter bawaan sudah ada (sekali seumur data).
pub fn ensure_seed(store: &dyn Store) -> SResult<()> {
    let has_builtin = store
        .dump()?
        .characters
        .iter()
        .any(|c| c.builtin);
    if has_builtin {
        return Ok(());
    }
    for c in builtin_characters(crate::now_ms()) {
        store.put_character(&c)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// PIN (kunci aplikasi) — hash salted SHA-256, 10_000 iterasi.
// ---------------------------------------------------------------------------

const PIN_ITER: u32 = 10_000;

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

fn mix_repeat(salt: &str, pin: &str) -> String {
    let mut cur = format!("{salt}:{pin}");
    for _ in 0..PIN_ITER {
        let mut h = Sha256::new();
        h.update(cur.as_bytes());
        h.update(salt.as_bytes());
        cur = h
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
    }
    cur
}

/// Hash PIN → disimpan di settings (`pin_hash`) berformat `salt$hash`.
pub fn pin_hash(pin: &str) -> String {
    let salt = new_salt();
    let h = mix_repeat(&salt, pin);
    format!("{salt}${h}")
}

/// Verifikasi PIN terhadap hash tersimpan.
pub fn verify_pin(pin: &str, stored: &str) -> bool {
    let Some((salt, expected)) = stored.split_once('$') else { return false };
    let h = mix_repeat(salt, pin);
    // Pembandingan konstan-waktu sederhana.
    let a = h.as_bytes();
    let b = expected.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Salt acak 16 byte heksa. Desktop: /dev/urandom; web: campuran waktu.
pub fn new_salt() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::io::Read;
        let mut buf = [0u8; 16];
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            if f.read_exact(&mut buf).is_ok() {
                return buf.iter().map(|b| format!("{b:02x}")).collect();
            }
        }
    }
    // Fallback (wasm / urandom tidak tersedia): campuran waktu + counter.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let raw = format!("{now}-{}", std::process::id().wrapping_add(1) as u128);
    sha256_hex(raw.as_bytes())[..32].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::MemStore;

    #[test]
    fn seed_idempoten_dan_isi_lengkap() {
        let s = MemStore::new();
        ensure_seed(&s).unwrap();
        ensure_seed(&s).unwrap();
        let chars = s.characters().unwrap();
        assert_eq!(chars.len(), 3);
        for c in &chars {
            assert!(c.builtin);
            assert!(!c.greeting.is_empty());
            assert!(!c.backstory.is_empty());
            assert!(c.name != c.id);
            assert!(!c.is_adult);
        }
        // Ada gaya berbeda supaya terasa hidup.
        let styles: std::collections::HashSet<&str> =
            chars.iter().map(|c| c.speech_style.as_str()).collect();
        assert!(styles.len() >= 3);
    }

    #[test]
    fn pin_hash_verifikasi() {
        let h = pin_hash("1234");
        assert_ne!(h, pin_hash("1234"), "salt acak → hash beda tiap kali");
        assert!(verify_pin("1234", &h));
        assert!(!verify_pin("9999", &h));
        assert!(!verify_pin("1234", "ngawur"));
    }

    #[test]
    fn seed_tidak_duplikasi_dengan_dump() {
        let s = MemStore::new();
        ensure_seed(&s).unwrap();
        let d = s.dump().unwrap();
        assert_eq!(d.characters.len(), 3);
    }
}
