use kabar_protocol::lesson::{ExerciseKind, LessonStep, Outcome, Souvenir};

use super::*;

const L01: &str = include_str!("../../../../fixtures/lessons/bipa1.u01.l01.yaml");
const L02: &str = include_str!("../../../../fixtures/lessons/bipa1.u01.l02.yaml");
const LONG: &str = include_str!("../../../../fixtures/lessons/bipa5.long.yaml");

fn l01() -> LessonContent {
    parse_lesson(L01).unwrap()
}

fn l02() -> LessonContent {
    parse_lesson(L02).unwrap()
}

/// The upper-level kinds: reading, writing, speaking prompt.
fn long() -> LessonContent {
    parse_lesson(LONG).unwrap()
}

fn ex<'a>(l: &'a LessonContent, id: &str) -> &'a Exercise {
    l.exercises.iter().find(|e| e.id == id).unwrap()
}

const EG: UiLanguage = UiLanguage::ArEg;

fn text(s: &str) -> Answer {
    Answer::Text(s.into())
}

/// Most fixtures are Indonesian lessons.
fn grade(ex: &Exercise, answer: &Answer, lang: UiLanguage) -> Grade {
    super::grade(ex, answer, lang, "id")
}

#[test]
fn fixtures_parse_and_validate() {
    for (yaml, id) in [(L01, "bipa1.u01.l01"), (L02, "bipa1.u01.l02")] {
        let l = parse_lesson(yaml).unwrap();
        assert_eq!(l.id, id);
        let issues = validate(&l);
        assert!(issues.is_empty(), "{id}: {issues:#?}");
        assert!((3..=6).contains(&l.slides.len()));
        assert!(!l.review.verified, "fixtures stay unverified until the learner approves them");
    }
    let issues = validate(&long());
    assert!(issues.is_empty(), "long: {issues:#?}");
}

#[test]
fn fixtures_cover_every_exercise_kind() {
    let mut seen = HashSet::new();
    for l in [l01(), l02(), long()] {
        for e in &l.exercises {
            let tag = match &e.kind {
                ExerciseKind::MultipleChoice { .. } => "multiple_choice",
                ExerciseKind::MatchPairs { .. } => "match_pairs",
                ExerciseKind::Translate { direction: Direction::ToTarget, .. } => "translate_to",
                ExerciseKind::Translate { direction: Direction::FromTarget, .. } => "translate_from",
                ExerciseKind::BuildSentence { .. } => "build_sentence",
                ExerciseKind::Listen { options, .. } if options.is_empty() => "listen_typed",
                ExerciseKind::Listen { .. } => "listen_pick",
                ExerciseKind::FillBlank { options, .. } if options.is_empty() => "fill_typed",
                ExerciseKind::FillBlank { .. } => "fill_pick",
                ExerciseKind::Dictation { .. } => "dictation",
                ExerciseKind::Speaking { .. } => "speaking",
                ExerciseKind::Reading { .. } => "reading",
                ExerciseKind::Writing { .. } => "writing",
                ExerciseKind::SpeakingPrompt { .. } => "speaking_prompt",
            };
            seen.insert(tag);
        }
    }
    assert_eq!(seen.len(), 14, "{seen:?}");
}

#[test]
fn arabic_loans_are_marked() {
    let words: Vec<_> = [l01(), l02()].into_iter().flat_map(|l| l.new_words).collect();
    for (w, ar) in [("kabar", "خبر"), ("selamat", "سلامة"), ("salam", "سلام"), ("maaf", "معاف")]
    {
        let nw = words.iter().find(|n| n.word == w).unwrap_or_else(|| panic!("{w} missing"));
        assert_eq!(nw.arabic.as_deref(), Some(ar));
    }
}

#[test]
fn validate_catches_broken_content() {
    let mut l = l01();
    l.schema = "kabar.lesson/v0".into();
    l.exercises[1].id = "e01".into();
    if let ExerciseKind::MultipleChoice { answer, .. } = &mut l.exercises[0].kind {
        *answer = 7;
    }
    if let ExerciseKind::FillBlank { sentence, .. } = &mut l.exercises[4].kind {
        *sentence = "Selamat ___ di ___".into();
    }
    if let ExerciseKind::Translate { answers_meaning, .. } = &mut l.exercises[7].kind {
        *answers_meaning = None;
    }
    l.review.verified = true;
    let issues = validate(&l);
    let has = |needle: &str| issues.iter().any(|i| i.to_string().contains(needle));
    assert!(has("expected kabar.lesson/v1"), "{issues:#?}");
    assert!(has("duplicate id"));
    assert!(has("answer 7 is out of range"));
    assert!(has("exactly one ___"));
    assert!(has("from_target needs answers_meaning"));
    assert!(has("only approved content can be verified"));
}

#[test]
fn validate_checks_the_game_id() {
    let mut l = l01();
    let game_issues = |l: &LessonContent| validate(l).into_iter().filter(|i| i.path == "game").count();
    for ok in ["uu.grandmother", "mp.wedi-wedhi"] {
        l.game = Some(ok.into());
        assert_eq!(game_issues(&l), 0, "{ok}");
    }
    for bad in ["pasar", "xx.wedi-wedhi", "mp.", "uu", ""] {
        l.game = Some(bad.into());
        assert_eq!(game_issues(&l), 1, "{bad:?}");
    }
}

#[test]
fn normalize_folds_case_punctuation_and_arabic_variants() {
    assert_eq!(normalize("  Apa   kabar?! "), "apa kabar");
    assert_eq!(normalize("Saya sedang membaca buku."), "saya sedang membaca buku");
    assert_eq!(normalize("Anak-anak bermain di taman."), "anak-anak bermain di taman");
    assert_eq!(normalize("أهلاً وسهلاً!"), normalize("اهلا وسهلا"));
    assert_eq!(normalize("Kowé dèrèng mangan."), "kowe dereng mangan");
    assert_eq!(normalize("شكــراً"), "شكرا");
    assert_eq!(normalize("إلى اللقاء"), normalize("الي اللقاء"));
    assert_eq!(normalize("سلامة"), normalize("سلامه"));
    assert_eq!(normalize("I'm fine — thanks"), "im fine thanks");
    // Decomposed accents (e + U+0300) and every kind of apostrophe.
    assert_eq!(normalize("Kowe\u{0301} de\u{0300}re\u{0300}ng"), "kowe dereng");
    assert_eq!(normalize("Jumʼat"), "jumat");
    assert_eq!(normalize("‘Jum’at’"), "jumat");
}

