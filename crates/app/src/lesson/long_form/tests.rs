//! The upper-level kinds: answers, saved drafts, and a quiz played through
//! the real buttons in Egyptian Arabic.

use super::super::sim::{self, Sim};
use super::*;
use kabar_core::layout::WidthClass;

const LONG: &str = include_str!("../../../../../fixtures/lessons/bipa5.long.yaml");

fn long() -> LessonContent {
    parse_lesson(LONG).unwrap()
}

fn ex(l: &LessonContent, id: &str) -> Exercise {
    l.exercises.iter().find(|e| e.id == id).unwrap().clone()
}

#[test]
fn check_waits_for_every_question_and_enough_words() {
    let l = long();
    let reading = ex(&l, "e01");
    let d = Draft::default();
    assert_eq!(draft_answer(&reading, &d, &[]), None);
    let half = Draft { choices: vec![Some(1), None], ..Draft::default() };
    assert_eq!(draft_answer(&reading, &half, &[]), None);
    let all = Draft { choices: vec![Some(1), Some(0)], ..Draft::default() };
    assert_eq!(draft_answer(&reading, &all, &[]), Some(Answer::Choices(vec![1, 0])));
    assert_eq!(check_hint(&reading), L::HintAnswerAll);

    let writing = ex(&l, "e03");
    let short = Draft { text: "Saya sedang membaca.".into(), ..Draft::default() };
    assert_eq!(draft_answer(&writing, &short, &[]), None, "under min_words");
    let long_enough = Draft { text: "kata ".repeat(15), ..Draft::default() };
    assert!(matches!(draft_answer(&writing, &long_enough, &[]), Some(Answer::Text(_))));
    // No minimum: any words at all.
    let any = Draft { text: "Halo".into(), ..Draft::default() };
    assert!(draft_answer(&ex(&l, "e04"), &any, &[]).is_some());
    assert_eq!(draft_answer(&ex(&l, "e04"), &Draft::default(), &[]), None);
    assert_eq!(draft_answer(&ex(&l, "e05"), &Draft::default(), &[]), Some(Answer::Practiced));
    for (id, want) in [("e01", L::ReadText), ("e03", L::WriteText), ("e05", L::TalkFreely)] {
        assert_eq!(instruction(&ex(&l, id), "id"), want);
    }
}

/// Reading picks are saved by the option's text, so a reshuffled retry (or
/// another device) restores the same answers.
#[test]
fn reading_picks_survive_a_reshuffle() {
    let l = long();
    let written = ex(&l, "e01");
    let shown = kabar_core::lesson::shown_options(&written, 5).unwrap();
    let d = Draft { choices: vec![Some(2), Some(1)], ..Draft::default() };
    let saved = save_draft(&shown, &d, &[]);
    assert_eq!(saved.choices.len(), 2);
    let json = serde_json::to_string(&saved).unwrap();
    let retry = kabar_core::lesson::retry_options(&written, 5).unwrap();
    let back = restore_draft(&retry, &serde_json::from_str(&json).unwrap(), &[]);
    let (ExerciseKind::Reading { questions: a, .. }, ExerciseKind::Reading { questions: b, .. }) =
        (&shown.kind, &retry.kind)
    else {
        panic!("readings")
    };
    for k in 0..2 {
        let before = &a[k].options[d.choices[k].unwrap()];
        let after = &b[k].options[back.choices[k].unwrap()];
        assert_eq!(before, after, "question {k}");
    }
    // Nothing picked saves nothing; other kinds never carry reading picks.
    assert!(save_draft(&shown, &Draft::default(), &[]).choices.is_empty());
    assert!(save_choices(&ex(&l, "e03"), &[Some(0)]).is_empty());
    assert!(restore_choices(&ex(&l, "e03"), &["x".into()]).is_empty());
}

fn quiz() -> Element {
    sim::provide(WidthClass::Compact);
    rsx! { EpisodeQuiz { lesson: long(), on_close: move |_| {} } }
}

fn primary(n: &sim::Node) -> bool {
    n.has_class("lp-primary")
}

