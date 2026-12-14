use super::*;

fn id(w: &str) -> String {
    PronDict::builtin().text(w, Lang::Indonesian)
}

fn jv(w: &str) -> String {
    PronDict::builtin().text(w, Lang::Javanese)
}

fn id_codes(w: &str) -> String {
    codes(&PronDict::builtin().phones(w, Lang::Indonesian))
}

fn jv_codes(w: &str) -> String {
    codes(&PronDict::builtin().phones(w, Lang::Javanese))
}

#[test]
fn builtin_data_parses() {
    let d = PronDict::builtin();
    assert!(d.id.len() > 10_000, "lexicon has {} words", d.id.len());
}

#[test]
fn rules_cover_regular_spelling() {
    assert_eq!(codes(&rule_phones("nyanyi", Lang::Indonesian)), "ɲaɲi");
    assert_eq!(codes(&rule_phones("tanggal", Lang::Indonesian)), "taŋgal");
    assert_eq!(codes(&rule_phones("syukur", Lang::Indonesian)), "ʃukur");
    assert_eq!(codes(&rule_phones("tidak", Lang::Indonesian)), "tidaʔ");
    assert_eq!(codes(&rule_phones("rakyat", Lang::Indonesian)), "raʔyat");
    assert_eq!(codes(&rule_phones("taksi", Lang::Indonesian)), "taksi");
    assert_eq!(codes(&rule_phones("maaf", Lang::Indonesian)), "maʔaf");
    assert_eq!(codes(&rule_phones("sore", Lang::Indonesian)), "sore");
    assert_eq!(codes(&rule_phones("besar", Lang::Indonesian)), "bəsar");
}

#[test]
fn lexicon_settles_e() {
    assert_eq!(id_codes("enak"), "enaʔ");
    assert_eq!(id_codes("enam"), "ənam");
    assert_eq!(id_codes("meja"), "meja");
    assert_eq!(id_codes("kereta"), "kəreta");
}

#[test]
fn affixed_forms_borrow_the_root_e() {
    // Not in the lexicon as such: the e of "enak" stays open.
    let w = "keenakannya";
    assert!(!PronDict::builtin().id.contains_key(w));
    assert_eq!(id_codes(w), "kəenakanɲa");
}

#[test]
fn spec_morphology_sentences() {
    assert_eq!(id("Apa kabar?"), "آپَا كَابَارْ؟");
    assert_eq!(id("Saya sedang membaca buku."), "سَايَا سِدَانْغْ مِمْبَاتْشَا بُوكُو.");
    assert_eq!(id("Anak-anak bermain di taman."), "آنَاءْ-آنَاءْ بِرْمَائِينْ دِي تَامَانْ.");
    assert_eq!(id("Kesehatan itu penting."), "كِسَيْهَاتَانْ إِيتُو پِنْتِينْغْ.");
}

#[test]
fn letters_arabic_lacks() {
    assert_eq!(id("pagi"), "پَاجِي");
    assert_eq!(id("bagi"), "بَاجِي");
    assert_eq!(id("cari"), "تْشَارِي");
    assert_eq!(id("jalan"), "دْجَالَانْ");
    assert_eq!(id("sore"), "سَوْرَيْ");
    assert_eq!(id("orang"), "أَوْرَانْغْ");
    assert_eq!(id("tanggal"), "تَانْجَالْ");
    assert_eq!(id("toko"), "تَوْكَوْ");
    assert_eq!(id("ekor"), "أَيْكَوْرْ");
}

#[test]
fn glides_and_diphthongs() {
    assert_eq!(id("dia"), "دِيَا");
    assert_eq!(id("buah"), "بُوَاهْ");
    assert_eq!(id("pantai"), "پَانْتَايْ");
    assert_eq!(id("kalau"), "كَالَاوْ");
    assert_eq!(id("survei"), "سُورْفَيْ");
    assert_eq!(jv("piye"), "پِيَيْ");
}

#[test]
fn bridge_words() {
    assert_eq!(id("selamat"), "سِلَامَاتْ");
    assert_eq!(id("pikir"), "پِيكِيرْ");
    assert_eq!(id("kursi"), "كُورْسِي");
}

