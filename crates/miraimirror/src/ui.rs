// miraimirror — ui.rs: widget bersama (kartu, chip, avatar, CSS art, halaman).
//
// Semua helper mengembalikan Element agar vektor anak di layar seragam
// (aturan framework: satu Vec harus satu tipe; Element ↔ Node memakai
// IntoChildren saat masuk .child/.children).
//
// CSS art: framework menolak data:URL non-raster, jadi adegan dari
// imagegen::Scene dirender sebagai elemen berlapis (gradien + clip-path) —
// komposisi yang sama dengan PNG yang tersimpan di galeri.

use mirai_core::{imagegen::Scene, Character, ImageItem};
use transcendence::prelude::*;

pub fn css_rgb(c: (u8, u8, u8)) -> String {
    format!("rgb({},{},{})", c.0, c.1, c.2)
}

/// Render Scene sebagai CSS art (berlapis div absolut).
pub fn scene_view(s: &Scene, class: &str, caption: bool) -> Element {
    let w = s.w as f64;
    let h = s.h as f64;
    let pct = |v: u32, total: f64| format!("{:.1}%", v as f64 / total * 100.0);
    let mut layers: Vec<Element> = Vec::new();

    // Bola cahaya dekoratif.
    for (x, y, r, a) in &s.orbs {
        let style = format!(
            "left:{};top:{};width:{}%;height:{}%;opacity:{};background:{};filter:blur(6px)",
            pct(x.saturating_sub(*r), w),
            pct(y.saturating_sub(*r), h),
            ((*r as f64 / w * 200.0).max(4.0)),
            ((*r as f64 / h * 200.0).max(4.0)),
            a,
            css_rgb(s.accent),
        );
        layers.push(div().class("art-orb").style(style));
    }
    // Bulan/matahari: pendaran + inti.
    let (sx, sy, sr) = s.sun;
    layers.push(div().class("art-sun").style(format!(
        "left:{};top:{};width:{}%;height:{}%;background:{}",
        pct(sx.saturating_sub(sr * 2), w),
        pct(sy.saturating_sub(sr * 2), h),
        ((sr * 2 * 100 / w as u32).max(6)),
        ((sr * 2 * 100 / h as u32).max(6)),
        css_rgb(s.accent),
    )));
    layers.push(div().class("art-suncore").style(format!(
        "left:{};top:{};width:{}%;height:{}%",
        pct(sx.saturating_sub(sr), w),
        pct(sy.saturating_sub(sr), h),
        ((sr * 100 / w as u32).max(4)),
        ((sr * 100 / h as u32).max(4)),
    )));
    // Bintang.
    for (x, y, r) in &s.stars {
        let rr = (*r).max(1) * 2;
        layers.push(div().class("art-star").style(format!(
            "left:{};top:{};width:{}px;height:{}px",
            pct(*x, w),
            pct(*y, h),
            rr,
            rr,
        )));
    }
    // Poligon siluet (clip-path).
    for (pts, c) in &s.polys {
        let body: Vec<String> = pts
            .iter()
            .map(|(x, y)| {
                format!(
                    "{}% {}%",
                    (*x as f64 / w * 100.0).round(),
                    (*y as f64 / h * 100.0).round()
                )
            })
            .collect();
        layers.push(div().class("art-poly").style(format!(
            "clip-path:polygon({});background:{}",
            body.join(","),
            css_rgb(*c),
        )));
    }
    // Persegi (gedung/jendela/ombak/batang).
    for ((x, y, rw, rh), c) in &s.rects {
        layers.push(div().class("art-rect").style(format!(
            "left:{};top:{};width:{}%;height:{}%;background:{}",
            pct(*x, w),
            pct(*y, h),
            (*rw as f64 / w * 100.0).max(0.3),
            (*rh as f64 / h * 100.0).max(0.3),
            css_rgb(*c),
        )));
    }

    let mut root = div().class(class).child(
        div()
            .class("art-canvas")
            .style(format!(
                "background:linear-gradient(180deg,{} 0%,{} 100%)",
                css_rgb(s.bg_top),
                css_rgb(s.bg_bot),
            ))
            .children(layers),
    );
    if caption && !s.initials.is_empty() {
        root = root.child(div().class("art-initials").child(s.initials.clone()));
    }
    root
}

