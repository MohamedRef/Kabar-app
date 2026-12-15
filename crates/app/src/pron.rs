//! Arabic-script pronunciation (تعريب النطق) under Indonesian and Javanese
//! text, and the guide that explains its letters. The transliteration itself
//! is `kabar_core::pron`.
//!
//! Shown where the learner meets a word (slides, dialogue, new words, answer
//! feedback, the back of review cards, the Reader), never on a question that
//! the Latin text alone should answer.

use dioxus::prelude::*;
use kabar_core::lang::Lang;
use kabar_core::locale::UiLanguage;
use kabar_core::pron::{PronDict, PronRun, join_runs};
use kabar_core::settings::PronMode;

use crate::Ui;
use crate::i18n::Msg;

/// Noto Naskh Arabic, cut to the Arabic block: its vowel marks sit well on
/// fully vowelled text, which not every system Arabic font manages.
const FONT: &[u8] = include_bytes!("../../../content/fonts/NotoNaskhArabic-Kabar.ttf");

/// The `@font-face` for `.pron`, once per app.
pub fn font_css() -> String {
    use base64::Engine as _;
    let b64 = base64::engine::general_purpose::STANDARD.encode(FONT);
    format!(
        "@font-face {{ font-family: \"Kabar Naskh\"; src: url(data:font/ttf;base64,{b64}) format(\"truetype\"); }}"
    )
}

/// `lang` attribute of the target text ("id", "jv") → the rules to use.
pub fn lang_of(tag: &str) -> Lang {
    if tag == "jv" { Lang::Javanese } else { Lang::Indonesian }
}

/// The pronunciation of `text` (a word or a sentence in `tag`), following
/// the setting: always shown, behind a tap, or not at all.
#[component]
pub fn Pron(text: String, tag: String, #[props(default)] inline: bool) -> Element {
    let ui = use_context::<Ui>();
    let mode = ui.settings.read().pronunciation;
    let mut revealed = use_signal(|| false);
    let runs = use_memo(use_reactive!(|(text, tag)| {
        join_runs(PronDict::builtin().text_runs(text.trim(), lang_of(&tag)))
    }));
    if mode == PronMode::Off || runs.read().is_empty() {
        return rsx! {};
    }
    let class = if inline { "pron inline" } else { "pron" };
    if mode == PronMode::Tap && !revealed() {
        // A span, not a button: it often sits inside a button (examples, dialogue).
        return rsx! {
            span {
                class: "{class} pron-reveal",
                role: "button",
                tabindex: "0",
                onclick: move |e| {
                    e.stop_propagation();
                    revealed.set(true);
                },
                onkeydown: move |e: KeyboardEvent| {
                    if e.key() == Key::Enter {
                        e.stop_propagation();
                        revealed.set(true);
                    }
                },
                "{ui.t(Msg::PronShow)}"
            }
        };
    }
    rsx! {
        span { class: "{class}", lang: "ar", dir: "rtl", title: ui.t(Msg::PronTitle), {runs_view(&runs.read())} }
    }
}

/// The runs of a pronunciation: the weak e's syllables faded (`.pron-weak`),
/// so a bare kasra is not read as i. `join_runs` has put a ZWJ on each side
/// of a boundary inside a word, so the letters stay joined.
fn runs_view(runs: &[PronRun]) -> Element {
    rsx! {
        for r in runs.iter() {
            if r.weak {
                span { class: "pron-weak", "{r.text}" }
            } else {
                "{r.text}"
            }
        }
    }
}

/// A small speaker beside Indonesian or Javanese text: tap it to hear the
/// text in its own language's voice (pack clip, neural voice, then the
/// device's). A span, not a button: it often sits inside a button.
#[component]
pub fn Say(text: String, tag: String) -> Element {
    let ui = use_context::<Ui>();
    let missing = use_signal(|| false);
    if text.trim().is_empty() {
        return rsx! {};
    }
    let play = {
        let (text, tag) = (text.clone(), tag.clone());
        move || crate::lesson::speak(text.trim(), &tag, false, None, missing)
    };
    let on_key = play.clone();
    let on_click = play;
    rsx! {
        span {
            class: "say",
            role: "button",
            tabindex: "0",
            title: ui.t(Msg::PronListen),
            aria_label: ui.t(Msg::PronListen),
            onclick: move |e| {
                e.stop_propagation();
                on_click();
            },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Enter || e.key() == Key::Character(" ".into()) {
                    e.stop_propagation();
                    on_key();
                }
            },
            {crate::lesson::speaker_icon()}
        }
    }
}

/// One row of the guide: the Arabic sign, the Latin spelling it stands for,
/// an example word, and how to say it.
struct Row {
    sign: &'static str,
    latin: &'static str,
    example: &'static str,
    lang: Lang,
    /// The sign is shown faded, as the weak e is in the pronunciation.
    weak_sign: bool,
    ar_eg: &'static str,
    ar: &'static str,
    en: &'static str,
}

