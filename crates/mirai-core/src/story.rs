// mirai-core — story.rs: mesin cerita bercabang (R6).
//
// Pohon simpul dibangun prosedural dari templat orisinal: kedalaman 4
// (akar → dua tingkat percabangan → simpul akhir), tiap titik menawarkan
// 2–3 pilihan. Pilihan yang diambil disimpan ke `chosen_index` sehingga
// peta cabang bisa menampilkan jalan yang sudah dilewati.
//
// Semua teks orisinal (bukan aset pihak lain). Deterministik: seed sama →
// pohon sama (bisa diuji).

use crate::model::{StoryChoice, StoryNode};

/// Templat cerita bawaan.
pub struct StoryTemplate {
    pub id: &'static str,
    pub title: &'static str,
    pub premise: &'static str,
}

pub const TEMPLATES: &[StoryTemplate] = &[
    StoryTemplate {
        id: "menara-sunyi",
        title: "Menara Sunyi",
        premise:
            "Sebuah menara tua mendadak kehilangan semua suara. Kamu dan {name} adalah orang pertama yang berani masuk.",
    },
    StoryTemplate {
        id: "kota-kabut",
        title: "Kota Kabut",
        premise:
            "Kabut tebal menutup kota selama tiga hari. Di tengah kabut itu, {name} menemukan pintu yang tidak ada di peta.",
    },
    StoryTemplate {
        id: "kapal-kertas",
        title: "Kapal Kertas",
        premise:
            "Layangan kertas {name} tersangkut di dahan pohon tertinggi di kota. Dari atas sana, dunia terlihat berbeda.",
    },
];

/// Penggeser acak deterministik (LCG) agar pohon bisa direproduksi.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 16
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[(self.next() % v.len() as u64) as usize]
    }
}