/// The three kinds played through the buttons: a reading's questions, a
/// writing box with its word count and self-check, a speaking prompt with
/// its model answer. Egyptian Arabic UI, target text left to right.
#[test]
fn the_long_kinds_play_through_the_buttons() {
    let l = long();
    let mut sim = Sim::new(quiz);
    sim.with(|| consume_context::<Ui>().settings.write().ui_language = UiLanguage::ArEg);
    let html = sim.html();
    assert!(html.contains("اقرا النص، وبعدين جاوب على الأسئلة"), "{html}");
    assert!(html.contains("class=\"lp-reading-text\" lang=\"id\" dir=\"ltr\""), "{html}");
    assert!(sim.find(primary).unwrap().disabled(), "every question first");
    assert!(html.contains("جاوب على كل الأسئلة الأول"), "{html}");

    // e01 as shown: answer both questions right.
    let shown =
        kabar_core::lesson::shown_options(&ex(&l, "e01"), kabar_core::lesson::seed_of(&l.id)).unwrap();
    let ExerciseKind::Reading { questions, .. } = &shown.kind else { panic!() };
    for q in questions {
        let label = pick(&q.options[q.answer], UiLanguage::ArEg).to_string();
        sim.click(move |n| n.has_class("lp-choice") && n.text == label);
    }
    sim.click(primary);
    let html = sim.html();
    assert!(html.contains("class=\"lp-actions good\""), "{html}");
    assert!(html.contains("معنى النص"), "{html}");
    assert_eq!(sim.count(|n| n.has_class("lp-choice") && n.has_class("right")), 2);
    sim.click(primary);

    // e02: one wrong pick shows the marks.
    let shown =
        kabar_core::lesson::shown_options(&ex(&l, "e02"), kabar_core::lesson::seed_of(&l.id)).unwrap();
    let ExerciseKind::Reading { questions, .. } = &shown.kind else { panic!() };
    for (k, q) in questions.iter().enumerate() {
        let i = if k == 0 { (q.answer + 1) % q.options.len() } else { q.answer };
        let label = pick(&q.options[i], UiLanguage::ArEg).to_string();
        sim.click(move |n| n.has_class("lp-choice") && n.text == label);
    }
    sim.click(primary);
    let html = sim.html();
    assert!(html.contains("class=\"lp-actions miss\""), "{html}");
    assert!(html.contains("الإجابات الصح متعلّم عليها فوق."), "{html}");
    assert_eq!(sim.count(|n| n.has_class("lp-choice") && n.has_class("wrong")), 1);
    sim.click(primary);

    // e03: writing, with the word count and the self-check.
    assert!(sim.html().contains("عدد الكلمات: 0 من 15"), "{}", sim.html());
    sim.input(|n| n.has_class("lp-essay"), "Saya sedang membaca.");
    assert!(sim.find(primary).unwrap().disabled(), "under the minimum");
    assert!(sim.html().contains("اكتب شوية كمان الأول"));
    let ExerciseKind::Writing { sample, .. } = &ex(&l, "e03").kind else { panic!() };
    sim.input(|n| n.has_class("lp-essay"), &format!("{sample} Saya senang sekali hari ini."));
    sim.click(primary);
    let html = sim.html();
    assert!(html.contains("class=\"lp-actions review\""), "{html}");
    assert!(html.contains("إجابة نموذجية:") && html.contains("class=\"lp-checklist\""), "{html}");
    assert!(html.contains("لحاجة بتحصل دلوقتي."), "{html}");
    assert!(sim.find(primary).unwrap().disabled(), "the self-check first");
    sim.click_text("أيوه، عملها");
    assert!(sim.html().contains("class=\"lp-actions good\""));
    sim.click(primary);

    // e04: writing without a minimum shows no counter.
    assert!(!sim.html().contains("lp-word-count"));
    sim.input(|n| n.has_class("lp-essay"), "Apa kabar?");
    sim.click(primary);
    sim.click_text("لسه مش كلها");
    assert!(sim.html().contains("class=\"lp-actions miss\""));
    sim.click(primary);

    // e05: a speaking prompt is practice; the model and the list follow.
    let html = sim.html();
    assert!(html.contains("اتكلم بصوت عالي، وبعدين قارن بالنموذج"), "{html}");
    assert!(!html.contains("lp-essay"));
    sim.click(primary);
    let html = sim.html();
    assert!(html.contains("جميل إنك اتكلمت!") && html.contains("إجابة نموذجية:"), "{html}");
}
