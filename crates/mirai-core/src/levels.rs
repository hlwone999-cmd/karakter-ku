// mirai-core — levels.rs: sistem level (R7).
//
// Poin pengalaman dari aktivitas, level, streak harian, dan daftar
// pembukaan (gaya obrolan, suara, tema). Semua murni aritmetika sehingga
// mudah diuji — PRD: "poin dari pesan terkirim, streak harian, cerita
// selesai, karakter baru".

use crate::model::Progress;

/// Aktivitas yang memberi XP beserta nilainya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    /// Pesan terkirim di mode obrolan.
    MessageSent,
    /// Balasan suara diputar (chat suara, R4).
    VoiceReply,
    /// Satu pilihan cabang cerita diambil (R6).
    StoryChoice,
    /// Cerita selesai sampai simpul akhir.
    StoryCompleted,
    /// Karakter baru disimpan di Studio.
    NewCharacter,
    /// Gambar baru dibuat di galeri (R5).
    ImageGenerated,
    /// Streak harian (diberi maksimum sekali per hari).
    DailyStreak,
}

impl Activity {
    pub fn xp(self) -> i64 {
        match self {
            Activity::MessageSent => 5,
            Activity::VoiceReply => 2,
            Activity::StoryChoice => 8,
            Activity::StoryCompleted => 50,
            Activity::NewCharacter => 30,
            Activity::ImageGenerated => 10,
            Activity::DailyStreak => 10,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Activity::MessageSent => "pesan terkirim",
            Activity::VoiceReply => "balasan suara",
            Activity::StoryChoice => "pilihan cerita",
            Activity::StoryCompleted => "cerita selesai",
            Activity::NewCharacter => "karakter baru",
            Activity::ImageGenerated => "gambar baru",
            Activity::DailyStreak => "streak harian",
        }
    }
}

/// XP yang dibutuhkan untuk naik DARI level `level` ke level berikutnya.
/// L1→2: 100, L2→3: 150, L3→4: 200, ... (kurva lembut, mudah dipahami).
pub fn xp_for_next(level: i64) -> i64 {
    100 + 50 * (level - 1).max(0)
}

/// Hitung (level, xp_dalam_level, xp_butuh) dari total XP.
pub fn level_from_total(total_xp: i64) -> (i64, i64, i64) {
    let mut level = 1i64;
    let mut left = total_xp.max(0);
    loop {
        let need = xp_for_next(level);
        if left < need {
            return (level, left, need);
        }
        left -= need;
        level += 1;
    }
}

/// Daftar fitur yang terbuka di suatu level (PRD R7: gaya obrolan, suara,
/// tema). Dipakai beranda + kartu progres.
pub fn unlocks_for(level: i64) -> Vec<&'static str> {
    let mut v = Vec::new();
    for (lv, item) in [
        (2, "Gaya bicara baru: Bijak"),
        (3, "Nada suara karakter (pitch & kecepatan)"),
        (4, "Tema latar obrolan: Kabut"),
        (5, "Mode Dewasa (perlu konfirmasi usia)"),
        (7, "Gaya bicara: Tsundere Plus"),
        (10, "Tema latar obrolan: Fajar"),
        (13, "Gaya bicara: Narator Epik"),
    ] {
        if level >= lv {
            v.push(item);
        }
    }
    v
}

/// Fitur yang AKAN terbuka di level berikutnya (kartu "progres besok").
pub fn next_unlock(level: i64) -> Option<(i64, &'static str)> {
    [
        (2, "Gaya bicara baru: Bijak"),
        (3, "Nada suara karakter (pitch & kecepatan)"),
        (4, "Tema latar obrolan: Kabut"),
        (5, "Mode Dewasa (perlu konfirmasi usia)"),
        (7, "Gaya bicara: Tsundere Plus"),
        (10, "Tema latar obrolan: Fajar"),
        (13, "Gaya bicara: Narator Epik"),
    ]
    .into_iter()
    .find(|(lv, _)| *lv > level)
}

/// Terapkan satu aktivitas ke baris progres.
///
/// * `today` = tanggal `YYYY-MM-DD` hari ini (UTC).
/// * `streak_bonus_today` = true bila bonus streak harian BELUM diberikan
///   hari ini (pemanggil memutuskan dari `last_active_date`).
/// Mengembalikan (progres_baru, opsi_level_baru bila naik).
pub fn apply_activity(
    p: &Progress,
    activity: Activity,
    today: &str,
    streak_bonus_today: bool,
) -> (Progress, Option<i64>) {
    let mut p = p.clone();
    if activity == Activity::DailyStreak {
        if !streak_bonus_today {
            return (p, None);
        }
        p.streak_days += 1;
    }
    p.xp += activity.xp();
    let (lvl, _, _) = level_from_total(p.xp);
    let rose = lvl > p.level;
    p.level = lvl;
    p.last_active_date = today.to_string();
    (p, rose.then_some(lvl))
}