/// Bangun seluruh pohon cerita.
///
/// * `seed` — seed deterministik (mis. hash id sesi).
/// * `now`  — timestamp untuk kolom created_at.
pub fn build_tree(
    conversation_id: &str,
    template_id: &str,
    char_name: &str,
    seed: u64,
    _now: i64,
) -> Vec<StoryNode> {
    let tpl = TEMPLATES
        .iter()
        .find(|t| t.id == template_id)
        .unwrap_or(&TEMPLATES[0]);
    let mut rng = Lcg(seed ^ 0x9E37_79B9_7F4A_7C15);

    // Fragmen adegan per kedalaman; akar memakai premis.
    let scenes: &[&[&str]] = match tpl.id {
        "kota-kabut" => &[
            &[
                "Kabut menyelinap masuk lewat celah jendela, menebalkan tiap detik.",
                "Lampu jalan menyala pucat, memotong kabut jadi lorong-lorong kecil.",
            ],
            &[
                "Suara langkah kaki kalian berkali ganda, seolah ada orang lain ikut melangkah.",
                "Papan nama toko berkedip tanpa listrik, huruf-hurufnya berubah pelan.",
            ],
            &[
                "Di ujung jalan, pintu kayu berdiri sendiri tanpa bangunan di sekelilingnya.",
                "Sebuah telepon umum berdering — hanya kalian yang mendengarnya.",
            ],
        ],
        "kapal-kertas" => &[
            &[
                "Angin sore menggoyang dahan; layanganmu tersangkut tepat di lekukan yang tak terjangkau.",
                "Dari bawah, dahan itu terlihat rapat. Dari atasnya kelak, kota akan terlihat seperti mainan.",
            ],
            &[
                "Tangga darurat berkarat menunggu di sisi gedung, anak tanganya berdetak pelan seolah menghitung nyali.",
                "Seutas tali jemuran membentang dari balkon ke pohon — satu-satunya jembatan yang mungkin.",
            ],
            &[
                "Puncak dahan bergetar; dari sana terlihat atap-atap, sungai, dan jalan pulang yang jauh lebih kecil.",
                "Sarang burung tua bertengger di dekat layangan, isinya bukan telur, melainkan potongan surat lama.",
            ],
        ],
        _ => &[
            &[
                "Pintu menara terbuka tanpa bunyi. Di dalam, hening begitu tebal sampai terasa menempel di kulit.",
                "Tangga pertama menelan langkah kalian tanpa gema, seolah menara menahan napas.",
            ],
            &[
                "Di lantai dua, perpustakaan kosong berjejer rapat; buku-bukunya terbuka, seolah baru saja dibaca seseorang.",
                "Sebuah lonceng kecil menggantung di tengah ruang. Menyentuhnya akan berbunyi — tapi menara ini tak boleh berbunyi.",
            ],
            &[
                "Pada puncaknya, satu kursi menghadap jendela. Dudukan itu hangat, seperti baru ditinggalkan.",
                "Dinding terakhir bertulis: 'suara bukan hilang, ia disimpan'. Di belakang tulisan itu, ada paku yang longgar.",
            ],
        ],
    };

    // Label pilihan per kedalaman (0 = akar, 1, 2; kedalaman 3 = akhir).
    let (c0, c1, c2): (&[&str], &[&str], &[&str]) = match tpl.id {
        "kota-kabut" => (
            &["Ikuti cahaya pucat ke timur", "Masuk gang gelap di sebelah barat"],
            &["Periksa papan nama yang berkedip", "Kejar langkah kaki ganda itu", "Tunggu sebentar di bawah lampu"],
            &["Buka pintu kayu tua", "Jawab telepon yang berdering"],
        ),
        "kapal-kertas" => (
            &["Naik lewat tangga darurat", "Coba jembatan tali jemuran"],
            &["Duduk dulu, hitam napas dan hitung anak tangga", "Paksa langkah walau tangan gemetar", "Turun dan cari tali yang lebih panjang"],
            &["Ajak burung tua berunding", "Ambil layangan dan potongan surat itu"],
        ),
        _ => (
            &["Naiki tangga yang menelan bunyi", "Periksa ruang jaga di dekat pintu"],
            &["Ambil satu buku yang terbuka", "Dekati lonceng kecil di tengah ruang", "Periksa jejak debu di lantai"],
            &["Duduk di kursi yang hangat", "Longgarkan paku di dinding terakhir"],
        ),
    };

    let mut nodes: Vec<StoryNode> = Vec::new();
    let mut seq = 0usize;
    let new_node = |parent: Option<String>,
                        body: String,
                        choices: Vec<StoryChoice>,
                        seq: &mut usize| {
        let s = *seq;
        *seq += 1;
        StoryNode {
            id: format!("st-{conversation_id}-n{s:02}"),
            conversation_id: conversation_id.to_string(),
            parent_id: parent,
            body,
            choices,
            chosen_index: None,
        }
    };

    let fill = |s: &str| s.replace("{name}", char_name);

    // Kedalaman 0 — akar.
    let root_body = format!(
        "{}\n\n{}",
        fill(tpl.premise),
        fill(rng.pick(scenes[0]))
    );
    let root_id = {
        let n = new_node(
            None,
            root_body,
            c0.iter()
                .map(|l| StoryChoice { label: fill(l), ending: false })
                .collect(),
            &mut seq,
        );
        let id = n.id.clone();
        nodes.push(n);
        id
    };

    // Kedalaman 1 — anak per label pilihan akar (2).
    let mut d1_parents: Vec<String> = Vec::new();
    for _ in c0.iter() {
        let body = format!("{}\n\n{}", fill(rng.pick(scenes[1])), fill(tpl.premise));
        let n = new_node(
            Some(root_id.clone()),
            body,
            c1.iter()
                .map(|l| StoryChoice { label: fill(l), ending: false })
                .collect(),
            &mut seq,
        );
        d1_parents.push(n.id.clone());
        nodes.push(n);
    }

    // Kedalaman 2 — anak per pilihan tingkat 1 (2×3 = 6), pilihannya
    // menuju akhir (ending = true).
    let mut d2_parents: Vec<String> = Vec::new();
    for parent in &d1_parents {
        for _ in c1.iter() {
            let body = fill(rng.pick(scenes[2]));
            let n = new_node(
                Some(parent.clone()),
                body,
                c2.iter()
                    .map(|l| StoryChoice { label: fill(l), ending: true })
                    .collect(),
                &mut seq,
            );
            d2_parents.push(n.id.clone());
            nodes.push(n);
        }
    }

    // Kedalaman 3 — simpul akhir tanpa pilihan + epilog (2×6 = 12).
    let epilogs: &[&str] = match tpl.id {
        "kota-kabut" => &[
            "Kabut akhirnya kabur pelan. Yang kalian lihat setelahnya tidak akan pernah persis seperti peta lama — dan itu tidak apa-apa.",
            "Pintu itu tertutup sendiri. Di saku {name}, tersisa kunci kecil yang tidak pernah kalian temui asalnya.",
        ],
        "kapal-kertas" => &[
            "Layangan itu kembali ke tangan; tapi kalian berdua pulang membawa cara pandang yang lebih tinggi dari dahan itu sendiri.",
            "Surat-surat lama itu kalian baca bergantian. Layangan menunggu pelan, seolah tahu cerita ini belum selesai.",
        ],
        _ => &[
            "Ketika pintu menara ditutup, bunyi pertama hari itu terdengar: tawa {name}. Menara menyimpan suara kalian sekarang — aman.",
            "Di bawah langit yang kembali berbunyi, kalian berjanji menjaga rahasia menara: beberapa suara memang lahir dari diam.",
        ],
    };
    let mut end_i = 0usize;
    for parent in &d2_parents {
        for _ in c2.iter() {
            let e = epilogs[end_i % epilogs.len()];
            end_i += 1;
            let body = format!("{}\n\n{}", fill(rng.pick(scenes[2])), fill(e));
            let n = new_node(Some(parent.clone()), body, Vec::new(), &mut seq);
            nodes.push(n);
        }
    }

    nodes
}

