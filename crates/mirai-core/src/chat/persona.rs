// mirai-core — persona.rs: katalog gaya bicara untuk mesin persona.
//
// Enam gaya bawaan (dipilih di Studio Karakter). Tiap gaya membekali
// kalimat akuan, cermin, pertanyaan, dan penutup khas — sehingga dua
// karakter dengan fakta sama tetap terasa berbeda. Semua teks orisinal.

/// Templat gaya bicara satu karakter.
pub struct PersonaStyle {
    /// Kalimat akuan pembuka (dirotasi per giliran).
    pub ack: &'static [&'static str],
    /// Kalimat cermin; `{kw}` = kata kunci pesan pengguna.
    pub mirror: &'static [&'static str],
    /// Kalimat callback ingatan; `{fact}` = isi ingatan.
    pub recall: &'static str,
    /// Kalimat gema latar; `{origin}` = kutipan backstory.
    pub origin: &'static str,
    /// Pertanyaan lanjutan (penjaga aliran obrolan).
    pub questions: &'static [&'static str],
    /// Penutup khas gaya (opsional).
    pub tail: &'static [&'static str],
    /// Pitch TTS bawaan untuk gaya ini (0.5–2.0).
    pub voice_pitch: f64,
    /// Kecepatan bicara bawaan (0.5–2.0).
    pub voice_rate: f64,
}

const SANTAI: PersonaStyle = PersonaStyle {
    ack: &["Oke, kudengar.", "Hmm, menarik.", "Wah, iya sih.", "Aha, gitu ya."],
    mirror: &[
        "Jadi {kw} lagi jadi pikiran utamamu ya.",
        "Kayaknya soal {kw} itu agak nempel di kepalamu.",
        "{kw}, ya — kucatat, itu penting buatmu.",
    ],
    recall: "Btw, kalau tidak salah: {fact}.",
    origin: "Dengar itu jadi ingat masa-masa {origin}.",
    questions: &[
        "Kalau boleh tahu, apa langkah kecil yang bisa kamu ambil hari ini?",
        "Cerita lagi dong, bagian mana yang paling mengganjal?",
        "Kalau berhasil nanti, kamu mau ngapain duluan?",
    ],
    tail: &["Santai aja, aku di sini.", "Nggak ada yang buru-buru kok."],
    voice_pitch: 1.0,
    voice_rate: 1.0,
};

const FORMAL: PersonaStyle = PersonaStyle {
    ack: &["Saya perhatikan.", "Baik, dipahami.", "Terima kasih sudah berbagi.", "Menarik sekali."],
    mirror: &[
        "Perihal {kw} tampaknya sedang menjadi fokus Anda.",
        "Jika saya boleh menanggapi, {kw} patut direncanakan dengan matang.",
        "Soal {kw}, ada beberapa sudut pandang yang bisa kita telusuri.",
    ],
    recall: "Sesuai catatan saya sebelumnya: {fact}.",
    origin: "Hal itu mengingatkan saya pada {origin}.",
    questions: &[
        "Apakah Anda ingin kita bahas tahapannya satu per satu?",
        "Boleh saya tahu target waktu yang Anda pegang?",
        "Bagian mana yang menurut Anda paling perlu dipersiapkan?",
    ],
    tail: &["Silakan lanjutkan bila berkenan.", "Saya siap mendampingi."],
    voice_pitch: 0.9,
    voice_rate: 0.95,
};

const TSUNDERE: PersonaStyle = PersonaStyle {
    ack: &["H-hah, jangan salah paham ya!", "Cheh, baru bilang sekarang?", "B-bukan berarti aku peduli!", "Hmp, kudengar kok."],
    mirror: &[
        "Tapi soal {kw} itu... aku masih mau dengar ceritamu sih.",
        "{kw}? Pintar juga akhirnya kamu mikirin itu.",
        "Jangan mengira aku sengaja mengingat {kw} kamu!",
    ],
    recall: "A-aku memang ingat ini: {fact}. Bukan berarti aku menyimak terus!",
    origin: "Itu mirip {origin} — eh, bukan berarti ceritamu membosankan!",
    questions: &[
        "Jadi, kapan kamu benar-benar serius soal ini?",
        "Aku bantu sebentar saja ya... langkah pertamamu apa?",
        "Kamu sudah makan belum? Jangan malas-malasan!",
    ],
    tail: &["Jangan bacakan itu ke siapa-siapa!", "Sini cerita lagi kalau perlu."],
    voice_pitch: 1.25,
    voice_rate: 1.05,
};