#[test]
fn javanese_open_o_and_heavy_consonants() {
    assert_eq!(jv_codes("apa"), "ɔpɔ");
    assert_eq!(jv_codes("lunga"), "luŋɔ");
    assert_eq!(jv_codes("kanca"), "kɔncɔ");
    assert_eq!(jv_codes("rasane"), "rasane");
    assert_eq!(jv("dhahar"), "ضَاهَارْ");
    assert_eq!(jv_codes("kowe"), "kowe");
    assert_eq!(jv_codes("kabeh"), "kabeh");
    assert_eq!(jv_codes("dereng"), "dereŋ");
    assert_eq!(jv_codes("mbak"), "mbaʔ");
}

#[test]
fn spec_javanese_speech_levels() {
    assert_eq!(jv("Kowe wis mangan?"), "كَوْوَيْ وِيسْ مَانْغَانْ؟");
    assert_eq!(jv("Sampeyan sampun nedha?"), "سَامْپَيْيَانْ سَامْپُونْ نِضَوٰ؟");
    assert_eq!(jv("Panjenengan sampun dhahar?"), "پَانْدْجِنِنْغَانْ سَامْپُونْ ضَاهَارْ؟");
}

#[test]
fn overrides_must_match_their_word() {
    assert!(PronDict::parse("", "", "jv\tkabeh\tkabèh\n").is_ok());
    assert!(PronDict::parse("", "", "jv\tkabeh\tkebèh\n").is_err());
    assert!(PronDict::parse("", "", "xx\tkabeh\tkabèh\n").is_err());
    assert!(PronDict::parse("besar\tbəsar\nbesar\tbesar\n", "", "").is_err());
}

/// Only the original Arabic letters (hamza to ya), the vowel marks, the
/// small alif of Javanese ɔ and پ for p: no other Persian or Kurdish extras
/// such as چ ڠ ێ ۆ.
fn pure_arabic(c: char) -> bool {
    ('\u{0621}'..='\u{064A}').contains(&c)
        || ('\u{064E}'..='\u{0652}').contains(&c)
        || matches!(c, '-' | 'پ' | '\u{0670}')
}

#[test]
fn every_lexicon_word_renders_in_arabic_letters() {
    let d = PronDict::builtin();
    for (word, phones) in d.id.iter().chain(&d.jv) {
        let a = arabic(phones);
        assert!(!a.is_empty(), "{word}");
        assert!(a.chars().all(pure_arabic), "{word} → {a}");
    }
}

#[test]
fn every_phone_renders_in_arabic_letters() {
    for (p, _) in CODES {
        for seg in [vec![*p], vec![*p, Ph::A], vec![Ph::B, *p], vec![Ph::B, *p, Ph::A, Ph::I]] {
            let a = arabic(&seg);
            assert!(a.chars().all(pure_arabic), "{seg:?} → {a}");
        }
    }
}

/// ŋ is نْغ and ŋg is نْج, so dengan and tanggal no longer share a pattern
/// (critique 2026-12-01: an Egyptian reads ج as g, so «نْج» for ŋ taught *denggan*).
#[test]
fn ng_and_ngg_stay_apart() {
    assert_eq!(id("dengan"), "دِنْغَانْ");
    assert_eq!(id("tanggal"), "تَانْجَالْ");
    assert_eq!(id("yang"), "يَانْغْ");
    assert_eq!(id("minggu"), "مِينْجُو");
    assert_eq!(id("mengerti"), "مِنْغِرْتِي");
    assert_eq!(id("angkringan"), "آنْكْرِينْغَانْ");
    assert_eq!(jv("ngombe"), "نْغَوٰمْبَيْ");
}

/// p is پ, b stays ب: pagi/bagi, parang/barang, paku/baku differ on the page.
#[test]
fn p_and_b_stay_apart() {
    for (p, b) in [("pagi", "bagi"), ("parang", "barang"), ("paku", "baku")] {
        let (p, b) = (id(p), id(b));
        assert_ne!(p, b);
        assert!(p.starts_with('پ') && b.starts_with('ب'), "{p} {b}");
    }
}

/// The weak e is its own run, so the app can fade it; the rest is plain.
#[test]
fn the_weak_e_is_a_run_of_its_own() {
    let d = PronDict::builtin();
    let runs = d.text_runs("besar", Lang::Indonesian);
    assert_eq!(
        runs,
        vec![PronRun { text: "بِ".into(), weak: true }, PronRun { text: "سَارْ".into(), weak: false },]
    );
    assert!(d.text_runs("bisa", Lang::Indonesian).iter().all(|r| !r.weak));
    // A sentence keeps its spaces and punctuation, and text() is the runs joined.
    let s = "Saya sedang membaca buku.";
    let runs = d.text_runs(s, Lang::Indonesian);
    assert_eq!(runs.iter().filter(|r| r.weak).count(), 2);
    assert_eq!(runs.iter().map(|r| r.text.as_str()).collect::<String>(), d.text(s, Lang::Indonesian));
    // A word-initial weak e takes its carrier with it (enam).
    assert_eq!(d.text_runs("enam", Lang::Indonesian)[0], PronRun { text: "إِ".into(), weak: true });
}

