// mirai-core — imagegen.rs: mesin gambar lokal bawaan (R5).
//
// Gambar dibuat prosedural dari hash (prompt + karakter): adegan berlapis
// (gradien langit, pendaran bulan, bintang, siluet lanskap pilihan kata
// kunci). Deterministik, tanpa jaringan, tanpa paket.
//
// Dua keluaran dari Scene yang sama:
//  * `Scene`  → dirender sebagai CSS art di UI (kebijakan resource
//               framework menolak data:URL non-raster, jadi tampilan
//               memakai elemen div + clip-path — hasil visual identik).
//  * `encode_png` → berkas PNG asli di disk (galeri, avatar, ekspor arsip,
//               transparansi ruang disk).

/// FNV-1a 64-bit — hash string menjadi seed.
pub fn hash64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Penggeser acak deterministik.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 16
    }
    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        lo + (self.next() % (hi - lo + 1).max(1))
    }
}

pub type Rgb = (u8, u8, u8);

/// Konversi HSL → RGB.
pub fn hsl(h: f64, s: f64, l: f64) -> Rgb {
    let h = h.rem_euclid(360.0) / 360.0;
    let a = s * l.min(1.0 - l);
    let f = |n: f64| {
        let k = (n + h * 12.0).rem_euclid(12.0);
        let v = l - a * (k - 3.0).min(9.0 - k).min(1.0).max(-1.0);
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    (f(0.0), f(8.0), f(4.0))
}

/// Jenis lanskap — dipilih dari kata kunci prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landscape {
    Night,
    Forest,
    City,
    Sea,
    Mountain,
    Plain,
}

pub fn landscape_of(prompt: &str) -> Landscape {
    let p: String = prompt.chars().flat_map(char::to_lowercase).collect();
    if ["malam", "bintang", "bulan", "star", "moon"].iter().any(|k| p.contains(k)) {
        Landscape::Night
    } else if ["hutan", "pohon", "forest", "taman"].iter().any(|k| p.contains(k)) {
        Landscape::Forest
    } else if ["kota", "gedung", "city", "jalan", "urban"].iter().any(|k| p.contains(k)) {
        Landscape::City
    } else if ["laut", "ombak", "pantai", "sea", "pelabuhan"].iter().any(|k| p.contains(k)) {
        Landscape::Sea
    } else if ["gunung", "bukit", "mountain", "lembah"].iter().any(|k| p.contains(k)) {
        Landscape::Mountain
    } else {
        Landscape::Plain
    }
}

/// Titik poligon (koordinat piksel dalam Scene).
pub type Pt = (u32, u32);

/// Adegan hasil generator.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub w: u32,
    pub h: u32,
    pub bg_top: Rgb,
    pub bg_bot: Rgb,
    pub accent: Rgb,
    /// (x, y, r) pendaran utama (bulan/matahari).
    pub sun: (u32, u32, u32),
    /// Bintang (malam): (x, y, r).
    pub stars: Vec<(u32, u32, u32)>,
    /// Bola cahaya dekoratif: (x, y, r, alpha 0..1).
    pub orbs: Vec<(u32, u32, u32, f64)>,
    /// Poligon siluet lanskap (gunung/pohon/bukit/ombak).
    pub polys: Vec<(Vec<Pt>, Rgb)>,
    /// Persegi panjang (gedung + jendela, batang pohon, bibir ombak).
    pub rects: Vec<((u32, u32, u32, u32), Rgb)>,
    pub landscape: Landscape,
    /// Inisial untuk avatar (dirender CSS, bukan di PNG).
    pub initials: String,
}

