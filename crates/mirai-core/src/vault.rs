// mirai-core — vault.rs: ekspor/impor arsip satu berkas (R8).
//
// Format arsip: ZIP standar (metode tersimpan/stored, tanpa kompresi)
// sehingga bisa dibuka alat apa pun. Isi:
//   manifest.json  — versi aplikasi, waktu ekspor, versi skema
//   data.json      — Dump seluruh tabel (semua data karakter/obrolan/…)
//   files/...      — avatar, galeri gambar, audio (berkas aset)
//
// Penulis/pembaca ZIP ditulis sendiri (tanpa dependensi) khusus metode
// stored + CRC32 — kecil, deterministik, dan diuji memutar balik.

use crate::model::Dump;
use serde_json::json;

pub const MANIFEST_NAME: &str = "manifest.json";
pub const DATA_NAME: &str = "data.json";
pub const FILES_PREFIX: &str = "files/";
pub const SCHEMA_VERSION: i64 = 1;

// ---------------------------------------------------------------------------
// CRC32 (IEEE 802.3) — bitwise, tanpa tabel.
// ---------------------------------------------------------------------------

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

// ---------------------------------------------------------------------------
// Penulis ZIP (stored)
// ---------------------------------------------------------------------------

struct Entry {
    name: String,
    crc: u32,
    size: u32,
    offset: u32,
}

/// Rakit ZIP dari daftar (nama, isi). Nama dipisah '/'.
pub fn zip_build(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<Entry> = Vec::new();

    for (name, data) in entries {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let nb = name.as_bytes();

        // Local file header
        out.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 names
        out.extend_from_slice(&0u16.to_le_bytes()); // method: stored
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // compressed
        out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // uncompressed
        out.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(nb);
        out.extend_from_slice(data);

        central.push(Entry { name: name.clone(), crc, size: data.len() as u32, offset });
    }

    let cd_start = out.len() as u32;
    for e in &central {
        let nb = e.name.as_bytes();
        out.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version made by
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // method
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&0u16.to_le_bytes()); // date
        out.extend_from_slice(&e.crc.to_le_bytes());
        out.extend_from_slice(&e.size.to_le_bytes()); // compressed size
        out.extend_from_slice(&e.size.to_le_bytes()); // uncompressed size
        out.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra
        out.extend_from_slice(&0u16.to_le_bytes()); // comment
        out.extend_from_slice(&0u16.to_le_bytes()); // disk number
        out.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        out.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        out.extend_from_slice(&e.offset.to_le_bytes());
        out.extend_from_slice(nb);
    }
    let cd_size = out.len() as u32 - cd_start;

    // End of central directory
    out.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // disk
    out.extend_from_slice(&0u16.to_le_bytes()); // cd disk
    out.extend_from_slice(&(central.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len
    out
}

// ---------------------------------------------------------------------------
// Pembaca ZIP (stored)
// ---------------------------------------------------------------------------

fn le_u16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
fn le_u32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// Baca ZIP metode stored. Mengembalikan (nama, isi) semua entri.
/// Entri terkompresi (method != 0) ditolak dengan pesan jelas.
pub fn zip_read(data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    // Cari EOCD dari belakang.
    let mut eocd = None;
    if data.len() >= 22 {
        for i in (0..data.len() - 21).rev() {
            if le_u32(data, i) == 0x0605_4b50 {
                eocd = Some(i);
                break;
            }
        }
    }
    let eocd = eocd.ok_or_else(|| "bukan arsip ZIP (EOCD tidak ditemukan)".to_string())?;
    let count = le_u16(data, eocd + 10) as usize;
    let cd_start = le_u32(data, eocd + 16) as usize;

    let mut out = Vec::with_capacity(count);
    let mut at = cd_start;
    for _ in 0..count {
        if at + 46 > data.len() || le_u32(data, at) != 0x0201_4b50 {
            return Err("direktori pusat rusak".into());
        }
        let method = le_u16(data, at + 10);
        let size = le_u32(data, at + 24) as usize;
        let name_len = le_u16(data, at + 28) as usize;
        let extra_len = le_u16(data, at + 30) as usize;
        let comment_len = le_u16(data, at + 32) as usize;
        let local_off = le_u32(data, at + 42) as usize;
        let name = String::from_utf8_lossy(&data[at + 46..at + 46 + name_len]).into_owned();

        // Local header: ukuran sebenarnya (bisa beda bila data descriptor).
        if local_off + 30 > data.len() || le_u32(data, local_off) != 0x0403_4b50 {
            return Err(format!("header lokal rusak untuk {name}"));
        }
        let l_name = le_u16(data, local_off + 26) as usize;
        let l_extra = le_u16(data, local_off + 28) as usize;
        let data_at = local_off + 30 + l_name + l_extra;
        if data_at + size > data.len() {
            return Err(format!("isi {name} terpotong"));
        }
        if method != 0 {
            return Err(format!("entri {name} terkompresi; hanya stored yang didukung"));
        }
        let body = data[data_at..data_at + size].to_vec();
        let crc = le_u32(data, local_off + 14);
        if crc32(&body) != crc {
            return Err(format!("CRC {name} tidak cocok (berkas rusak?)"));
        }
        out.push((name, body));
        at += 46 + name_len + extra_len + comment_len;
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Arsip MiraiMirror
// ---------------------------------------------------------------------------

/// Rakit arsip penuh dari dump + daftar berkas aset (path relatif, isi).
pub fn build_archive(dump: &Dump, files: Vec<(String, Vec<u8>)>, app_version: &str) -> Vec<u8> {
    let manifest = json!({
        "app": "miraimirror",
        "schema": SCHEMA_VERSION,
        "version": app_version,
        "exported_at": crate::now_ms(),
    })
    .to_string();
    let data = serde_json::to_string(dump).unwrap_or_else(|_| "{}".into());

    let mut entries: Vec<(String, Vec<u8>)> = vec![
        (MANIFEST_NAME.into(), manifest.into_bytes()),
        (DATA_NAME.into(), data.into_bytes()),
    ];
    for (rel, bytes) in files {
        let rel = rel.trim_start_matches('/');
        entries.push((format!("{FILES_PREFIX}{rel}"), bytes));
    }
    zip_build(&entries)
}

/// Hasil impor: dump + berkas aset (nama relatif tanpa awalan files/).
#[derive(Debug)]
pub struct ArchiveImport {
    pub dump: Dump,
    pub files: Vec<(String, Vec<u8>)>,
}

/// Buka arsip dan urai menjadi dump + berkas. Memvalidasi manifest.
pub fn parse_archive(bytes: &[u8]) -> Result<ArchiveImport, String> {
    let entries = zip_read(bytes)?;
    let mut manifest: Option<String> = None;
    let mut dump: Option<Dump> = None;
    let mut files = Vec::new();
    for (name, body) in entries {
        match name.as_str() {
            MANIFEST_NAME => {
                manifest = Some(String::from_utf8_lossy(&body).into_owned());
            }
            DATA_NAME => {
                let d: Dump = serde_json::from_slice(&body)
                    .map_err(|e| format!("data.json rusak: {e}"))?;
                dump = Some(d);
            }
            n if n.starts_with(FILES_PREFIX) => {
                files.push((n[FILES_PREFIX.len()..].to_string(), body));
            }
            _ => {} // entri tak dikenal diabaikan
        }
    }
    let manifest = manifest.ok_or("manifest.json tidak ada — bukan arsip MiraiMirror")?;
    let m: serde_json::Value =
        serde_json::from_str(&manifest).map_err(|e| format!("manifest rusak: {e}"))?;
    if m.get("app").and_then(|v| v.as_str()) != Some("miraimirror") {
        return Err("arsip bukan dari MiraiMirror".into());
    }
    let dump = dump.ok_or("data.json tidak ada dalam arsip")?;
    Ok(ArchiveImport { dump, files })
}

/// Kumpulkan berkas aset terkait karakter dari folder berkas (desktop).
/// Mengembalikan (path relatif terhadap files_root, isi).
pub fn collect_files(root: &std::path::Path, rel_paths: &[String]) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for rel in rel_paths {
        let p = root.join(rel);
        if let Ok(b) = std::fs::read(&p) {
            out.push((rel.replace('\\', "/"), b));
        }
    }
    out
}

/// Tulis berkas aset hasil impor ke folder berkas (desktop).
pub fn write_files(root: &std::path::Path, files: &[(String, Vec<u8>)]) -> Result<usize, String> {
    let mut n = 0;
    for (rel, bytes) in files {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("buat folder gagal: {e}"))?;
        }
        std::fs::write(&p, bytes).map_err(|e| format!("tulis {rel} gagal: {e}"))?;
        n += 1;
    }
    Ok(n)
}