#[test]
fn grading_text_answers() {
    let l = l01();
    // Dictation: exact, then a one-letter typo, then a real miss.
    let d = ex(&l, "e10");
    assert_eq!(grade(d, &text("selamat sore bu"), EG), Grade::Correct);
    assert_eq!(
        grade(d, &text("Selamat sor, Bu"), EG),
        Grade::Almost { expected: "Selamat sore, Bu.".into() }
    );
    assert_eq!(grade(d, &text("Selamat malam, Bu"), EG), Grade::Wrong);
    // Short words get no typo slack.
    assert_eq!(grade(d, &text("Selamat sore, Ba"), EG), Grade::Wrong);
    // Listen, typed.
    assert_eq!(grade(ex(&l, "e12"), &text("sampai jumpa"), EG), Grade::Correct);
    assert_eq!(
        grade(ex(&l, "e12"), &text("sampaijumpa"), EG),
        Grade::Almost { expected: "Sampai jumpa!".into() }
    );
    // Empty answers are never right.
    assert_eq!(grade(d, &text("  ?"), EG), Grade::Wrong);
}

#[test]
fn indonesian_answers_take_either_register() {
    let ex = |kind| Exercise { id: "x".into(), kind, explain: None, words: vec![] };
    let to_target = |answers: &[&str]| {
        ex(ExerciseKind::Translate {
            direction: Direction::ToTarget,
            source_meaning: Some(Localized::default()),
            source_text: None,
            answers: answers.iter().map(|a| a.to_string()).collect(),
            answers_meaning: None,
        })
    };
    let t = to_target(&["Saya sudah makan, tetapi saya tidak lapar."]);
    for given in [
        "Saya udah makan, tapi saya nggak lapar.",
        "saya udah makan tetapi saya tidak lapar",
        "Saya sudah makan, tapi saya gak lapar",
    ] {
        assert_eq!(grade(&t, &text(given), EG), Grade::Correct, "{given}");
    }
    // A typo elsewhere is still one small slip.
    assert!(matches!(grade(&t, &text("Saya udah makan, tapi saya nggak lapr"), EG), Grade::Almost { .. }));
    // Twins are the same word, not synonyms: a different word stays wrong.
    assert_eq!(grade(&t, &text("Saya belum makan, tapi saya nggak lapar"), EG), Grade::NeedsReview);

    // #298: bipa1.u02.l02.e03 lists only the formal answer.
    let l02_e03 = to_target(&["Saya bisa bahasa Indonesia sedikit."]);
    assert_eq!(
        grade(&l02_e03, &text("Aku bisa bahasa Indonesia dikit"), EG),
        Grade::NeedsReview,
        "aku is not a twin"
    );
    assert_eq!(grade(&l02_e03, &text("Saya bisa bahasa Indonesia dikit"), EG), Grade::Correct);

    // A casual reference accepts the formal answer too.
    let casual = to_target(&["Gimana kabarnya?"]);
    assert_eq!(grade(&casual, &text("Bagaimana kabarnya?"), EG), Grade::Correct);

    // Tiles: the sentence built with "nggak" and "aja" matches a formal answer.
    let build = ex(ExerciseKind::BuildSentence {
        source: Localized::default(),
        answer: "Saya tidak mau, saya di rumah saja.".into(),
        alternatives: vec![],
        distractors: vec!["nggak".into(), "aja".into()],
    });
    assert_eq!(grade(&build, &text("Saya nggak mau saya di rumah aja"), EG), Grade::Correct);

    // Fill-blank chips: either form of the word is the right chip.
    let blank = ex(ExerciseKind::FillBlank {
        sentence: "Saya ___ makan.".into(),
        meaning: Localized::default(),
        options: vec!["udah".into(), "belum".into()],
        answers: vec!["sudah".into()],
    });
    assert_eq!(grade(&blank, &Answer::Choice(0), EG), Grade::Correct);
    assert_eq!(grade(&blank, &Answer::Choice(1), EG), Grade::Wrong);
    // ...unless the chips hold a form and its twin: the item asks which
    // register, so the twin is the wrong chip (bipa1.u06.l01 e07, j5.u03.l10
    // e05 graded the designed distractor Correct).
    let register = ex(ExerciseKind::FillBlank {
        sentence: "Rina ___ surat.".into(),
        meaning: Localized::default(),
        options: vec!["tulis".into(), "menulis".into(), "membaca".into()],
        answers: vec!["menulis".into()],
    });
    assert_eq!(grade(&register, &Answer::Choice(0), EG), Grade::Wrong);
    assert_eq!(grade(&register, &Answer::Choice(1), EG), Grade::Correct);
    let spelling = ex(ExerciseKind::FillBlank {
        sentence: "___ pinarak, Mas!".into(),
        meaning: Localized::default(),
        options: vec!["Monggo".into(), "Mangga".into()],
        answers: vec!["Mangga".into()],
    });
    assert_eq!(super::grade(&spelling, &Answer::Choice(0), EG, "jv"), Grade::Wrong);
    assert_eq!(super::grade(&spelling, &Answer::Choice(1), EG, "jv"), Grade::Correct);

    // Dictation is writing down what was said: the register heard is the answer.
    let dict = ex(ExerciseKind::Dictation {
        text: "Saya udah makan.".into(),
        audio: None,
        meaning: Localized::default(),
    });
    assert_eq!(grade(&dict, &text("saya udah makan"), EG), Grade::Correct);
    assert_ne!(grade(&dict, &text("saya sudah makan"), EG), Grade::Correct);

    // Javanese keeps its own words: "aja" there is "don't", not "saja".
    let jv = to_target(&["Aja mangan."]);
    assert_ne!(super::grade(&jv, &text("Saja mangan."), EG, "jv"), Grade::Correct);
    assert_eq!(super::grade(&jv, &text("Aja mangan"), EG, "jv"), Grade::Correct);
}