impl Scene {
    /// Adegan dari prompt + nama karakter (deterministik).
    pub fn generate(prompt: &str, char_name: &str, w: u32, h: u32) -> Scene {
        let seed = hash64(&format!("{prompt}|{char_name}"));
        let mut rng = Lcg(seed);
        let hue = (seed % 360) as f64;
        let bg_top = hsl(hue, 0.55, 0.22);
        let bg_bot = hsl(hue + rng.range(20, 60) as f64, 0.5, 0.34);
        let accent = hsl(hue + 150.0, 0.6, 0.5);
        let sil = hsl(hue + 200.0, 0.45, 0.14);
        let base = h * 2 / 3;
        let sun = (
            rng.range(w as u64 / 6, w as u64 * 5 / 6) as u32,
            rng.range(40, (base - 60).max(41) as u64) as u32,
            rng.range(14, 24) as u32,
        );

        let mut stars = Vec::new();
        if landscape_of(prompt) == Landscape::Night {
            for _ in 0..28 {
                stars.push((
                    rng.range(5, (w - 5).max(6) as u64) as u32,
                    rng.range(5, ((base / 3).max(6)) as u64) as u32,
                    rng.range(1, 3) as u32,
                ));
            }
        }

        let mut orbs = Vec::new();
        for _ in 0..3 {
            orbs.push((
                rng.range(20, (w - 20).max(21) as u64) as u32,
                rng.range(30, ((base / 2) + 30).max(31) as u64) as u32,
                rng.range(50, 120) as u32,
                0.14,
            ));
        }

        let mut polys: Vec<(Vec<Pt>, Rgb)> = Vec::new();
        let mut rects: Vec<((u32, u32, u32, u32), Rgb)> = Vec::new();
        match landscape_of(prompt) {
            Landscape::Forest => {
                let mut x = 8u32;
                while x < w - 8 {
                    let th = rng.range(40, 110) as u32;
                    polys.push((
                        vec![
                            (x - th / 4, base),
                            (x + th / 4, base),
                            (x, base - th),
                        ],
                        sil,
                    ));
                    rects.push(((x - 3, base - th / 3, 6, th / 3), (0x4b, 0x3a, 0x2a)));
                    x += rng.range(30, 70) as u32;
                }
            }
            Landscape::City => {
                let mut x = 0u32;
                while x < w {
                    let bw = rng.range(40, 90) as u32;
                    let bh = rng.range(50, 160) as u32;
                    rects.push(((x, base - bh, bw, bh), sil));
                    for _ in 0..rng.range(2, 6) {
                        let wx = x + rng.range(4, (bw.saturating_sub(8)).max(5) as u64) as u32;
                        let wy = base - bh + rng.range(6, (bh.saturating_sub(8)).max(7) as u64) as u32;
                        rects.push(((wx, wy, 5, 6), (0xff, 0xd9, 0x7a)));
                    }
                    x += bw + rng.range(4, 18) as u32;
                }
            }
            Landscape::Sea => {
                for i in 0..3u32 {
                    let y = base + i * 22;
                    if y + 10 < h {
                        rects.push(((0, y, w, 10), sil));
                    }
                }
            }
            _ => {
                let mut x = 0u32;
                while x < w {
                    let peak = (base as u64 - rng.range(30, 110)) as u32;
                    let span = rng.range(80, 160) as u32;
                    polys.push((
                        vec![(x, base), (x + span / 2, peak), (x + span, base)],
                        sil,
                    ));
                    x += span;
                }
            }
        }

        Scene {
            w,
            h,
            bg_top,
            bg_bot,
            accent,
            sun,
            stars,
            orbs,
            polys,
            rects,
            landscape: landscape_of(prompt),
            initials: String::new(),
        }
    }

    /// Avatar: kartu warna + bola dekoratif + inisial (teks dirender CSS).
    pub fn avatar(name: &str, w: u32) -> Scene {
        let seed = hash64(name);
        let mut rng = Lcg(seed);
        let hue = (seed % 360) as f64;
        let bg = hsl(hue, 0.55, 0.4);
        let mut orbs = Vec::new();
        for _ in 0..4 {
            orbs.push((
                rng.range(0, w as u64) as u32,
                rng.range(0, w as u64) as u32,
                rng.range(w as u64 / 8, w as u64 / 3) as u32,
                0.16,
            ));
        }
        let initials: String = name
            .split_whitespace()
            .filter_map(|wd| wd.chars().next())
            .take(2)
            .flat_map(|c| c.to_uppercase())
            .collect();
        Scene {
            w,
            h: w,
            bg_top: bg,
            bg_bot: hsl(hue + 40.0, 0.5, 0.28),
            accent: hsl(hue + 160.0, 0.5, 0.85),
            sun: (w / 2, w / 2, w / 3),
            stars: Vec::new(),
            orbs,
            polys: Vec::new(),
            rects: Vec::new(),
            landscape: Landscape::Plain,
            initials,
        }
    }
}