/// Progres default untuk karakter/global.
pub fn progress_at(character_id: Option<&str>) -> Progress {
    Progress {
        id: format!("prog-{}", character_id.unwrap_or("global")),
        character_id: character_id.map(|s| s.to_string()),
        xp: 0,
        level: 1,
        streak_days: 0,
        last_active_date: String::new(),
    }
}

/// Apakah hari ini layak memberi bonus streak? (tanggal berbeda dari
/// `last_active_date` bila itu hari ini → tidak; kalau kemarin → ya dan
/// streak lanjut; lebih lama → streak mulai 1 lagi).
pub fn today_progress(p: &Progress, today: &str) -> (Progress, bool) {
    let mut p = p.clone();
    let mut eligible = false;
    if p.last_active_date != today {
        eligible = true;
        if let Some(y) = crate::yesterday_utc(today) {
            if p.last_active_date != y {
                p.streak_days = 0; // putus; bonus nanti menaikkan ke 1
            }
        }
    }
    (p, eligible)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kurva_level() {
        assert_eq!(xp_for_next(1), 100);
        assert_eq!(xp_for_next(2), 150);
        assert_eq!(xp_for_next(3), 200);
        // 100 xp → level 2 tepat di ambang.
        let (lvl, dalam, butuh) = level_from_total(100);
        assert_eq!((lvl, dalam, butuh), (2, 0, 150));
        // 250 xp = 100 + 150 → level 3.
        assert_eq!(level_from_total(250).0, 3);
        assert_eq!(level_from_total(0), (1, 0, 100));
        assert_eq!(level_from_total(99), (1, 99, 100));
    }

    #[test]
    fn xp_aktivitas() {
        assert_eq!(Activity::MessageSent.xp(), 5);
        assert_eq!(Activity::StoryCompleted.xp(), 50);
        assert_eq!(Activity::NewCharacter.xp(), 30);
    }

    #[test]
    fn streak_dan_level_up() {
        let today = "2026-12-11";
        let p = progress_at(None);

        // Pesan pertama hari ini → tidak ada bonus streak (belum diminta).
        let (p2, rose) = apply_activity(&p, Activity::MessageSent, today, false);
        assert_eq!(p2.xp, 5);
        assert!(rose.is_none());
        assert_eq!(p2.last_active_date, today);

        // Bonus streak pertama → streak 1, xp 5+10=15.
        let (p3, _rose) = apply_activity(&p2, Activity::DailyStreak, today, true);
        assert_eq!(p3.streak_days, 1);
        assert_eq!(p3.xp, 15);

        // Bonus streak kedua di hari yang sama → ditolak (tidak menambah).
        let (p3b, _) = apply_activity(&p3, Activity::DailyStreak, today, false);
        assert_eq!(p3b.xp, 15);

        // Capai level 2 tepat di 100 xp.
        let mut big = p3b;
        big.xp = 95;
        let (big2, rose) = apply_activity(&big, Activity::StoryChoice, today, false);
        assert!(rose.is_some(), "harus naik level di 100 xp");
        assert_eq!(big2.level, 2);
        assert_eq!(unlocks_for(2).len(), 1);
        assert_eq!(unlocks_for(10).len(), 6);
        assert_eq!(next_unlock(1).unwrap().0, 2);
        assert_eq!(next_unlock(99), None);
    }

    #[test]
    fn eligibilitas_streak() {
        let mut p = progress_at(None);
        p.last_active_date = "2026-12-10".into();
        p.streak_days = 3;
        // Kemarin aktif → hari ini layak, streak lanjut.
        let (p2, ok) = today_progress(&p, "2026-12-11");
        assert!(ok);
        assert_eq!(p2.streak_days, 3);
        // Terputus 2 hari → streak direset sebelum bonus.
        let (p3, ok) = today_progress(&p, "2026-12-13");
        assert!(ok);
        assert_eq!(p3.streak_days, 0);
        // Hari yang sama → tidak layak.
        let (_, ok) = today_progress(&p, "2026-12-10");
        assert!(!ok);
    }
}