#[test]
fn a_twin_never_stands_in_for_a_word_with_its_own_grammar() {
    let ex = |answers: &[&str]| Exercise {
        id: "x".into(),
        kind: ExerciseKind::Translate {
            direction: Direction::ToTarget,
            source_meaning: Some(Localized::default()),
            source_text: None,
            answers: answers.iter().map(|a| a.to_string()).collect(),
            answers_meaning: None,
        },
        explain: None,
        words: vec![],
    };
    // The bare root is the imperative and the object-focus passive: the
    // meN- verb (or its street form) is a different form there.
    let wait = ex(&["Tunggu di sini."]);
    assert_eq!(grade(&wait, &text("tunggu di sini"), EG), Grade::Correct);
    for wrong in ["Menunggu di sini", "Nunggu di sini"] {
        assert_ne!(grade(&wait, &text(wrong), EG), Grade::Correct, "{wrong}");
    }
    let read = ex(&["Buku itu sudah saya baca."]);
    assert_eq!(grade(&read, &text("Buku itu udah saya baca"), EG), Grade::Correct);
    assert_ne!(grade(&read, &text("Buku itu sudah saya membaca"), EG), Grade::Correct);
    // The other way round is street speech dropping meN-, and still right.
    let reads = ex(&["Saya membaca buku."]);
    assert_eq!(grade(&reads, &text("Saya baca buku"), EG), Grade::Correct);
    // niki (this) and niku (that) share a krama twin but aren't one word.
    let this = ex(&["Batik niki sae sanget!"]);
    assert_eq!(super::grade(&this, &text("Batik niki sae sanget"), EG, "jv"), Grade::Correct);
    assert_ne!(super::grade(&this, &text("Batik niku sae sanget"), EG, "jv"), Grade::Correct);
    let krama = ex(&["Batik menika sae sanget!"]);
    assert_eq!(super::grade(&krama, &text("Batik niki sae sanget"), EG, "jv"), Grade::Correct);
}

#[test]
fn a_one_word_answer_gets_typo_slack_only_when_it_is_long() {
    let ex = |answer: &str| Exercise {
        id: "x".into(),
        kind: ExerciseKind::Dictation { text: answer.into(), audio: None, meaning: Localized::default() },
        explain: None,
        words: vec![],
    };
    // One edit off a short word is often another word: sudah / susah, baru / biru.
    assert_eq!(grade(&ex("sudah"), &text("susah"), EG), Grade::Wrong);
    assert_eq!(grade(&ex("baru"), &text("biru"), EG), Grade::Wrong);
    // A long word keeps it.
    assert!(matches!(grade(&ex("membaca"), &text("membca"), EG), Grade::Almost { .. }));
    // In a sentence the other words show what was meant, as before.
    assert!(matches!(grade(&ex("Selamat sore, Bu."), &text("Selamat sor, Bu"), EG), Grade::Almost { .. }));
}

#[test]
fn grading_spec_sentences() {
    let dict = |t: &str| Exercise {
        id: "x".into(),
        kind: ExerciseKind::Dictation { text: t.into(), audio: None, meaning: Localized::default() },
        explain: None,
        words: vec![],
    };
    let d = dict("Saya sedang membaca buku.");
    assert_eq!(grade(&d, &text("saya sedang membaca buku"), EG), Grade::Correct);
    assert!(matches!(grade(&d, &text("Saya sedang membca buku."), EG), Grade::Almost { .. }));
    // Two typos in four words is more than "one small slip".
    assert_eq!(grade(&d, &text("Saya sedeng membca buku."), EG), Grade::Wrong);
    let d = dict("Anak-anak bermain di taman.");
    assert_eq!(grade(&d, &text("anak-anak bermain di taman"), EG), Grade::Correct);
    assert!(matches!(grade(&d, &text("Anak-anak bermain di tamam"), EG), Grade::Almost { .. }));
    // A reduplication written with a space or a 2 is close, not wrong.
    assert!(matches!(grade(&d, &text("Anak anak bermain di taman"), EG), Grade::Almost { .. }));
    assert!(matches!(grade(&d, &text("Anak2 bermain di taman"), EG), Grade::Almost { .. }));
    assert_eq!(grade(&d, &text("Anak bermain di taman"), EG), Grade::Wrong);
    let d = dict("Rumahnya dibersihkan kemarin.");
    assert_eq!(grade(&d, &text("Rumahnya dibersihkan kemarin"), EG), Grade::Correct);
    assert_eq!(grade(&d, &text("Rumahnya membersihkan kemarin"), EG), Grade::Wrong);
}

#[test]
fn grading_choices_and_tiles() {
    let l = l01();
    assert_eq!(grade(ex(&l, "e01"), &Answer::Choice(0), EG), Grade::Correct);
    assert_eq!(grade(ex(&l, "e01"), &Answer::Choice(2), EG), Grade::Wrong);
    assert_eq!(grade(ex(&l, "e05"), &Answer::Choice(0), EG), Grade::Correct);
    assert_eq!(grade(ex(&l, "e05"), &Answer::Choice(1), EG), Grade::Wrong);
    let b = ex(&l, "e07");
    assert_eq!(grade(b, &text("Selamat jalan, sampai jumpa!"), EG), Grade::Correct);
    assert_eq!(grade(b, &text("Selamat tinggal, sampai jumpa!"), EG), Grade::Wrong);
    // Alternatives count.
    let l2 = l02();
    let b2 = ex(&l2, "e05");
    assert_eq!(grade(b2, &text("Baik, terima kasih."), EG), Grade::Correct);
}

#[test]
fn grading_translations() {
    let l = l01();
    let to = ex(&l, "e06");
    assert_eq!(grade(to, &text("selamat malam bu"), EG), Grade::Correct);
    assert_eq!(
        grade(to, &text("Selamat malm, Bu!"), EG),
        Grade::Almost { expected: "Selamat malam, Bu!".into() }
    );
    // An answer that misses every reference is for the learner (later the AI) to judge, not "wrong".
    assert_eq!(grade(to, &text("Malam, Ibu Rina!"), EG), Grade::NeedsReview);

    let from = ex(&l, "e08");
    assert_eq!(grade(from, &text("أهلاً وسهلاً"), EG), Grade::Correct);
    assert_eq!(grade(from, &text("اهلا بيك"), EG), Grade::Correct);
    // English while the UI is in Arabic is still right.
    assert_eq!(grade(from, &text("welcome"), EG), Grade::Correct);
    assert_eq!(grade(from, &text("نورت"), EG), Grade::NeedsReview);
    assert_eq!(references(from, UiLanguage::En), vec!["Welcome!".to_string()]);
}