const ROWS: &[Row] = &[
    Row {
        sign: "بَا بِي بُو",
        latin: "a i u",
        example: "kita",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "الحركة والحرف مع بعض بيقولولك أنهي صوت، مش إنه ممدود: الحروف المتحركة في الإندونيسي كلها قصيرة.",
        ar: "الحركة مع الحرف تدل على نوع الصوت لا على المدّ، فحروف العلة الإندونيسية كلها قصيرة.",
        en: "Mark plus letter names the vowel, not a long one: Indonesian vowels are all short.",
    },
    Row {
        sign: "بِ",
        latin: "e",
        example: "besar",
        lang: Lang::Indonesian,
        weak_sign: true,
        ar_eg: "الكسرة الباهتة (من غير ي) دي الـ e الخفيفة المكتومة، زي الـ e في the الإنجليزي: بتتقال بسرعة، ومش i. besar = بِسَارْ مش «بيسار».",
        ar: "الكسرة الباهتة بلا ياء هي e الخفيفة المهموسة، كصوت e في the الإنجليزية، وليست i.",
        en: "A faded kasra with no letter after it is the weak e (schwa), like the e in English \"the\". It is not i.",
    },
    Row {
        sign: "بَيْ",
        latin: "e",
        example: "sore",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "e مفتوحة، زي «بَيْت» و«لَيْه» بالمصري، مش «باي».",
        ar: "e مفتوحة، كنطق «بَيْت» بالعامية المصرية لا كالفصحى.",
        en: "The open e, read like Egyptian «بَيْت» (bēt), not Classical bayt.",
    },
    Row {
        sign: "بَوْ",
        latin: "o",
        example: "toko",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "o، زي «يَوْم» و«لَوْن» بالمصري، مش «ياو».",
        ar: "o، كنطق «يَوْم» بالعامية المصرية لا كالفصحى.",
        en: "o, read like Egyptian «يَوْم» (yōm), not Classical yawm.",
    },
    Row {
        sign: "پ",
        latin: "p",
        example: "pagi",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "الـ p ليها حرفها: باء بتلات نقط. قولها باء من غير ما تهزّ صوتك، زي الإنجليزي. pagi (الصبح) غير bagi (لـ) بالباء.",
        ar: "للـ p حرف خاص: باء بثلاث نقاط، تنطق باءً مهموسة كما في الإنجليزية. pagi غير bagi.",
        en: "p has its own letter, a ب with three dots. Say a b without voice, as in English. pagi (morning) is not bagi (for).",
    },
    Row {
        sign: "ج",
        latin: "g",
        example: "gula",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "الجيم هنا مصرية بتاعتنا (g)، زي «جمل» بالمصري.",
        ar: "الجيم هنا قاهرية (g) كما في «جمل» بالعامية المصرية.",
        en: "ج is read the Egyptian way: a hard g.",
    },
    Row {
        sign: "دْج",
        latin: "j",
        example: "jalan",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "جيم معطّشة زي الفصحى، زي آخر «بريدج». الدال قبلها عشان متتقريش g: الـ j في الإندونيسي عمرها ما بتبقى g.",
        ar: "الجيم المعطّشة الفصيحة، وتسبقها دال لتمييزها عن g، كما في «بريدج».",
        en: "j as in \"jam\" (the Classical ج); the د in front keeps it apart from g.",
    },
    Row {
        sign: "تْش",
        latin: "c",
        example: "cari",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "زي «تشاي». حرف c في الإندونيسي دايمًا كده.",
        ar: "كصوت «تش»؛ وحرف c في الإندونيسية ينطق هكذا دائمًا.",
        en: "ch as in \"chai\". Indonesian c always sounds like this.",
    },
    Row {
        sign: "نْغ",
        latin: "ng",
        example: "dengan",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "صوت واحد من الأنف، زي ng في sing الإنجليزي، أو النون اللي قبل الكاف في «بنك». الغين هنا مش غين: هي بس علامة إن النون دي أنفية، ومفيش g بعدها. dengan = دِنْغَانْ.",
        ar: "صوت أنفي واحد كـ ng في sing الإنجليزية؛ الغين علامة على النون الأنفية لا تنطق غينًا، ولا g بعدها.",
        en: "ng as in \"sing\": one nasal sound. The غ only marks it; there is no g after it.",
    },
    Row {
        sign: "نْج",
        latin: "ngg",
        example: "tanggal",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "هنا فيه g بجد بعد الصوت الأنفي، زي «إنجلترا». tanggal = تَانْجَالْ، ومش زي dengan.",
        ar: "هنا تأتي g حقيقية بعد الصوت الأنفي، كما في «إنجلترا».",
        en: "ngg: the nasal ng, then a real g, as in \"finger\". tanggal is not like dengan.",
    },
    Row {
        sign: "نْي",
        latin: "ny",
        example: "nyanyi",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "نون ساكنة وبعدها ياء في نَفَس واحد، زي ñ في الإسباني. ny صوت واحد.",
        ar: "نون وياء في صوت واحد، كـ ñ الإسبانية.",
        en: "ny as one sound, like Spanish ñ.",
    },
    Row {
        sign: "ءْ",
        latin: "k",
        example: "tidak",
        lang: Lang::Indonesian,
        weak_sign: false,
        ar_eg: "الـ k في آخر الكلمة بتتقطع زي الهمزة في «لأ» بالمصري، من غير كاف.",
        ar: "تنطق k في آخر المقطع همزةً ساكنة، كما في «لأ».",
        en: "A final k is a catch in the throat, like the stop in \"uh-oh\", not a k.",
    },
    Row {
        sign: "ض ط",
        latin: "dh th",
        example: "dhahar",
        lang: Lang::Javanese,
        weak_sign: false,
        ar_eg: "في الجاوي بس: طرف لسانك يرجع لورا شوية لسقف بُقّك. صوت تقيل، بس من غير تفخيم العربي.",
        ar: "في الجاوية فقط: يرتد طرف اللسان إلى سقف الحلق، صوت ثقيل بلا تفخيم عربي كامل.",
        en: "Javanese only: d and t with the tongue tip curled back. Heavy, but not a full Arabic emphatic.",
    },
    Row {
        sign: "بَوٰ",
        latin: "a",
        example: "apa",
        lang: Lang::Javanese,
        weak_sign: false,
        ar_eg: "الواو اللي فوقها ألف صغيرة (زي واو «الصلوٰة») دي o مفتوحة، بين الـ a والـ o، زي o في dog الإنجليزي. في الجاوي الـ a اللي في آخر الكلمة (واللي قبلها) بتتقال كده.",
        ar: "الواو التي فوقها ألف صغيرة (كواو «الصلوٰة») هي o مفتوحة بين a وo، كـ o في dog الإنجليزية. وبها تنطق a في آخر الكلمة الجاوية (وما قبلها).",
        en: "A و with a small alif on top (as in «الصلوٰة») is the open o, between a and o, like the o in British \"dog\". In Javanese a final a (and the a before it) sounds like this.",
    },
    Row {
        sign: "بَوٰ",
        latin: "o",
        example: "wong",
        lang: Lang::Javanese,
        weak_sign: false,
        ar_eg: "والـ o الجاوي بتتقال مفتوحة كمان في المقطع المقفول (wong) وقبل i أو u (kopi). من غير الألف الصغيرة هي o عادية زي «يَوْم»: loro (اتنين) غير lara (عيّان).",
        ar: "وتنطق o الجاوية مفتوحة أيضًا في المقطع المغلق (wong) وقبل i أو u (kopi)، وبلا الألف الصغيرة هي o المعتادة كـ «يَوْم»: loro (اثنان) غير lara (مريض).",
        en: "Javanese o is open too in a closed syllable (wong) and before i or u (kopi). Without the small alif it is the plain o of «يَوْم»: loro (two) is not lara (sick).",
    },
];

