// mirai-core — memory.rs: ingatan obrolan (R3).
//
// Ekstraksi fakta dari pesan pengguna (heuristik bahasa Indonesia) dan
// pemilihan ingatan relevan untuk konteks (skor kemiripan kata kunci +
// kepentingan + kebaruan). Semua lokal, tanpa jaringan.

use crate::model::Memory;
use std::collections::HashSet;

/// Teks huruf kecil tanpa mengubah tanda baca (untuk pencarian pola).
fn lower(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).collect()
}

/// Bentuk kanonis untuk pembandingan: hanya huruf/angka, spasi tunggal.
fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Norm + buang kata ganti orang — dipakai pembanding duplikat agar
/// "aku suka X" dan "Pengguna suka X" dianggap sama.
fn cmp_norm(s: &str) -> String {
    norm(s)
        .split_whitespace()
        .filter(|w| !PRONOUNS.contains(w))
        .collect::<Vec<_>>()
        .join(" ")
}

const PRONOUNS: [&str; 4] = ["aku", "saya", "gw", "pengguna"];

/// Potong klausa pada teks lowercase: ambil sampai tanda akhir kalimat/koma.
/// Mengembalikan potongan dari teks ASLI bila panjang byte cocok (umum),
/// agar kapitalisasi asli terjaga ("Budi", bukan "budi").
fn clause_of(orig: &str, low: &str, start: usize) -> String {
    let end = low[start..]
        .find(['.', '!', '?', ',', ';'])
        .map(|i| start + i)
        .unwrap_or(low.len());
    let raw = if orig.len() == low.len() {
        &orig[start..end]
    } else {
        &low[start..end]
    };
    raw.trim().to_string()
}

/// Fakta baru hasil ekstraksi: (isi, kepentingan 1–5).
pub struct Extracted {
    pub content: String,
    pub importance: i64,
}

/// Ekstrak fakta dari SATU pesan pengguna.
///
/// Heuristik yang didukung (kepentingan):
/// * "ingat: X" → 5 (permintaan eksplisit pengguna)
/// * "namaku/nama saya/panggil aku X" → 5
/// * "aku suka / saya suka / gw suka X" → 3
/// * "aku benci / aku tidak suka X" → 3
/// * "aku tinggal di X" → 4
/// * "aku kerja di/sebagai X" → 4
/// * "ulang tahunku/ultahku X" → 4
/// * "aku punya <hewan/saudara>..." → 3
/// * "aku sedang belajar / aku belajar X" → 2
pub fn extract_memories(text: &str) -> Vec<Extracted> {
    let orig = text;
    let t = lower(text);
    let mut out: Vec<Extracted> = Vec::new();

    let mut push = |content: String, importance: i64| {
        let c = content.trim().to_string();
        if c.chars().count() >= 4 {
            out.push(Extracted { content: c, importance });
        }
    };

    // 1) Permintaan eksplisit: "ingat: X" (pencarian pada lowercase agar
    //    titik dua tetap terbaca; isi diambil dari teks asli).
    for mark in ["ingat:", "catat:"] {
        if let Some(pos) = t.find(mark) {
            let c = clause_of(orig, &t, pos + mark.len());
            push(c, 5);
        }
    }

    // 2) Nama pengguna.
    for (mark, prefix) in [
        ("namaku", "Pengguna bernama"),
        ("nama saya", "Pengguna bernama"),
        ("panggil aku", "Pengguna bernama"),
    ] {
        if let Some(pos) = t.find(mark) {
            let c = clause_of(orig, &t, pos + mark.len());
            if !c.is_empty() {
                push(format!("{prefix} {c}"), 5);
            }
        }
    }

    // 3) Pola umum "aku/saya/gw <predikat> X" → "Pengguna <predikat> X".
    let marks: &[(&str, i64)] = &[
        ("aku suka", 3),
        ("saya suka", 3),
        ("gw suka", 3),
        ("aku benci", 3),
        ("aku tidak suka", 3),
        ("aku tinggal di", 4),
        ("aku kerja di", 4),
        ("aku kerja sebagai", 4),
        ("aku belajar", 2),
        ("aku sedang belajar", 2),
    ];
    for (mark, imp) in marks {
        if let Some(pos) = t.find(mark) {
            let phrase = clause_of(orig, &t, pos);
            let phrase_low = clause_of(orig, &t, pos).to_lowercase();
            // Buang kata ganti orang di awal frasa, ganti "Pengguna".
            let stripped = phrase_low
                .strip_prefix("aku ")
                .or_else(|| phrase_low.strip_prefix("saya "))
                .or_else(|| phrase_low.strip_prefix("gw "))
                .unwrap_or(&phrase_low);
            // Pertahankan huruf asli dari bagian predikatnya bila bisa.
            let pretty = if phrase.len() == phrase_low.len() {
                &phrase[phrase.len() - stripped.len()..]
            } else {
                stripped
            };
            push(format!("Pengguna {pretty}"), *imp);
        }
    }

    // 4) Ulang tahun.
    for mark in ["ulang tahunku", "ultahku", "ulang tahun saya"] {
        if let Some(pos) = t.find(mark) {
            let c = clause_of(orig, &t, pos + mark.len());
            if !c.is_empty() {
                push(format!("Ulang tahun pengguna: {c}"), 4);
            }
        }
    }

    // 5) Hewan / saudara.
    for mark in ["aku punya", "saya punya"] {
        if let Some(pos) = t.find(mark) {
            let c = clause_of(orig, &t, pos + mark.len());
            let cl = c.to_lowercase();
            let interesting = [
                "kucing", "anjing", "burung", "kelinci", "ikan", "kakak", "adik", "saudara",
            ];
            if interesting.iter().any(|k| cl.starts_with(k)) {
                push(format!("Pengguna punya {c}"), 3);
            }
        }
    }

    // Hilangkan duplikat persis di dalam pesan yang sama.
    let mut seen = HashSet::new();
    out.retain(|e| seen.insert(norm(&e.content)));
    out
}