#[test]
fn speaking_and_match_pairs_never_fail() {
    let l = l01();
    assert_eq!(grade(ex(&l, "e11"), &Answer::Practiced, EG), Grade::Practiced);
    assert_eq!(grade(ex(&l, "e02"), &Answer::Matched { missed: vec!["sore".into()] }, EG), Grade::Correct);
    for id in ["e01", "e06", "e10"] {
        assert_eq!(grade(ex(&l, id), &Answer::Practiced, EG), Grade::Wrong, "{id}");
    }
}

#[test]
fn shuffles_are_deterministic_and_never_identity() {
    for n in 2..10 {
        for seed in 0..50 {
            let s = shuffled(n, seed);
            assert_eq!(s, shuffled(n, seed));
            assert_ne!(s, (0..n).collect::<Vec<_>>());
            let mut sorted = s.clone();
            sorted.sort();
            assert_eq!(sorted, (0..n).collect::<Vec<_>>());
        }
    }
    let p = Player::new(l01());
    let b = ex(p.lesson(), "e07").clone();
    let tiles = p.tiles(&b);
    assert_eq!(tiles, Player::new(l01()).tiles(&b), "same order on every device");
    let mut sorted = tiles.clone();
    sorted.sort();
    let mut expected = vec!["Selamat", "jalan", "sampai", "jumpa", "tinggal", "pagi"];
    expected.sort();
    assert_eq!(sorted, expected);
}

/// Answers every exercise right, except the ids in `miss`.
fn answer(p: &mut Player, miss: &[&str]) -> Grade {
    let e = p.exercise().unwrap().clone();
    let wrong = miss.contains(&e.id.as_str());
    let a = match &e.kind {
        ExerciseKind::MultipleChoice { answer, .. } => {
            Answer::Choice(if wrong { answer + 1 } else { *answer })
        }
        ExerciseKind::Listen { options, answer: Some(a), .. } if !options.is_empty() => {
            Answer::Choice(if wrong { a + 1 } else { *a })
        }
        ExerciseKind::FillBlank { options, answers, .. } if !options.is_empty() => {
            let right = options.iter().position(|o| o == &answers[0]).unwrap();
            Answer::Choice(if wrong { (right + 1) % options.len() } else { right })
        }
        ExerciseKind::MatchPairs { .. } => Answer::Matched { missed: vec![] },
        ExerciseKind::Speaking { .. } | ExerciseKind::SpeakingPrompt { .. } => Answer::Practiced,
        ExerciseKind::Reading { questions, .. } => Answer::Choices(
            questions
                .iter()
                .map(|q| if wrong { (q.answer + 1) % q.options.len() } else { q.answer })
                .collect(),
        ),
        _ if wrong => text("salah sekali"),
        ExerciseKind::FillBlank { answers, .. } => text(&answers[0]),
        _ => text(&references(&e, EG)[0]),
    };
    let g = p.check(&a, EG);
    if g == Grade::NeedsReview {
        p.self_assess(false);
    }
    g
}

#[test]
fn player_walks_slides_exercises_retries_dialogue_summary() {
    let mut p = Player::new(l01());
    assert_eq!(p.step(), Step::Slide(0));
    let total = l01().slides.len() + l01().exercises.len() + 1;
    assert_eq!(p.counter(), (1, total));
    assert_eq!(p.position().step, LessonStep::Slide { index: 0 });
    assert!(p.back().is_none());
    p.advance();
    assert_eq!(p.back().unwrap().step, LessonStep::Slide { index: 0 });
    for _ in 0..4 {
        p.advance();
    }
    assert_eq!(p.step(), Step::Exercise { index: 0, retry: false });

    let mut positions = Vec::new();
    while let Step::Exercise { .. } = p.step() {
        // Miss e03 and e08 (a translation the learner says doesn't match) the first time only.
        let miss: &[&str] =
            if matches!(p.step(), Step::Exercise { retry: true, .. }) { &[] } else { &["e03", "e08"] };
        answer(&mut p, miss);
        // Checking twice returns the same grade and records nothing new.
        let again = p.check(&Answer::Choice(0), EG);
        assert_eq!(Some(&again), p.pending());
        positions.push(p.advance().step);
        assert!(p.fraction() <= 1.0);
    }
    let tail: Vec<_> = positions.iter().rev().take(3).rev().cloned().collect();
    assert_eq!(
        tail,
        vec![
            LessonStep::Exercise { id: "e03".into(), retry: true },
            LessonStep::Exercise { id: "e08".into(), retry: true },
            LessonStep::Dialogue,
        ]
    );
    assert_eq!(p.step(), Step::Dialogue);
    p.add_elapsed(90_000);
    p.advance();
    assert_eq!(p.step(), Step::Summary);
    assert_eq!(p.fraction(), 1.0);
    // Two retries joined the road.
    assert_eq!(p.counter(), (total + 2, total + 2));

    let s = p.summary();
    // 12 exercises, speaking isn't graded: 11 graded, 9 right first time.
    assert_eq!((s.correct, s.graded), (9, 11));
    assert_eq!(s.score, 81);
    assert_eq!(s.xp, XP_FINISH + 9);
    assert_eq!(s.duration_ms, 90_000);
    assert_eq!(s.mistakes, vec!["sore".to_string(), "selamat datang".to_string()]);
    let done = p.completed();
    let e03 = done.results.iter().find(|r| r.id == "e03").unwrap();
    assert_eq!((e03.first, e03.retry), (Outcome::Missed, Some(Outcome::Correct)));
}

#[test]
fn perfect_lesson_earns_the_bonus() {
    let mut p = Player::new(l02());
    while !matches!(p.step(), Step::Summary) {
        if p.exercise().is_some() {
            answer(&mut p, &[]);
        }
        p.advance();
    }
    let s = p.summary();
    assert_eq!(s.score, 100);
    assert_eq!(s.xp, XP_FINISH + s.correct + XP_PERFECT);
    assert!(s.mistakes.is_empty());
}