// ---------------------------------------------------------------------------
// Rasterisasi → PNG
// ---------------------------------------------------------------------------

struct Buf {
    w: usize,
    h: usize,
    px: Vec<u8>, // RGBA
}

impl Buf {
    fn new(w: u32, h: u32) -> Self {
        Buf { w: w as usize, h: h as usize, px: vec![0; (w as usize) * (h as usize) * 4] }
    }

    fn blend(&mut self, x: usize, y: usize, c: Rgb, a: f64) {
        if x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let i = (y * self.w + x) * 4;
        let a = a.clamp(0.0, 1.0);
        for (k, ch) in [c.0, c.1, c.2].iter().enumerate() {
            let d = self.px[i + k] as f64;
            self.px[i + k] = (d * (1.0 - a) + *ch as f64 * a).round() as u8;
        }
        self.px[i + 3] = 255;
    }

    fn fill_rect(&mut self, x0: u32, y0: u32, w: u32, h: u32, c: Rgb, alpha: f64) {
        for y in y0..y0.saturating_add(h).min(self.h as u32) {
            for x in x0..x0.saturating_add(w).min(self.w as u32) {
                self.blend(x as usize, y as usize, c, alpha);
            }
        }
    }

    fn fill_circle(&mut self, cx: u32, cy: u32, r: u32, c: Rgb, alpha: f64) {
        if r == 0 {
            return;
        }
        let r2 = (r * r) as i64;
        let y0 = cy.saturating_sub(r);
        let y1 = (cy + r).min(self.h as u32);
        let x0 = cx.saturating_sub(r);
        let x1 = (cx + r).min(self.w as u32);
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = x as i64 - cx as i64;
                let dy = y as i64 - cy as i64;
                if dx * dx + dy * dy <= r2 {
                    self.blend(x as usize, y as usize, c, alpha);
                }
            }
        }
    }

    /// Isi poligon konveks/umum dengan algoritme scanline.
    fn fill_poly(&mut self, pts: &[Pt], c: Rgb, alpha: f64) {
        if pts.len() < 3 {
            return;
        }
        let min_y = pts.iter().map(|p| p.1).min().unwrap_or(0);
        let max_y = pts.iter().map(|p| p.1).max().unwrap_or(0);
        for y in min_y..=max_y.min(self.h as u32 - 1) {
            let mut xs: Vec<f64> = Vec::new();
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                if (a.1 as i64) == (b.1 as i64) {
                    continue;
                }
                let (ya, yb) = if a.1 < b.1 { (a.1, b.1) } else { (b.1, a.1) };
                if y >= ya && y < yb {
                    let t = (y - ya) as f64 / (yb - ya) as f64;
                    let (xa, xb) = if a.1 < b.1 { (a.0, b.0) } else { (b.0, a.0) };
                    xs.push(xa as f64 + t * (xb as f64 - xa as f64));
                }
            }
            xs.sort_by(|p, q| p.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal));
            let mut k = 0;
            while k + 1 < xs.len() {
                let sx = xs[k].ceil() as i64;
                let ex = xs[k + 1].floor() as i64;
                for x in sx..=ex {
                    if x >= 0 && (x as usize) < self.w {
                        self.blend(x as usize, y as usize, c, alpha);
                    }
                }
                k += 2;
            }
        }
    }
}