/// Apakah fakta baru "dupe" dari yang lama? (sama setelah kata ganti
/// dibuang, atau saling memuat dengan panjang mirip).
pub fn is_duplicate(new: &str, existing: &[Memory]) -> bool {
    let n = cmp_norm(new);
    if n.is_empty() {
        return true;
    }
    existing.iter().any(|m| {
        let e = cmp_norm(&m.content);
        e == n
            || (e.contains(&n) && (n.len() as f64) >= 0.6 * e.len() as f64)
            || (n.contains(&e) && (e.len() as f64) >= 0.6 * n.len() as f64)
    })
}

const STOP: [&str; 12] = [
    "dan", "yang", "untuk", "dengan", "dari", "itu", "ini", "akan", "sudah", "kepada", "aku",
    "pengguna",
];

fn tokens(s: &str) -> HashSet<String> {
    norm(s)
        .split_whitespace()
        .filter(|w| {
            let w: &str = w;
            w.len() >= 3 && !STOP.contains(&w)
        })
        .map(|w| w.to_string())
        .collect()
}

/// Skor relevansi ingatan terhadap teks kueri.
/// Kemiripan kata kunci (×2) + bobot kepentingan (×0.6) + bonus kebaruan.
pub fn score_relevance(query: &str, m: &Memory, now_ms: i64) -> f64 {
    let q = tokens(query);
    let mt = tokens(&m.content);
    let overlap = q.intersection(&mt).count() as f64;
    let age_days = ((now_ms - m.created_at).max(0) / 86_400_000) as f64;
    let recency = 1.0 / (1.0 + age_days / 7.0) * 1.5;
    overlap * 2.0 + m.importance as f64 * 0.6 + recency
}

/// Ambil `k` ingatan paling relevan (terurut menurun).
pub fn top_memories<'a>(memories: &'a [Memory], query: &str, k: usize) -> Vec<&'a Memory> {
    let now = crate::now_ms();
    let mut scored: Vec<(f64, &Memory)> =
        memories.iter().map(|m| (score_relevance(query, m, now), m)).collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.into_iter().take(k).map(|(_, m)| m).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem(content: &str, imp: i64, created: i64) -> Memory {
        Memory {
            id: crate::new_id(),
            character_id: "a1".into(),
            content: content.into(),
            source_message_id: None,
            importance: imp,
            created_at: created,
        }
    }

    #[test]
    fn ekstraksi_nama_dan_suka() {
        let v = extract_memories("Halo! Namaku Budi dan aku suka kopi pahit");
        assert!(v.iter().any(|e| e.content.contains("Budi") && e.importance == 5));
        assert!(v.iter().any(|e| e.content.contains("kopi pahit") && e.importance == 3));
    }

    #[test]
    fn ekstraksi_ingat_eksplisit() {
        let v = extract_memories("ingat: jangan sarankan kopi malam");
        assert_eq!(v.len(), 1);
        assert!(v[0].content.contains("jangan sarankan kopi malam"));
        assert_eq!(v[0].importance, 5);
    }

    #[test]
    fn ekstraksi_tinggal_dan_hewan() {
        let v = extract_memories("aku tinggal di Bandung. aku punya kucing bernama Mochi");
        assert!(v.iter().any(|e| e.content.contains("Bandung") && e.importance == 4));
        assert!(v.iter().any(|e| e.content.contains("kucing") && e.importance == 3));
    }

    #[test]
    fn tidak_suka_terbaca_benar() {
        let v = extract_memories("aku tidak suka makanan pedas");
        assert!(v.iter().any(|e| e.content.contains("tidak suka makanan pedas")));
    }

    #[test]
    fn pesan_biasa_tanpa_fakta() {
        assert!(extract_memories("kamu lagi apa hari ini?").is_empty());
    }

    #[test]
    fn duplikat_terdeteksi() {
        let lama = vec![mem("Pengguna suka kopi pahit", 3, 0)];
        assert!(is_duplicate("aku suka kopi pahit", &lama));
        assert!(is_duplicate("Pengguna suka kopi pahit", &lama));
        assert!(!is_duplicate("aku suka teh manis", &lama));
    }

    #[test]
    fn relevansi_mengutamakan_kata_kunci() {
        let now = crate::now_ms();
        let list = vec![
            mem("Pengguna suka kopi pahit", 3, now),
            mem("Pengguna punya kucing bernama Mochi", 3, now),
        ];
        let top = top_memories(&list, "buatkan aku kopi yang pas", 1);
        assert!(top[0].content.contains("kopi"));
    }
}