#[test]
fn resume_keeps_step_and_results() {
    let mut p = Player::new(l02());
    while p.exercise().is_none_or(|e| e.id != "e04") {
        if p.exercise().is_some() {
            answer(&mut p, &["e02", "e03"]);
        }
        p.advance();
    }
    let saved = p.position();
    assert_eq!(saved.step, LessonStep::Exercise { id: "e04".into(), retry: false });
    // Round-trips through JSON, as it does through the sessions table.
    let json = serde_json::to_string(&saved).unwrap();
    let mut q = Player::resume(l02(), &serde_json::from_str(&json).unwrap());
    assert_eq!(q.step(), p.step());
    assert_eq!(q.position(), saved);
    while !matches!(q.step(), Step::Summary) {
        if q.exercise().is_some() {
            answer(&mut q, &[]);
        }
        q.advance();
    }
    // e03 (listen) was missed before the handoff and still got its retry.
    let e03 = q.completed().results.into_iter().find(|r| r.id == "e03").unwrap();
    assert_eq!(e03.retry, Some(Outcome::Correct));
    // match_pairs is never "missed"; its result is a Correct.
    assert_eq!(q.summary().graded, 11);
}

/// Walks `p` to the first try of exercise `id`.
fn walk_to(p: &mut Player, id: &str) {
    while p.exercise().is_none_or(|e| e.id != id) {
        if p.exercise().is_some() {
            answer(p, &[]);
        }
        p.advance();
    }
}

fn reopen(lesson: LessonContent, saved: &LessonPosition) -> Player {
    let json = serde_json::to_string(saved).unwrap();
    Player::resume(lesson, &serde_json::from_str(&json).unwrap())
}

/// A checked answer survives closing the lesson: it reopens on its feedback
/// with Continue, and is never graded a second time.
#[test]
fn a_checked_answer_reopens_on_its_feedback_and_grades_once() {
    let mut p = Player::new(l01());
    walk_to(&mut p, "e03");
    let g = answer(&mut p, &["e03"]);
    assert_eq!(g, Grade::Wrong);
    let saved = p.position();
    assert_eq!(saved.response.as_ref().and_then(|r| r.checked.clone()), Some(SavedGrade::Wrong));

    let mut q = reopen(l01(), &saved);
    assert_eq!(q.step(), p.step());
    assert_eq!(q.pending(), Some(&Grade::Wrong), "feedback, not a fresh Check");
    // The right answer now changes nothing: the first try stays missed.
    let right = Answer::Choice(match &q.exercise().unwrap().kind {
        ExerciseKind::MultipleChoice { answer, .. } => *answer,
        ExerciseKind::Listen { answer: Some(a), .. } => *a,
        k => panic!("{k:?}"),
    });
    assert_eq!(q.check(&right, EG), Grade::Wrong);
    assert_eq!(q.completed().results, p.completed().results);
    q.advance();
    assert_eq!(q.pending(), None);
    assert_eq!(q.position().response, None, "a fresh exercise has nothing saved");
}

/// Positions saved before grades were kept: an exercise whose result is
/// already recorded reopens answered (from the outcome), never as a blank
/// task with a second grading.
#[test]
fn an_old_position_with_a_result_reopens_answered() {
    let mut p = Player::new(l01());
    walk_to(&mut p, "e01");
    answer(&mut p, &[]);
    let mut old = p.position();
    old.response = None;
    let q = reopen(l01(), &old);
    assert_eq!(q.pending(), Some(&Grade::Correct));
    // Before checking, nothing is pending, on any kind.
    let mut fresh = Player::new(l01());
    walk_to(&mut fresh, "e01");
    assert_eq!(reopen(l01(), &fresh.position()).pending(), None);
}

/// Self-review answers come back to their question, and a retry restores
/// only once the retry itself was answered.
#[test]
fn needs_review_and_retries_restore_their_own_pass() {
    let mut p = Player::new(l01());
    walk_to(&mut p, "e08");
    assert_eq!(p.check(&text("salah sekali"), EG), Grade::NeedsReview);
    let q = reopen(l01(), &p.position());
    assert_eq!(q.pending(), Some(&Grade::NeedsReview));
    p.self_assess(false);
    assert_eq!(reopen(l01(), &p.position()).pending(), Some(&Grade::Wrong));

    // On to e08's retry: unanswered there, despite the missed first try.
    let e08 = l01().exercises.iter().position(|e| e.id == "e08").unwrap();
    while p.step() != (Step::Exercise { index: e08, retry: true }) {
        if p.exercise().is_some() && p.pending().is_none() {
            answer(&mut p, &[]);
        }
        p.advance();
    }
    assert_eq!(reopen(l01(), &p.position()).pending(), None);
    answer(&mut p, &[]);
    assert_eq!(reopen(l01(), &p.position()).pending(), Some(&Grade::Correct));
}

/// The text of a choice item's options, in the order shown.
fn option_texts(ex: &Exercise) -> Vec<String> {
    match &ex.kind {
        ExerciseKind::MultipleChoice { options, options_meaning, .. } if options.is_empty() => {
            options_meaning.iter().map(|m| pick(m, EG).to_owned()).collect()
        }
        ExerciseKind::MultipleChoice { options, .. }
        | ExerciseKind::Listen { options, .. }
        | ExerciseKind::FillBlank { options, .. } => options.clone(),
        _ => Vec::new(),
    }
}

#[test]
fn a_retried_choice_item_reshuffles_its_options_and_grades_the_same() {
    // e03 is a multiple-choice item: miss it, and it comes back at the end.
    let mut p = Player::new(l01());
    while p.exercise().is_none_or(|e| e.id != "e03") {
        p.advance();
    }
    let first = p.exercise().unwrap().clone();
    answer(&mut p, &["e03"]);
    p.advance();
    while !matches!(p.step(), Step::Exercise { retry: true, .. }) {
        if p.exercise().is_some() {
            answer(&mut p, &[]);
        }
        p.advance();
    }
    let retry = p.exercise().unwrap().clone();
    assert_eq!(retry.id, "e03");
    let (before, after) = (option_texts(&first), option_texts(&retry));
    assert_ne!(before, after, "same order as the first time");
    let mut sorted = (before.clone(), after.clone());
    sorted.0.sort();
    sorted.1.sort();
    assert_eq!(sorted.0, sorted.1, "the same options, reordered");
    // The answer follows its option.
    assert_eq!(display_answer(&retry, EG), display_answer(&first, EG));
    let ExerciseKind::MultipleChoice { answer: right, .. } = retry.kind else { panic!("e03 is a choice") };
    let ExerciseKind::MultipleChoice { answer: old, .. } = first.kind else { panic!("e03 is a choice") };
    assert_eq!(after[right], before[old]);
    // A resumed lesson shows the same order on the retry.
    let q = Player::resume(l01(), &p.position());
    assert_eq!(q.exercise(), Some(&retry));
    // Grading follows the shown order: the remembered old spot is not the answer.
    let wrong = (0..after.len()).find(|&i| i != right).unwrap();
    let mut q2 = q.clone();
    assert_eq!(q2.check(&Answer::Choice(wrong), EG), Grade::Wrong);
    let mut q3 = q.clone();
    assert_eq!(q3.check(&Answer::Choice(right), EG), Grade::Correct);
    // The first time, an item shows the order of `shown_options`, not the written one.
    let written_lesson = l01();
    let written = ex(&written_lesson, "e03");
    assert_eq!(Some(first.clone()), shown_options(written, seed_of("bipa1.u01.l01")));
    assert_ne!(option_texts(&first), option_texts(written));
}