#[test]
fn joined_runs_carry_a_zwj_only_where_letters_join() {
    let d = PronDict::builtin();
    // بِ joins the س after it.
    let runs = join_runs(d.text_runs("besar", Lang::Indonesian));
    assert!(runs[0].text.ends_with(ZWJ) && runs[1].text.starts_with(ZWJ), "{runs:?}");
    // دِ never joins the next letter, so nothing is added (dengan).
    let runs = join_runs(d.text_runs("dengan", Lang::Indonesian));
    assert!(runs.iter().all(|r| !r.text.contains(ZWJ)), "{runs:?}");
    // The space between words is never joined across.
    let runs = join_runs(d.text_runs("apa besar", Lang::Indonesian));
    assert!(!runs[0].text.contains(ZWJ), "{runs:?}");
}

/// Words the learner meets every day that must have an open e (é/è), not the
/// weak one: names, months, countries, loanwords (critique 2026-12-01 #2).
#[test]
fn must_be_open_e_indonesian() {
    let words = [
        ("Indonesia", "indonesia"),
        ("Mesir", "mesir"),
        ("Eropa", "eropa"),
        ("Amerika", "amerika"),
        ("Korea", "korea"),
        ("Aceh", "aceh"),
        ("Sulawesi", "sulawesi"),
        ("Palembang", "palembaŋ"),
        ("Bengkulu", "beŋkulu"),
        ("Denpasar", "denpasar"),
        ("Merauke", "merauke"),
        ("Mohamed", "mohamed"),
        ("Februari", "februari"),
        ("Maret", "maret"),
        ("Mei", "mei"),
        ("September", "septembər"),
        ("Oktober", "oʔtobər"),
        ("November", "novembər"),
        ("Desember", "desembər"),
        ("internet", "internet"),
        ("email", "email"),
        ("hotel", "hotel"),
        ("ojek", "ojeʔ"),
        ("belok", "beloʔ"),
        ("presentasi", "presentasi"),
        ("toilet", "toilet"),
        ("ponsel", "ponsel"),
        ("kabel", "kabel"),
        ("lemon", "lemon"),
        ("teras", "teras"),
        ("terapi", "terapi"),
        ("semen", "səmen"),
        ("imlek", "imleʔ"),
        ("karkadeh", "karkadeh"),
        ("eksklusif", "eksklusif"),
        ("fenomena", "fenomena"),
        ("kode", "kode"),
        ("tempe", "tempe"),
        ("enak", "enaʔ"),
        ("sore", "sore"),
        ("meja", "meja"),
        ("desa", "desa"),
        ("becak", "becaʔ"),
        ("sehat", "sehat"),
        ("lele", "lele"),
        ("kecap", "kecap"),
        ("mending", "mendiŋ"),
        ("kepo", "kepo"),
        ("ekor", "ekor"),
        ("goreng", "goreŋ"),
    ];
    let wrong: Vec<String> = words
        .iter()
        .filter(|(w, want)| id_codes(w) != *want)
        .map(|(w, want)| format!("{w}: {} (want {want})", id_codes(w)))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    // g2p_id slips fixed by hand (critique #8), and pelan, which borrowed pél.
    assert_eq!(id_codes("serangan"), "səraŋan");
    assert_eq!(id_codes("tempel"), "tempəl");
    assert_eq!(id_codes("pelan"), "pəlan");
}