fn pick(lang: UiLanguage, r: &Row) -> &'static str {
    match lang {
        UiLanguage::ArEg => r.ar_eg,
        UiLanguage::Ar => r.ar,
        UiLanguage::En => r.en,
    }
}

/// How to read the pronunciation: one row per sign that isn't plain Arabic.
#[component]
pub fn PronGuide() -> Element {
    let ui = use_context::<Ui>();
    let lang = ui.lang();
    let dict = PronDict::builtin();
    rsx! {
        div { class: "pron-guide",
            p { "{ui.t(Msg::PronGuideIntro)}" }
            table {
                tbody {
                    for r in ROWS {
                        tr { key: "{r.sign}{r.latin}",
                            td { class: "pron-sign", lang: "ar",
                                if r.weak_sign {
                                    span { class: "pron-weak", "{r.sign}" }
                                } else {
                                    "{r.sign}"
                                }
                            }
                            td {
                                bdi { class: "latin", dir: "ltr", "{r.latin}" }
                            }
                            td { class: "pron-example",
                                bdi { class: "latin", dir: "ltr", lang: if r.lang == Lang::Javanese { "jv" } else { "id" }, "{r.example}" }
                                " "
                                span { class: "pron", lang: "ar", dir: "rtl",
                                    {runs_view(&join_runs(dict.text_runs(r.example, r.lang)))}
                                }
                            }
                            td { "{pick(lang, r)}" }
                        }
                    }
                }
            }
            p { class: "muted small", "{ui.t(Msg::PronGuideNote)}" }
        }
    }
}