#[test]
fn a_retry_always_moves_the_right_option() {
    fn right(ex: &Exercise) -> Option<usize> {
        match &ex.kind {
            ExerciseKind::MultipleChoice { answer, .. } => Some(*answer),
            ExerciseKind::Listen { answer, .. } => *answer,
            ExerciseKind::FillBlank { options, answers, .. } => {
                options.iter().position(|o| answers.iter().any(|a| normalize(a) == normalize(o)))
            }
            _ => None,
        }
    }
    let mut checked = 0;
    for l in [l01(), l02()] {
        for ex in &l.exercises {
            for seed in 0..64 {
                let Some(first) = shown_options(ex, seed) else { continue };
                let (Some(view), Some(before)) = (retry_options(ex, seed), right(&first)) else { continue };
                assert_ne!(right(&view), Some(before), "{} seed {seed}", ex.id);
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn retry_options_keep_grading_for_every_choice_item() {
    for l in [l01(), l02()] {
        for ex in &l.exercises {
            let Some(view) = retry_options(ex, 42) else {
                assert!(option_texts(ex).len() < 2, "{} has options but no retry order", ex.id);
                continue;
            };
            assert_eq!(view.id, ex.id);
            let (before, after) = (option_texts(ex), option_texts(&view));
            let first = shown_options(ex, 42).expect("a retried item was shown reordered first");
            assert_ne!(option_texts(&first), after, "{}", ex.id);
            // Picking the same option text grades the same, wherever it moved.
            for (k, text) in after.iter().enumerate() {
                let j = before.iter().position(|t| t == text).unwrap();
                assert_eq!(
                    grade(&view, &Answer::Choice(k), EG),
                    grade(ex, &Answer::Choice(j), EG),
                    "{} option {text:?}",
                    ex.id
                );
            }
            // Deterministic.
            assert_eq!(retry_options(ex, 42), Some(view));
        }
    }
}

#[test]
fn resume_falls_back_to_the_start_for_unknown_positions() {
    let pos = LessonPosition {
        lesson_id: "bipa1.u01.l01".into(),
        step: LessonStep::Exercise { id: "e99".into(), retry: false },
        progress: None,
        response: None,
    };
    assert_eq!(Player::resume(l01(), &pos).step(), Step::Slide(0));
    let other = LessonPosition { lesson_id: "bipa9.u01.l01".into(), ..pos };
    assert_eq!(Player::resume(l01(), &other).step(), Step::Slide(0));
}

#[test]
fn skipping_listening_neither_scores_nor_retries() {
    let mut l = l01();
    l.slides.clear();
    l.dialogue = None;
    l.souvenir = Some(Souvenir {
        id: "bipa1.u01.souvenir".into(),
        title: "Fatahillah".into(),
        note: Localized { ar_eg: "x".into(), ar: "x".into(), en: "x".into() },
    });
    let mut p = Player::new(l);
    assert_eq!(p.step(), Step::Exercise { index: 0, retry: false });
    while !matches!(p.step(), Step::Summary) {
        let e = p.exercise().unwrap();
        if matches!(e.kind, ExerciseKind::Listen { .. } | ExerciseKind::Dictation { .. }) {
            p.skip();
        } else {
            answer(&mut p, &[]);
            p.advance();
        }
    }
    let s = p.summary();
    assert_eq!(s.graded, 8);
    assert_eq!(s.score, 100);
    assert!(p.lesson().souvenir.is_some());
}

#[test]
fn listening_comprehension_answers_a_question_about_the_text() {
    let mut l = l01();
    let i = l
        .exercises
        .iter()
        .position(|e| matches!(&e.kind, ExerciseKind::Listen { options, .. } if !options.is_empty()))
        .unwrap();
    let q = Localized { ar_eg: "إمتى؟".into(), ar: "متى؟".into(), en: "When?".into() };
    if let ExerciseKind::Listen { options, answer, question, .. } = &mut l.exercises[i].kind {
        *options = vec!["pagi".into(), "siang".into(), "malam".into()];
        *answer = Some(1);
        *question = Some(q.clone());
    }
    assert_eq!(validate(&l), vec![]);
    let ex = l.exercises[i].clone();
    assert_eq!(grade(&ex, &Answer::Choice(1), EG), Grade::Correct);
    assert_eq!(grade(&ex, &Answer::Choice(0), EG), Grade::Wrong);
    assert_eq!(display_answer(&ex, EG), "siang");

    // Without the question, the options must be transcripts again.
    if let ExerciseKind::Listen { question, .. } = &mut l.exercises[i].kind {
        *question = None;
    }
    assert!(validate(&l).iter().any(|i| i.message.contains("heard text")));
    // A question needs options to answer it.
    if let ExerciseKind::Listen { options, answer, question, .. } = &mut l.exercises[i].kind {
        options.clear();
        *answer = None;
        *question = Some(q);
    }
    assert!(validate(&l).iter().any(|i| i.message.contains("needs options")));
}

fn finished(score: u32, firsts: &[Outcome]) -> LessonCompleted {
    LessonCompleted {
        score,
        xp: 0,
        duration_ms: 0,
        mistakes: Vec::new(),
        results: firsts
            .iter()
            .enumerate()
            .map(|(i, o)| ExerciseResult {
                id: format!("e{i}"),
                first: *o,
                retry: None,
                mistakes: Vec::new(),
            })
            .collect(),
        pass_verifies: true,
    }
}

#[test]
fn a_reasonable_score_passes_the_lesson() {
    use Outcome::*;
    assert!(passes(&finished(80, &[Correct, Correct, Correct, Almost, Missed])));
    assert!(passes(&finished(100, &[Correct, Correct, Skipped, Practiced])));
    assert!(!passes(&finished(60, &[Correct, Correct, Correct, Missed, Missed])), "too low");
    assert!(!passes(&finished(100, &[Correct, Skipped, Skipped, Practiced])), "mostly skipped");
    assert!(!passes(&finished(100, &[Practiced, Skipped])), "nothing graded");
    assert!(!passes(&finished(100, &[])), "old event without results");
}

/// Since 2026-10-29 a pass is progress only; just old passes still count as
/// the content check, and a new run never does by itself.
#[test]
fn only_old_passes_verify_the_content() {
    use Outcome::*;
    let old = finished(90, &[Correct, Correct, Correct]);
    assert!(verifies_by_pass(&old));
    let new = LessonCompleted { pass_verifies: false, ..old.clone() };
    assert!(passes(&new) && !verifies_by_pass(&new));
    assert!(!verifies_by_pass(&finished(40, &[Missed, Missed, Correct])), "an old fail never did");
    let mut p = Player::new(l02());
    while !matches!(p.step(), Step::Summary) {
        if p.exercise().is_some() {
            answer(&mut p, &[]);
        }
        p.advance();
    }
    assert!(passes(&p.completed()) && !verifies_by_pass(&p.completed()));
}

/// "Try again" on a checked answer: it can be answered once more, graded on
/// screen, but the first grade stays the one recorded.
#[test]
fn trying_again_is_practice_and_keeps_the_first_grade() {
    let mut p = Player::new(l01());
    walk_to(&mut p, "e03");
    assert_eq!(p.try_again(), None, "nothing to try again before Check");
    assert_eq!(answer(&mut p, &["e03"]), Grade::Wrong);
    let recorded = p.completed().results;
    let pos = p.try_again().expect("a checked exercise can be tried again");
    assert_eq!(p.pending(), None);
    assert_eq!(
        pos.response,
        Some(SavedResponse { practice: true, ..Default::default() }),
        "the old feedback is cleared, and practice survives a reopen"
    );
    let mut reopened = reopen(l01(), &pos);
    assert_eq!(reopened.pending(), None, "still unanswered on reopen");
    let right = Answer::Choice(match &reopened.exercise().unwrap().kind {
        ExerciseKind::MultipleChoice { answer, .. } => *answer,
        ExerciseKind::Listen { answer: Some(a), .. } => *a,
        k => panic!("{k:?}"),
    });
    assert_eq!(reopened.check(&right, EG), Grade::Correct, "graded on screen");
    assert_eq!(reopened.completed().results, recorded, "but never recorded");
    assert_eq!(p.check(&right, EG), Grade::Correct, "graded on screen");
    assert_eq!(p.completed().results, recorded, "but never recorded");
    p.advance();
    // The next exercise counts again.
    let before = p.completed().results.len();
    answer(&mut p, &[]);
    assert_eq!(p.completed().results.len(), before + 1);
}

#[test]
fn needs_review_answers_finish_self_check_before_try_again_and_keep_first_grade_after_reopen() {
    let mut p = Player::new(l01());
    walk_to(&mut p, "e08");
    assert_eq!(p.check(&text("نورت"), EG), Grade::NeedsReview);
    assert_eq!(p.try_again(), None, "self-check comes before Try again");
    p.self_assess(false);
    let recorded = p.completed().results;
    assert_eq!(recorded.last().unwrap().first, Outcome::Missed);

    p.try_again().expect("available once self-checked");
    assert_eq!(p.check(&text("يا هلا"), EG), Grade::NeedsReview);
    let mut q = reopen(l01(), &p.position());
    assert_eq!(q.pending(), Some(&Grade::NeedsReview));
    q.self_assess(true);
    assert_eq!(q.pending(), Some(&Grade::Correct));
    assert_eq!(
        q.completed().results,
        recorded,
        "practice self-check after reopen never overwrites first try"
    );
}

/// Critique 2026-12-01 #1: authors put the answer first in ~70% of BIPA 1–2
/// and J1–J2 items. Shown, the right option lands anywhere about evenly.
#[test]
fn the_first_showing_spreads_the_right_option_over_every_position() {
    let written: Vec<Exercise> = (0..600)
        .map(|i| Exercise {
            id: format!("e{i:03}"),
            kind: ExerciseKind::MultipleChoice {
                question: "Apa kabar?".into(),
                question_meaning: None,
                options: vec!["Baik.".into(), "Pagi.".into(), "Sore.".into()],
                options_meaning: Vec::new(),
                answer: 0,
            },
            explain: None,
            words: Vec::new(),
        })
        .collect();
    assert_eq!(answer_positions(&written), vec![600]);
    let seed = seed_of("bipa1.u01.l01");
    let shown: Vec<Exercise> = written.iter().map(|e| shown_options(e, seed).unwrap()).collect();
    let at = answer_positions(&shown);
    assert_eq!(at.len(), 3, "{at:?}");
    for n in &at {
        let share = *n as f64 / 600.0;
        assert!((0.25..=0.42).contains(&share), "{at:?}");
    }
    // Same order on every device and on resume.
    assert_eq!(shown_options(&written[7], seed), Some(shown[7].clone()));
}

/// The shown copy grades exactly like the written item, picked by text, for
/// every choice kind (multiple choice, listen, fill-in chips, reading).
#[test]
fn the_shown_order_keeps_every_answer_index_right() {
    let mut checked = 0;
    for l in [l01(), l02(), long()] {
        let seed = seed_of(&l.id);
        for ex in &l.exercises {
            let Some(view) = shown_options(ex, seed) else {
                assert!(
                    option_texts(ex).len() < 2 && !matches!(ex.kind, ExerciseKind::Reading { .. }),
                    "{}",
                    ex.id
                );
                continue;
            };
            assert_eq!(display_answer(&view, EG), display_answer(ex, EG), "{}", ex.id);
            if let (ExerciseKind::Reading { questions: a, .. }, ExerciseKind::Reading { questions: b, .. }) =
                (&ex.kind, &view.kind)
            {
                for (qa, qb) in a.iter().zip(b) {
                    assert_eq!(qa.options[qa.answer], qb.options[qb.answer]);
                }
                let right = Answer::Choices(b.iter().map(|q| q.answer).collect());
                assert_eq!(grade(&view, &right, EG), Grade::Correct);
                checked += 1;
                continue;
            }
            let (before, after) = (option_texts(ex), option_texts(&view));
            for (k, t) in after.iter().enumerate() {
                let j = before.iter().position(|x| x == t).unwrap();
                assert_eq!(
                    grade(&view, &Answer::Choice(k), EG),
                    grade(ex, &Answer::Choice(j), EG),
                    "{}",
                    ex.id
                );
            }
            checked += 1;
        }
    }
    assert!(checked >= 8, "{checked}");
}

/// Level tests show choice items reordered too, and grade in that order.
#[test]
fn a_level_test_shows_and_grades_the_shown_order() {
    use kabar_protocol::test::{TestContent, TestItem, TestItemKind, TestKind, TestSection, TestSkill};
    let ex = ex(&l01(), "e03").clone();
    let test = TestContent {
        schema: kabar_protocol::test::TEST_SCHEMA.into(),
        id: "bipa1.test".into(),
        language: "id".into(),
        kind: TestKind::Level,
        title: Localized::default(),
        intro: None,
        minutes: 5,
        pass_mark: Some(0.5),
        scoring: None,
        sections: vec![TestSection {
            id: "s".into(),
            skill: TestSkill::Reading,
            level: None,
            title: Localized::default(),
            instructions: None,
            items: vec![TestItem {
                id: ex.id.clone(),
                points: None,
                skill: None,
                level: None,
                unit: None,
                grammar: Vec::new(),
                kind: TestItemKind::Exercise(ex.kind.clone()),
                explain: None,
                words: Vec::new(),
            }],
        }],
        review: Default::default(),
    };
    let mut r = level_test::TestRunner::new(test);
    r.start();
    let shown = r.exercise().unwrap();
    let written = r.item().and_then(TestItem::exercise).unwrap();
    assert_eq!(Some(shown.clone()), shown_options(&written, seed_of("bipa1.test")));
    let right = order::right_option(&shown).unwrap();
    r.answer(&Answer::Choice(right), EG);
    assert_eq!(r.records()[0].scored, level_test::Scored::Earned(1.0));
}

#[test]
fn a_reading_is_right_only_when_every_question_is() {
    let l = long();
    let e01 = ex(&l, "e01");
    let ExerciseKind::Reading { questions, .. } = &e01.kind else { panic!("e01 is a reading") };
    let right: Vec<usize> = questions.iter().map(|q| q.answer).collect();
    assert_eq!(grade(e01, &Answer::Choices(right.clone()), EG), Grade::Correct);
    let mut one_wrong = right.clone();
    one_wrong[1] = (one_wrong[1] + 1) % questions[1].options.len();
    assert_eq!(grade(e01, &Answer::Choices(one_wrong), EG), Grade::Wrong);
    assert_eq!(
        grade(e01, &Answer::Choices(right[..1].to_vec()), EG),
        Grade::Wrong,
        "every question answered"
    );
    assert_eq!(grade(e01, &Answer::Choice(0), EG), Grade::Wrong);
    // The feedback shows each question with its answer.
    let refs = references(e01, UiLanguage::En);
    assert_eq!(refs.len(), questions.len());
    assert!(refs[0].ends_with("Reading a book"), "{refs:?}");
    // A whole text never goes to review as one word: only its `words`.
    assert_eq!(mistake_words(e01), e01.words);
    assert!(mistake_words(ex(&l, "e02")).is_empty());
}

#[test]
fn writing_asks_for_the_self_check_and_a_speaking_prompt_is_practice() {
    let l = long();
    let w = ex(&l, "e03");
    assert_eq!(grade(w, &text("Saya sedang membaca."), EG), Grade::NeedsReview);
    assert_eq!(grade(w, &text("  ... "), EG), Grade::Wrong);
    assert_eq!(references(w, EG), vec![display_answer(w, EG)]);
    assert!(display_answer(w, EG).starts_with("Hari Minggu"));
    assert_eq!(grade(ex(&l, "e05"), &Answer::Practiced, EG), Grade::Practiced);
    assert_eq!(long_form::word_count("Saya — sedang membaca, buku."), 4);

    // Through the player: the learner's self-check decides, and a miss sends
    // only the exercise's words to review.
    let mut p = Player::new(l.clone());
    walk_to(&mut p, "e03");
    assert_eq!(p.check(&text("Saya sedang membaca buku di rumah."), EG), Grade::NeedsReview);
    p.self_assess(false);
    let r = p.completed().results.into_iter().find(|r| r.id == "e03").unwrap();
    assert_eq!(r.first, Outcome::Missed);
    assert_eq!(r.mistakes, vec!["sedang".to_owned(), "dibersihkan".to_owned()]);
    let mut done = Player::new(l);
    while !matches!(done.step(), Step::Summary) {
        if done.exercise().is_some() {
            answer(&mut done, &[]);
        }
        done.advance();
    }
    // Two readings graded; writing self-checked as missed by `answer`; speaking ungraded.
    assert_eq!(done.summary().graded, 4);
}

#[test]
fn validate_catches_broken_long_forms() {
    let mut l = long();
    if let ExerciseKind::Reading { questions, text, .. } = &mut l.exercises[0].kind {
        text.clear();
        questions[0].answer = 9;
        questions[1].options.truncate(1);
    }
    if let ExerciseKind::Writing { sample, checklist, .. } = &mut l.exercises[2].kind {
        sample.clear();
        checklist.truncate(1);
    }
    if let ExerciseKind::SpeakingPrompt { prompt, .. } = &mut l.exercises[4].kind {
        prompt.en.clear();
    }
    let issues = validate(&l);
    let has = |needle: &str| issues.iter().any(|i| i.to_string().contains(needle));
    assert!(has("empty text"), "{issues:#?}");
    assert!(has("answer 9 is out of range"));
    assert!(has("1 options; use 2–4"));
    assert!(has("needs a sample answer"));
    assert!(has("1 self-check points"));
    assert!(has("prompt"));
}

#[test]
fn long_forms_take_their_reading_and_writing_time() {
    let l = long();
    let secs = |id: &str| pacing::exercise_seconds_for(&ex(&l, id).kind);
    // e01: 2 questions + about 50 words read.
    assert!(secs("e01") > 30 + 40 && secs("e01") < 30 + 40 + 30, "{}", secs("e01"));
    assert_eq!(secs("e03"), 120 + 15 * 4);
    assert_eq!(secs("e05"), 90);
}