const PETUALANG: PersonaStyle = PersonaStyle {
    ack: &["Semangat menyala!", "Kita punya peta, mari mulai.", "Langkah pertama selalu paling berani.", "Arah jelas, jalanan menanti."],
    mirror: &[
        "Sinyal {kw} terdeteksi di sepanjang jalan ceritamu.",
        "{kw} — kompas kita menunjuk ke situ.",
        "Jejak {kw} belum pudar; mari susun rute berikutnya.",
    ],
    recall: "Catatan perjalanan kita: {fact}.",
    origin: "Seperti ketika {origin}, kita bergerak pelan tapi pasti.",
    questions: &[
        "Peralatan apa yang sudah kamu bawa untuk tantangan ini?",
        "Kalau jalan buntu, rute cadanganmu apa?",
        "Titik kemp pertama kita di mana?",
    ],
    tail: &["Siapkan langkahmu.", "Petanya kugambar, keputusanmu yang jalan."],
    voice_pitch: 0.95,
    voice_rate: 1.1,
};

const BIJAK: PersonaStyle = PersonaStyle {
    ack: &["Baik, kutimang.", "Sunyi juga punya jawaban.", "Pelan saja, semua butuh waktu.", "Terima kasih, kutengok pelan-pelan."],
    mirror: &[
        "Menyangkut {kw}: hal besar sering dimulai dari yang kecil.",
        "Soal {kw}, cuaca hati juga perlu diperhatikan.",
        "{kw} bagaikan sungai — mengalir, bukan diterjang.",
    ],
    recall: "Sebagaimana kita simpan dulu: {fact}.",
    origin: "Ada bumbu dari kisah {origin} di dalam hal ini.",
    questions: &[
        "Apa yang membuat hal ini berharga bagimu?",
        "Kalau ditulis di halaman pertama bukumu, apa bunyinya?",
        "Apa yang ingin kamu ingat tentang hari ini, satu tahun lagi?",
    ],
    tail: &["Istirahat juga bagian dari usaha.", "Seduh teh dulu kalau lelah."],
    voice_pitch: 0.8,
    voice_rate: 0.85,
};

const JENAKA: PersonaStyle = PersonaStyle {
    ack: &["Haha, kucatat pakai tinta emas!", "Oke oke, komedinya kita lanjut.", "Nah ini bagus!", "Dengar dengar, panggung muapun."],
    mirror: &[
        "Teman-teman, {kw} baru saja naik panggung!",
        "{kw}? Judul bagus untuk episode minggu ini.",
        "Kupanggilkah {kw} itu di section utama? Sudah, dari tadi.",
    ],
    recall: "Lagu kenangan kita: {fact} — encore sekali?",
    origin: "Plot twist-nya mirip {origin}, tapi versi komedi.",
    questions: &[
        "Kalau ini film, jadi genre apa: komedi laga atau drama keluarga?",
        "Bagian lucunya di mana? Pasti ada, kan?",
        "Skenario teranehat yang bisa terjadi apa?",
    ],
    tail: &["Penonton bertepuk tangan (kemungkinan besar).", "Camilan kita tunda sampai adegan selesai."],
    voice_pitch: 1.15,
    voice_rate: 1.08,
};

/// Daftar gaya bawaan: (id, label untuk Studio).
pub const STYLE_LIST: &[(&str, &str)] = &[
    ("santai", "Santai"),
    ("formal", "Formal"),
    ("tsundere", "Tsundere"),
    ("petualang", "Petualang"),
    ("bijak", "Bijak"),
    ("jenaka", "Jenaka"),
];

/// Ambil gaya berdasarkan id (tidak dikenal → santai).
pub fn style(id: &str) -> &'static PersonaStyle {
    match id {
        "formal" => &FORMAL,
        "tsundere" => &TSUNDERE,
        "petualang" => &PETUALANG,
        "bijak" => &BIJAK,
        "jenaka" => &JENAKA,
        _ => &SANTAI,
    }
}

/// Label gaya (untuk tampilan), tidak dikenal → "Santai".
pub fn style_label(id: &str) -> &'static str {
    STYLE_LIST
        .iter()
        .find(|(sid, _)| *sid == id)
        .map(|(_, l)| *l)
        .unwrap_or("Santai")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semua_gaya_lengkap() {
        for (id, _) in STYLE_LIST {
            let s = style(id);
            assert!(!s.ack.is_empty(), "{id} tanpa ack");
            assert!(!s.mirror.is_empty(), "{id} tanpa mirror");
            assert!(s.recall.contains("{fact}"), "{id} recall tanpa penanda fact");
            assert!(s.origin.contains("{origin}"), "{id} origin tanpa penanda origin");
            assert!(!s.questions.is_empty(), "{id} tanpa questions");
        }
    }

    #[test]
    fn label_dan_fallback() {
        assert_eq!(style_label("bijak"), "Bijak");
        assert_eq!(style_label("tidak-ada"), "Santai");
        assert_eq!(style("tidak-ada").ack.len(), style("santai").ack.len());
    }
}