/// Javanese (Yogyakarta, unverified): e taling where the rules said pepet,
/// and the closed-final default with its pepet exceptions (critique #3, #4).
#[test]
fn javanese_open_and_weak_e() {
    let words = [
        ("ewu", "ewu"),
        ("esuk", "esuʔ"),
        ("enjing", "enjiŋ"),
        ("yen", "yen"),
        ("enak", "enaʔ"),
        ("seket", "seket"),
        ("dheweke", "ɖeweke"),
        ("melu", "melu"),
        ("tempe", "tempe"),
        ("meja", "mejɔ"),
        ("beda", "bedɔ"),
        ("desa", "desɔ"),
        ("Rebo", "rebo"),
        ("sedhela", "səɖelɔ"),
        ("Indonesia", "indonesia"),
        ("benteng", "benteŋ"),
        ("biyen", "biyen"),
        ("goreng", "gɔreŋ"),
        ("kabeh", "kabeh"),
        // Closed final syllable: open by default …
        ("senen", "sənen"),
        ("gladhen", "glaɖen"),
        // … weak in the listed words and in krama -aken.
        ("wonten", "wɔntən"),
        ("mboten", "mbɔtən"),
        ("seneng", "sənəŋ"),
        ("sanget", "saŋət"),
        ("saged", "sagəd"),
        ("ireng", "irəŋ"),
        ("ngaturaken", "ŋaturakən"),
        // Affixed forms borrow the root's e.
        ("jenengku", "jənəŋku"),
        ("dipundamel", "dipundaməl"),
        ("duweke", "duweke"),
        ("nelpon", "nelpɔn"),
    ];
    let wrong: Vec<String> = words
        .iter()
        .filter(|(w, want)| jv_codes(w) != *want)
        .map(|(w, want)| format!("{w}: {} (want {want})", jv_codes(w)))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Javanese ɔ against o (critique 2026-12-01 #7, unverified): ɔ carries a
/// small alif on its و, o keeps the sukun, so lara (sick) and loro (two) differ.
#[test]
fn javanese_open_o() {
    let words = [
        // a in a final open syllable, and the a before it.
        ("lara", "lɔrɔ"),
        ("sega", "səgɔ"),
        ("omah", "omah"),
        // o: open syllables keep o …
        ("loro", "loro"),
        ("bojo", "bojo"),
        ("kowe", "kowe"),
        ("bocah", "bocah"),
        // … closed ones are ɔ …
        ("wong", "wɔŋ"),
        ("isoh", "isɔh"),
        ("kok", "kɔʔ"),
        ("pondhok", "pɔnɖɔʔ"),
        ("ngombe", "ŋɔmbe"),
        // … and so is an open o before i or u, a final ɔ or a closed final è.
        ("kopi", "kɔpi"),
        ("ngomong", "ŋɔmɔŋ"),
        ("rokok", "rɔkɔʔ"),
        ("golek", "gɔleʔ"),
        ("ora", "ɔrɔ"),
        ("donya", "dɔɲɔ"),
        // A consonant plus r, l, y or w opens the next syllable: o stays.
        ("kopyah", "kopyah"),
    ];
    let wrong: Vec<String> = words
        .iter()
        .filter(|(w, want)| jv_codes(w) != *want)
        .map(|(w, want)| format!("{w}: {} (want {want})", jv_codes(w)))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(jv("lara"), "لَوٰرَوٰ");
    assert_eq!(jv("loro"), "لَوْرَوْ");
    assert_eq!(jv("wong"), "وَوٰنْغْ");
    // Indonesian o is untouched.
    assert_eq!(id_codes("kopi"), "kopi");
    assert_eq!(id_codes("orang"), "oraŋ");
}

/// The Javanese list: parsed, looked up before the rules, and lent to
/// affixed forms like the Indonesian lexicon.
#[test]
fn javanese_list_comes_before_the_rules() {
    let d = PronDict::parse("", "# comment\nsega\tsəgɔ\trules\nzeleb\tzeleb\tjvwiki\n", "jv\tkabeh\tkabèh\n")
        .unwrap();
    assert_eq!(codes(&d.phones("zeleb", Lang::Javanese)), "zeleb", "the list beats the rules (zəleb)");
    assert_eq!(codes(&d.phones("zelebe", Lang::Javanese)), "zelebe", "an affixed form borrows the listed e");
    assert_eq!(codes(&d.phones("zeleb", Lang::Indonesian)), "zələb", "the Javanese list is Javanese only");
    assert_eq!(codes(&d.phones("kabeh", Lang::Javanese)), "kabeh", "overrides still win");
    assert!(PronDict::parse("", "sega\n", "").is_err(), "a row needs codes");
    assert!(PronDict::parse("", "sega\tsəg!\n", "").is_err(), "unknown phone code");
    assert!(PronDict::parse("", "sega\tsəgɔ\nsega\tsegɔ\n", "").is_err(), "duplicate");
    let builtin = PronDict::builtin();
    let n = builtin.javanese_words().count();
    assert!((900..=1_200).contains(&n), "the built-in list has {n} words");
}