/// Rasterisasi Scene → PNG (RGBA, 8-bit, tanpa interlace).
pub fn encode_png(s: &Scene) -> Vec<u8> {
    let mut buf = Buf::new(s.w, s.h);
    // Latar gradien vertikal.
    for y in 0..buf.h {
        let t = y as f64 / (buf.h.max(2) - 1) as f64;
        let c = lerp_rgb(s.bg_top, s.bg_bot, t);
        for x in 0..buf.w {
            buf.blend(x, y, c, 1.0);
        }
    }
    // Bola dekoratif.
    for (x, y, r, a) in &s.orbs {
        buf.fill_circle(*x, *y, *r, s.accent, *a);
    }
    // Pendaran + bulan.
    let (sx, sy, sr) = s.sun;
    buf.fill_circle(sx, sy, sr * 2, s.accent, 0.35);
    buf.fill_circle(sx, sy, sr, (0xff, 0xf7, 0xe0), 0.9);
    // Bintang.
    for (x, y, r) in &s.stars {
        buf.fill_circle(*x, *y, (*r).max(1), (255, 255, 255), 0.85);
    }
    // Siluet poligon.
    for (pts, c) in &s.polys {
        buf.fill_poly(pts, *c, 0.92);
    }
    // Persegi (gedung, jendela, ombak).
    for ((x, y, w, h), c) in &s.rects {
        buf.fill_rect(*x, *y, *w, *h, *c, 0.92);
    }

    // Baris RGBA + filter byte 0.
    let mut raw = Vec::with_capacity((buf.w * 4 + 1) * buf.h);
    for y in 0..buf.h {
        raw.push(0u8);
        raw.extend_from_slice(&buf.px[y * buf.w * 4..(y + 1) * buf.w * 4]);
    }

    let mut png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend((buf.w as u32).to_be_bytes());
    ihdr.extend((buf.h as u32).to_be_bytes());
    ihdr.extend([8u8, 6u8, 0, 0, 0]); // depth 8, RGBA, kompresi/filter/interlace 0
    chunk(&mut png, b"IHDR", &ihdr);
    use std::io::Write;
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = z.write_all(&raw);
    let idat = z.finish().unwrap_or_default();
    chunk(&mut png, b"IDAT", &idat);
    chunk(&mut png, b"IEND", &[]);
    png
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    out.extend(kind);
    out.extend(data);
    let mut cd = Vec::with_capacity(4 + data.len());
    cd.extend(kind);
    cd.extend(data);
    out.extend(crate::vault::crc32(&cd).to_be_bytes());
}

fn lerp_rgb(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// Simpan PNG ke berkas (desktop). Mengembalikan ukuran byte.
pub fn save_png(s: &Scene, path: &std::path::Path) -> Result<i64, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("buat folder gagal: {e}"))?;
    }
    let png = encode_png(s);
    std::fs::write(path, &png).map_err(|e| format!("tulis PNG gagal: {e}"))?;
    Ok(png.len() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_deterministik_dan_beda_prompt() {
        let a = Scene::generate("malam berbintang di pegunungan", "Aria", 480, 320);
        let b = Scene::generate("malam berbintang di pegunungan", "Aria", 480, 320);
        let c = Scene::generate("kota hujan sore", "Aria", 480, 320);
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.landscape, Landscape::Night);
        assert!(!a.stars.is_empty());
        assert_eq!(c.landscape, Landscape::City);
        assert!(!c.rects.is_empty());
    }

    #[test]
    fn lanskap_kata_kunci() {
        assert_eq!(landscape_of("hutan kabut pagi"), Landscape::Forest);
        assert_eq!(landscape_of("kota malam"), Landscape::Night);
        assert_eq!(landscape_of("gedung tinggi"), Landscape::City);
        assert_eq!(landscape_of("ombak laut senja"), Landscape::Sea);
        assert_eq!(landscape_of("gunung berkabut"), Landscape::Mountain);
        assert_eq!(landscape_of("apa aja deh"), Landscape::Plain);
    }

    #[test]
    fn png_valid_dan_ulang() {
        let s = Scene::generate("ombak laut senja", "Kael", 320, 240);
        let png = encode_png(&s);
        assert_eq!(&png[..8], &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
        // IHDR: panjang 13 pada 4 byte pertama setelah signature.
        let ihdr_len = u32::from_be_bytes([png[8], png[9], png[10], png[11]]);
        assert_eq!(ihdr_len, 13);
        assert_eq!(&png[12..16], b"IHDR");
        let w = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
        assert_eq!(w, 320);
        let png2 = encode_png(&s);
        assert_eq!(png, png2);
    }

    #[test]
    fn png_tulis_berkas_untuk_dekoder_eksternal() {
        let s = Scene::generate("malam berbintang di pelabuhan", "Aria", 320, 240);
        let p = std::env::temp_dir().join("mirai-test.png");
        let n = save_png(&s, &p).unwrap();
        assert!(n > 100);
    }

    #[test]
    fn avatar_punya_inisial() {
        let a = Scene::avatar("Aria Pelabuhan", 96);
        assert_eq!(a.initials, "AP");
        assert_eq!(a.w, 96);
        assert_eq!(a.h, 96);
    }
}