/// Avatar karakter: CSS art dari prompt tersimpan, atau kartu inisial.
pub fn avatar_view(c: &Character, size: u32) -> Element {
    let class = format!("avatar size-{size}");
    match &c.avatar_path {
        Some(p) if p.starts_with("prompt:") && p.len() > 7 => {
            let prompt = &p[7..];
            let scene = Scene::generate(prompt, &c.name, 96, 96);
            let s = Scene {
                initials: Scene::avatar(&c.name, 96).initials,
                ..scene
            };
            scene_view(&s, &class, true)
        }
        _ => scene_view(&Scene::avatar(&c.name, 96), &class, true),
    }
}

/// Gambar galeri (dari prompt tersimpan).
pub fn gallery_view(item: &ImageItem, char_name: &str) -> Element {
    let scene = Scene::generate(&item.prompt, char_name, 480, 320);
    scene_view(&scene, "thumb", false)
}

// ---------------------------------------------------------------------------
// Kerangka halaman & komponen kecil
// ---------------------------------------------------------------------------

/// Kepala halaman: judul + subjudul + aksi kanan.
pub fn page_head(title: &str, sub: &str, trailing: Option<Element>) -> Element {
    div().class("page-head").children(vec![
        div().class("page-title").child(title.to_string()),
        div().class("page-sub").child(sub.to_string()),
        trailing.unwrap_or_else(|| span().child("")),
    ])
}

/// Kartu berisi anak-anak.
pub fn card(children: Vec<Element>) -> Element {
    div().class("card").children(children)
}

pub fn chip(t: &str) -> Element {
    div().class("chip").child(t.to_string())
}

pub fn chip_color(t: &str, cls: &str) -> Element {
    div().class(format!("chip {cls}")).child(t.to_string())
}

/// Bar progres XP.
pub fn xp_bar(into: i64, need: i64) -> Element {
    let pct = if need > 0 {
        (into as f64 / need as f64 * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    div()
        .class("xp-track")
        .child(div().class("xp-fill").style(format!("width:{pct:.1}%")))
}

/// Tampilan kosong.
pub fn empty(msg: &str, sub: &str) -> Element {
    div().class("empty").children(vec![
        div().class("empty-ico").child("✦"),
        div().class("empty-t").child(msg.to_string()),
        div().class("empty-s").child(sub.to_string()),
    ])
}

/// Tombol (Element — masuk vektor anak bersama div()).
pub fn btn(label: &str, cls: &str, on_click: impl Fn() + 'static) -> Element {
    button()
        .class(format!("btn {cls}"))
        .on_click(on_click)
        .child(label.to_string())
}

/// Baris bidang label + input.
pub fn field(label: &str, value: String, on_input: impl Fn(String) + 'static) -> Element {
    div().class("field").children(vec![
        div().class("label-sm").child(label.to_string()),
        input()
            .attr("type", "text")
            .class("input")
            .attr("value", value)
            .on_input(on_input),
    ])
}

/// Bidang textarea (multi-baris).
pub fn area(label: &str, value: String, rows: u32, on_input: impl Fn(String) + 'static) -> Element {
    div().class("field").children(vec![
        div().class("label-sm").child(label.to_string()),
        textarea()
            .class("input area")
            .attr("rows", rows.to_string())
            .child(value)
            .on_input(on_input),
    ])
}

/// Pilihan gaya bicara/suara.
pub fn select_field(
    label: &str,
    options: &[(&str, &str)],
    current: &str,
    on_change: impl Fn(String) + 'static,
) -> Element {
    let mut sel = select().class("input").on_input(on_change);
    for (id, lbl) in options {
        let o = option()
            .attr("value", *id)
            .child((*lbl).to_string())
            .class_if("picked", *id == current);
        sel = sel.child(o);
    }
    div().class("field").children(vec![
        div().class("label-sm").child(label.to_string()),
        sel,
    ])
}