/// Ukuran berkas di disk (0 bila tidak ada) — transparansi ruang (PRD).
pub fn file_size(path: &str) -> i64 {
    std::fs::metadata(path).map(|m| m.len() as i64).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn sample_dump() -> Dump {
        Dump {
            characters: vec![Character {
                id: "a1".into(),
                name: "Aria".into(),
                avatar_path: Some("avatars/a1.svg".into()),
                traits: vec!["hangat".into()],
                speech_style: "santai".into(),
                backstory: "kota pelabuhan".into(),
                greeting: "Halo".into(),
                voice_id: "lembut".into(),
                is_adult: false,
                tags: vec!["bawaan".into()],
                builtin: true,
                created_at: 1,
            }],
            model_packs: vec![ModelPack {
                id: "p1".into(),
                kind: "text".into(),
                name: "contoh.gguf".into(),
                file_path: "/x/contoh.gguf".into(),
                size_bytes: 123,
                installed_at: 2,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn crc32_dan_zip_putar_balik() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926, "nilai uji standar CRC32");

        let entries = vec![
            ("manifest.json".to_string(), b"{\"app\":\"miraimirror\"}".to_vec()),
            ("files/a.txt".to_string(), b"halo dunia".to_vec()),
        ];
        let zip = zip_build(&entries);
        let back = zip_read(&zip).unwrap();
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].0, "manifest.json");
        assert_eq!(back[1].1, b"halo dunia");
    }

    #[test]
    fn arsip_lengkap_putar_balik() {
        let files = vec![("avatars/a1.svg".into(), b"<svg/>".to_vec())];
        let bytes = build_archive(&sample_dump(), files.clone(), "0.1.0");
        let imp = parse_archive(&bytes).unwrap();
        assert_eq!(imp.dump, sample_dump());
        assert_eq!(imp.files, files);
    }

    #[test]
    fn arsip_asing_ditolak() {
        let bytes = zip_build(&vec![("lain.txt".to_string(), vec![1, 2, 3])]);
        let err = parse_archive(&bytes).unwrap_err();
        assert!(err.contains("MiraiMirror") || err.contains("manifest"), "{err}");
        assert!(parse_archive(b"bukan zip").is_err());
    }
}