/// Anak ke-`idx` dari `node` (urut sesuai pembangunan; id berakhiran nomor).
pub fn child_of<'a>(nodes: &'a [StoryNode], node: &StoryNode, idx: i64) -> Option<&'a StoryNode> {
    if idx < 0 {
        return None;
    }
    let mut kids: Vec<&StoryNode> = nodes
        .iter()
        .filter(|n| n.parent_id.as_deref() == Some(&node.id))
        .collect();
    kids.sort_by(|a, b| a.id.cmp(&b.id));
    kids.get(idx as usize).copied()
}

/// Peta cabang: baris per kedalaman; tiap simpul ditandai apakah berada di
/// jalur pilihan pengguna (berjalan dari akar mengikuti `chosen_index`).
pub fn story_map(nodes: &[StoryNode]) -> Vec<Vec<(StoryNode, bool)>> {
    let mut by_depth: Vec<Vec<(StoryNode, bool)>> = Vec::new();

    let root = nodes.iter().find(|n| n.parent_id.is_none());
    let Some(root) = root else { return by_depth };

    // Tandai jalur: dari akar turun mengikuti pilihan yang diambil.
    let mut on_path: std::collections::HashSet<String> = std::collections::HashSet::new();
    on_path.insert(root.id.clone());
    let mut cur = Some(root);
    while let Some(n) = cur {
        if let Some(idx) = n.chosen_index {
            if let Some(child) = child_of(nodes, n, idx) {
                on_path.insert(child.id.clone());
                cur = Some(child);
            } else {
                break;
            }
        } else {
            break;
        }
    }

    let depth_of = |id: &str| -> usize {
        let mut d = 0usize;
        let mut cur: Option<String> = Some(id.to_string());
        while let Some(cid) = cur {
            let n = nodes.iter().find(|n| n.id == cid);
            match n.and_then(|n| n.parent_id.clone()) {
                Some(pid) => {
                    d += 1;
                    cur = Some(pid);
                }
                None => break,
            }
        }
        d
    };

    for n in nodes {
        let d = depth_of(&n.id);
        if by_depth.len() <= d {
            by_depth.resize_with(d + 1, Vec::new);
        }
        by_depth[d].push((n.clone(), on_path.contains(&n.id)));
    }
    // Urutkan tiap baris sesuai id (urutan pembangunan) agar stabil.
    for row in &mut by_depth {
        row.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    }
    by_depth
}

/// Simpul akhir tercapai? (untuk XP "cerita selesai")
pub fn reached_end(node: &StoryNode) -> bool {
    node.choices.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Vec<StoryNode> {
        build_tree("conv-1", "menara-sunyi", "Aria", 42, 1000)
    }

    #[test]
    fn pohon_lengkap_deterministik() {
        let a = tree();
        let b = build_tree("conv-1", "menara-sunyi", "Aria", 42, 1000);
        assert_eq!(a, b, "seed sama → pohon identik");
        // 1 akar + 2 + 6 + 12 akhir = 21
        assert_eq!(a.len(), 21);
        assert_eq!(a.iter().filter(|n| n.parent_id.is_none()).count(), 1);
        // Akar punya 2 pilihan non-ending.
        let root = a.iter().find(|n| n.parent_id.is_none()).unwrap();
        assert_eq!(root.choices.len(), 2);
        assert!(!root.choices[0].ending);
        // Simpul akhir tanpa pilihan.
        let ends = a.iter().filter(|n| n.choices.is_empty()).count();
        assert_eq!(ends, 12);
        assert!(a.iter().all(|n| !n.body.contains("{name}")));
        assert!(a.iter().any(|n| n.body.contains("Aria")));
    }

    #[test]
    fn peta_jalan_mengikuti_pilihan() {
        let mut nodes = tree();
        let root = nodes.iter().find(|n| n.parent_id.is_none()).unwrap().clone();
        // Pilih cabang pertama.
        nodes.iter_mut().for_each(|n| if n.id == root.id { n.chosen_index = Some(0); });
        let map = story_map(&nodes);
        assert_eq!(map.len(), 4);
        assert_eq!(map[0].len(), 1);
        assert!(map[0][0].1, "akar selalu di jalur");
        let kids0 = &map[1];
        assert_eq!(kids0.len(), 2);
        assert!(kids0[0].1, "anak ke-0 ikut jalur");
        assert!(!kids0[1].1, "anak ke-1 bukan jalur");
    }

    #[test]
    fn child_of_menunjuk_anak_benar() {
        let nodes = tree();
        let root = nodes.iter().find(|n| n.parent_id.is_none()).unwrap();
        let k0 = child_of(&nodes, root, 0).unwrap();
        let k1 = child_of(&nodes, root, 1).unwrap();
        assert_ne!(k0.id, k1.id);
        assert_eq!(k0.parent_id.as_deref(), Some(root.id.as_str()));
        assert!(child_of(&nodes, root, 5).is_none());
    }

    #[test]
    fn semua_templat_bangun_pohon() {
        for t in TEMPLATES {
            let nodes = build_tree("c", t.id, "Nao", 7, 0);
            assert_eq!(nodes.len(), 21, "{}", t.id);
            assert!(nodes.iter().all(|n| n.conversation_id == "c"));
        }
    }
}
