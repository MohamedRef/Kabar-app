//! Study time on Stats: the shared time dashboard (`study_ui::TimeDashboard`)
//! on the activity log every device syncs. Lessons (their active time,
//! logged when a lesson ends), new words, reviews and practice each carry
//! their seconds; lessons are placed in their level and unit. The goal is
//! Kak Nur's daily minutes (the lesson timer's goal) and the streak is the
//! Pelita, so Stats never shows two streaks. Kabar already draws a
//! study calendar (`HeatCard`), so the dashboard leaves its own out.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use kabar_core::coach::rewards;
use kabar_core::locale::UiLanguage;
use kabar_protocol::coach::{ActivityEvent, ActivityKind, LocalDate};
use study_ui::time_stats::{Change, Entry, Insight, Kind, Span, Streak, Target, TimeStats};
use study_ui::{DashText, TIME_DASHBOARD_CSS, TimeDashboard};

use crate::coach::Coach;
use crate::coach::labels::minutes_text;
use crate::state::{Db, Ui};
use crate::{Screen, journey};

/// Non-lesson time, grouped as a "course" of its own.
const REVIEW: &str = "review";
const PRACTICE: &str = "practice";
const WORDS: &str = "words";

/// The level a unit belongs to, in either route.
fn level_of(unit: &str) -> String {
    ["id", "jv"]
        .into_iter()
        .filter_map(journey::curriculum)
        .flat_map(|c| &c.levels)
        .find(|l| l.units.iter().any(|u| u.id == unit))
        .map_or_else(String::new, |l| l.id.clone())
}

/// One entry per logged activity with time or answers.
pub fn entries(events: &[ActivityEvent], zone: &kabar_core::coach::zone::Zone) -> Vec<Entry> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for e in events {
        if !seen.insert(e.id.as_str()) {
            continue;
        }
        let hour = (zone.time(e.at_ms).0 / 60).min(23) as u8;
        let ms = u64::from(e.seconds) * 1000;
        let (kind, course, unit, answers, right) = match &e.kind {
            ActivityKind::LessonStep { unit_id, .. } => {
                (Kind::Lesson, level_of(&unit_id.id), unit_id.id.clone(), 0, 0)
            }
            ActivityKind::NewWords { .. } => (Kind::Lesson, WORDS.into(), String::new(), 0, 0),
            ActivityKind::Reviews { cards, correct } => {
                (Kind::Answers, REVIEW.into(), String::new(), *cards, (*correct).min(*cards))
            }
            ActivityKind::Practice { correct, total, .. } => {
                (Kind::Answers, PRACTICE.into(), String::new(), *total, (*correct).min(*total))
            }
            ActivityKind::PlanItemDone { .. } | ActivityKind::Purchase { .. } => continue,
        };
        if ms == 0 && answers == 0 {
            continue;
        }
        out.push(Entry { day: e.date.0, hour, course, unit, kind, ms, answers, right });
    }
    out
}

/// The Pelita as the dashboard's streak.
fn pelita(events: &[ActivityEvent], today: LocalDate) -> Streak {
    let p = rewards::pelita(events, today);
    Streak {
        current: p.streak,
        best: p.best,
        today_met: p.lit_today,
        rests: p.frozen_days.len() as u32,
        rest_used: p.frozen_days.first().is_some_and(|d| today.days_since(*d) < 7),
    }
}

/// A level's or unit's name.
fn title(lang: UiLanguage, course: &str, unit: &str) -> String {
    let pick =
        |t: &kabar_core::journey::Text| if lang == UiLanguage::En { t.en.clone() } else { t.ar.clone() };
    match course {
        REVIEW => return l(lang, "Card reviews", "مراجعة البطاقات", "مراجعة الكروت"),
        PRACTICE => return l(lang, "Practice and games", "التمارين والألعاب", "التمارين والألعاب"),
        WORDS => return l(lang, "New words", "كلمات جديدة", "كلمات جديدة"),
        "" if unit.is_empty() => return l(lang, "Other", "أخرى", "حاجات تانية"),
        _ => {}
    }
    let levels = ["id", "jv"].into_iter().filter_map(journey::curriculum).flat_map(|c| &c.levels);
    for level in levels {
        if unit.is_empty() && level.id == course {
            return format!("{} · {}", level.code, pick(&level.title));
        }
        if let Some(u) = level.units.iter().find(|u| u.id == unit) {
            return format!("{} · {}", level.code, pick(&u.title));
        }
    }
    if unit.is_empty() { course.to_owned() } else { unit.to_owned() }
}

fn l(lang: UiLanguage, en: &str, ar: &str, eg: &str) -> String {
    match lang {
        UiLanguage::En => en,
        UiLanguage::Ar => ar,
        UiLanguage::ArEg => eg,
    }
    .to_owned()
}

/// Saturday-first short weekday names.
fn weekday(lang: UiLanguage, i: usize) -> &'static str {
    const EN: [&str; 7] = ["Sat", "Sun", "Mon", "Tue", "Wed", "Thu", "Fri"];
    const AR: [&str; 7] = ["سبت", "أحد", "اثنين", "ثلاثاء", "أربعاء", "خميس", "جمعة"];
    const EG: [&str; 7] = ["سبت", "حد", "اتنين", "تلات", "أربع", "خميس", "جمعة"];
    match lang {
        UiLanguage::En => EN[i % 7],
        UiLanguage::Ar => AR[i % 7],
        UiLanguage::ArEg => EG[i % 7],
    }
}

/// The words, in the learner's language and digits.
pub(crate) struct Words {
    pub lang: UiLanguage,
    pub eastern: bool,
}

impl Words {
    fn num(&self, n: impl Into<u64>) -> String {
        kabar_core::locale::format_number(n.into(), self.lang, self.eastern)
    }

    fn minutes(&self, m: u32) -> String {
        let (h, r) = (m / 60, m % 60);
        let hours = |h: u32| match (self.lang, h) {
            (UiLanguage::En, 1) => "1 hour".into(),
            (UiLanguage::En, _) => format!("{} hours", self.num(h)),
            (_, 1) => "ساعة".into(),
            (UiLanguage::ArEg, 2) => "ساعتين".into(),
            (UiLanguage::Ar, 2) => "ساعتان".into(),
            (_, 3..=10) => format!("{} ساعات", self.num(h)),
            _ => format!("{} ساعة", self.num(h)),
        };
        let mins = |m: u32| minutes_text(self.lang, m, &self.num(m));
        match (h, r) {
            (0, r) => mins(r),
            (h, 0) => hours(h),
            (h, r) if self.lang == UiLanguage::En => format!("{} {}", hours(h), mins(r)),
            (h, r) => format!("{} و{}", hours(h), mins(r)),
        }
    }

    fn short(&self, m: u32) -> String {
        let (h, r) = (m / 60, m % 60);
        let (hu, mu) = if self.lang == UiLanguage::En { ("h", "m") } else { ("س", "د") };
        match (h, r) {
            (0, r) => format!("{}{mu}", self.num(r)),
            (h, 0) => format!("{}{hu}", self.num(h)),
            (h, r) => format!("{}{hu} {}{mu}", self.num(h), self.num(r)),
        }
    }

    fn days(&self, n: u32) -> String {
        match (self.lang, n) {
            (UiLanguage::En, 1) => "1 day".into(),
            (UiLanguage::En, _) => format!("{} days", self.num(n)),
            (_, 0) => self.num(0u32),
            (_, 1) => "يوم".into(),
            (UiLanguage::ArEg, 2) => "يومين".into(),
            (UiLanguage::Ar, 2) => "يومان".into(),
            (_, 3..=10) => format!("{} أيام", self.num(n)),
            _ => format!("{} يوم", self.num(n)),
        }
    }

    fn answers(&self, n: u32) -> String {
        match (self.lang, n) {
            (UiLanguage::En, 1) => "1 answer".into(),
            (UiLanguage::En, _) => format!("{} answers", self.num(n)),
            (_, 1) => "إجابة".into(),
            (UiLanguage::ArEg, 2) => "إجابتين".into(),
            (UiLanguage::Ar, 2) => "إجابتان".into(),
            (_, 3..=10) => format!("{} إجابات", self.num(n)),
            _ => format!("{} إجابة", self.num(n)),
        }
    }

    fn pct(&self, p: u32) -> String {
        format!("{}%", self.num(p))
    }

    fn hour(&self, h: u8) -> String {
        let h = h % 24;
        let (n, am) = (if h.is_multiple_of(12) { 12 } else { h % 12 }, h < 12);
        match self.lang {
            UiLanguage::En => format!("{}{}", self.num(n), if am { "am" } else { "pm" }),
            _ => format!("{}{}", self.num(n), if am { "ص" } else { "م" }),
        }
    }

    fn date(&self, day: i32) -> String {
        let d = LocalDate(day);
        let (_, m, dd) = d.ymd();
        format!("{} {}/{}", weekday(self.lang, study_ui::time_stats::weekday(day)), self.num(dd), self.num(m))
    }

    fn before(&self, span: Span) -> String {
        match span {
            Span::Day => l(self.lang, "yesterday", "الأمس", "امبارح"),
            Span::Week => l(self.lang, "the week before", "الأسبوع السابق", "الأسبوع اللي قبله"),
            Span::Month => l(self.lang, "the month before", "الشهر السابق", "الشهر اللي قبله"),
        }
    }

    pub fn text(&self, d: DashText, title: &dyn Fn(&str, &str) -> String) -> String {
        let lang = self.lang;
        let t = |en: &str, ar: &str, eg: &str| l(lang, en, ar, eg);
        match d {
            DashText::SpanName => t("Period", "الفترة", "الفترة"),
            DashText::Span(Span::Day) => t("Today", "اليوم", "النهارده"),
            DashText::Span(Span::Week) => t("Week", "أسبوع", "أسبوع"),
            DashText::Span(Span::Month) => t("Month", "شهر", "شهر"),
            DashText::Minutes(m) => self.minutes(m),
            DashText::MinutesShort(m) => self.short(m),
            DashText::TodayTile => t("Studied today", "درست اليوم", "ذاكرت النهارده"),
            DashText::TodayGoal { met: true, .. } => t("Goal met", "بلغت الهدف", "وصلت للهدف"),
            DashText::TodayGoal { goal: 0, .. } => t("No daily goal", "لا هدف يومي", "مفيش هدف يومي"),
            DashText::TodayGoal { goal, .. } => match lang {
                UiLanguage::En => format!("of {}", self.minutes(goal)),
                _ => format!("من هدف {}", self.minutes(goal)),
            },
            DashText::StreakTile => "Pelita".into(),
            DashText::StreakDays(0) => t("Light it today", "أشعله اليوم", "ولّعه النهارده"),
            DashText::StreakDays(n) => self.days(n),
            DashText::StreakSub { best, next } => {
                let best = match lang {
                    UiLanguage::En => format!("Best: {}", self.days(best)),
                    _ => format!("{} {}", t("", "الأطول:", "الأطول:"), self.days(best)),
                };
                match (next, lang) {
                    (Some(n), UiLanguage::En) => format!("{best} · next at {}", self.num(n)),
                    (Some(n), UiLanguage::Ar) => format!("{best} · التالي عند {}", self.num(n)),
                    (Some(n), UiLanguage::ArEg) => format!("{best} · الجاية عند {}", self.num(n)),
                    (None, _) => best,
                }
            }
            DashText::HitTile => t("Goal days", "أيام الهدف", "أيام الهدف"),
            DashText::HitSub { met, of } => match lang {
                UiLanguage::En => format!("{} of {}", self.num(met), self.days(of)),
                _ => format!("{} من {}", self.num(met), self.days(of)),
            },
            DashText::TotalTile(Span::Day) => t("All of today", "اليوم كله", "النهارده كله"),
            DashText::TotalTile(Span::Week) => t("Last 7 days", "آخر 7 أيام", "آخر 7 أيام"),
            DashText::TotalTile(Span::Month) => t("Last 30 days", "آخر 30 يومًا", "آخر 30 يوم"),
            DashText::PerDay(m) => match lang {
                UiLanguage::En => format!("{} per study day", self.minutes(m)),
                UiLanguage::Ar => format!("بمعدل {} في يوم الدراسة", self.minutes(m)),
                UiLanguage::ArEg => format!("متوسط {} في يوم المذاكرة", self.minutes(m)),
            },
            DashText::CompareHead(span) => match lang {
                UiLanguage::En => format!("Against {}", self.before(span)),
                _ => format!("مقارنة بـ{}", self.before(span)),
            },
            DashText::CompareTime => t("Study time", "وقت الدراسة", "وقت المذاكرة"),
            DashText::CompareDays => t("Days studied", "أيام درست فيها", "أيام ذاكرت فيها"),
            DashText::CompareGoalDays => t("Goal days", "أيام بلغت فيها الهدف", "أيام وصلت فيها للهدف"),
            DashText::CompareAccuracy => t("Right answers", "الإجابات الصحيحة", "إجاباتك الصح"),
            DashText::Days(n) => self.days(n),
            DashText::Was(v) => match lang {
                UiLanguage::En => format!("was {v}"),
                _ => format!("كان {v}"),
            },
            DashText::Change { change, points } => {
                let unit = if points { t(" pts", " نقطة", " نقطة") } else { "%".into() };
                match change {
                    Change::Up(p) => format!("+{}{unit}", self.num(p)),
                    Change::Down(p) => format!("−{}{unit}", self.num(p)),
                    Change::Same => t("Steady", "كما هو", "زي ما هو"),
                    Change::New => t("New", "جديد", "جديد"),
                }
            }
            DashText::DaysHead(_) => t("Minutes per day", "الدقائق كل يوم", "دقايقك كل يوم"),
            DashText::HoursToday => t("Today, hour by hour", "اليوم ساعة بساعة", "النهارده ساعة بساعة"),
            DashText::Lessons => t("Lessons and words", "الدروس والكلمات", "الدروس والكلمات"),
            DashText::Answers => t("Reviews and practice", "المراجعة والتمارين", "المراجعة والتمارين"),
            DashText::GoalLine => t("Goal", "الهدف", "الهدف"),
            DashText::AccuracyRow => t("Right answers per day", "نسبة الصواب كل يوم", "نسبة الصح كل يوم"),
            DashText::Accuracy(a) => match lang {
                UiLanguage::En => format!("{} right", self.pct(a)),
                UiLanguage::Ar => format!("{} صواب", self.pct(a)),
                UiLanguage::ArEg => format!("{} صح", self.pct(a)),
            },
            DashText::Date(day) => self.date(day),
            DashText::Weekday(i) => weekday(lang, i).into(),
            DashText::DayTip { day, minutes, answers, met } => {
                let mut s = format!("{}: {}", self.date(day), self.minutes(minutes));
                if answers > 0 {
                    s += &format!(", {}", self.answers(answers));
                }
                if met {
                    s += &t(", goal met", "، بلغت الهدف", "، وصلت للهدف");
                }
                s
            }
            DashText::CalendarHead => t("Goal days", "أيام الهدف", "أيام الهدف"),
            DashText::Less => t("Less", "أقل", "أقل"),
            DashText::More => t("More", "أكثر", "أكتر"),
            DashText::HoursHead => t("When do you study?", "متى تدرس؟", "إمتى بتذاكر؟"),
            DashText::Hour(h) => self.hour(h),
            DashText::WeekdaysHead => {
                t("Average per weekday", "متوسط كل يوم في الأسبوع", "متوسط كل يوم في الأسبوع")
            }
            DashText::CoursesHead => t("Where did the time go?", "أين ذهب وقتك؟", "وقتك راح فين؟"),
            DashText::Answered { answers, accuracy } => match accuracy {
                Some(a) => format!("{} · {}", self.answers(answers), self.text(DashText::Accuracy(a), title)),
                None => self.answers(answers),
            },
            DashText::InsightsHead => t("Notes for you", "ملاحظات لك", "ملاحظات عليك"),
            DashText::Insight(i) => self.insight(i, title),
            DashText::Close => t("Close", "إغلاق", "اقفل"),
            DashText::Empty => t(
                "Nothing studied in this period yet. Your next lesson shows up here.",
                "لا دراسة مسجلة في هذه الفترة بعد. درسك القادم سيظهر هنا.",
                "لسه مفيش مذاكرة متسجلة في الفترة دي. درسك الجاي هيظهر هنا.",
            ),
            DashText::OpenHint => t("Open", "افتح", "افتح"),
        }
    }

    fn insight(&self, i: Insight, title: &dyn Fn(&str, &str) -> String) -> String {
        let lang = self.lang;
        let pick = |en: String, ar: String, eg: String| match lang {
            UiLanguage::En => en,
            UiLanguage::Ar => ar,
            UiLanguage::ArEg => eg,
        };
        match i {
            Insight::GoalMet { minutes } => {
                let m = self.minutes(minutes);
                pick(
                    format!("Today's goal is met ({m}). Nice work!"),
                    format!("بلغت هدف اليوم ({m}). عمل جميل!"),
                    format!("وصلت لهدف النهارده ({m}). شغل حلو!"),
                )
            }
            Insight::GoalLeft { minutes } => {
                let m = self.minutes(minutes);
                pick(
                    format!("{m} more and today's goal is met."),
                    format!("بقي {m} وتبلغ هدف اليوم."),
                    format!("فاضل {m} وتوصل لهدف النهارده."),
                )
            }
            Insight::Milestone { days } => {
                let d = self.days(days);
                pick(
                    format!("The Pelita has been lit {d} in a row. Keep going!"),
                    format!("البيليتا مضاءة {d} متتالية. واصل!"),
                    format!("البيليتا منوّرة {d} ورا بعض. كمّل كده!"),
                )
            }
            Insight::Record { minutes } => {
                let m = self.minutes(minutes);
                pick(
                    format!("Your longest study day so far: {m}."),
                    format!("اليوم أطول يوم دراسة لك حتى الآن: {m}."),
                    format!("النهارده أطول يوم مذاكرة ليك لحد دلوقتي: {m}."),
                )
            }
            Insight::Welcome => self.text_t(
                "Welcome back! Every minute today counts.",
                "أهلًا بعودتك! كل دقيقة اليوم تُحدث فرقًا.",
                "منوّر تاني! كل دقيقة النهارده بتفرق.",
            ),
            Insight::More { span, pct } => {
                let (p, b) = (self.num(pct), self.before(span));
                pick(
                    format!("You studied {p}% more than {b}."),
                    format!("درست أكثر بـ{p}% من {b}."),
                    format!("ذاكرت أكتر بـ{p}% من {b}."),
                )
            }
            Insight::Less { span, pct } => {
                let (p, b) = (self.num(pct), self.before(span));
                pick(
                    format!("{p}% less time than {b}. A short lesson today gets the rhythm back."),
                    format!("الوقت أقل بـ{p}% من {b}. درس قصير اليوم يعيدك للإيقاع."),
                    format!("الوقت أقل بـ{p}% من {b}. درس قصير النهارده يرجّعك للإيقاع."),
                )
            }
            Insight::HitRate { span, pct } => {
                let p = self.num(pct);
                let month = span == Span::Month;
                pick(
                    format!("Goal met on {p}% of this {}'s days.", if month { "month" } else { "week" }),
                    format!("بلغت هدفك في {p}% من أيام {}.", if month { "هذا الشهر" } else { "هذا الأسبوع" }),
                    format!("وصلت لهدفك في {p}% من أيام {}.", if month { "الشهر ده" } else { "الأسبوع ده" }),
                )
            }
            Insight::BestHour { hour } => {
                let (a, b) = (self.hour(hour), self.hour((hour + 2) % 24));
                pick(
                    format!("You study most between {a} and {b}. Keep the hard parts for then."),
                    format!("أكثر وقت تدرس فيه من {a} إلى {b}. اجعل فيه الأجزاء الصعبة."),
                    format!("أكتر وقت بتذاكر فيه من {a} لـ{b}. خلّي فيه الحاجات التقيلة."),
                )
            }
            Insight::BestWeekday { weekday: w } => {
                let d = weekday(lang, w);
                pick(
                    format!("{d} is your biggest study day."),
                    format!("يوم {d} أكثر يوم تدرس فيه."),
                    format!("يوم الـ{d} أكتر يوم بتذاكر فيه."),
                )
            }
            Insight::LongerDaysSharper { long, short } => {
                let (a, b) = (self.num(long), self.num(short));
                pick(
                    format!("On goal days {a}% of your answers are right; on shorter days {b}%."),
                    format!("في أيام الهدف إجاباتك {a}% صحيحة، وفي الأيام الأقصر {b}%."),
                    format!("في الأيام اللي وصلت فيها للهدف إجاباتك {a}% صح، وفي الأيام الأقصر {b}%."),
                )
            }
            Insight::Focus { course, unit, pct } => {
                let (p, name) = (self.num(pct), title(&course, &unit));
                pick(
                    format!("{p}% of your time went to {name}."),
                    format!("{p}% من وقتك ذهب إلى {name}."),
                    format!("{p}% من وقتك راح لـ{name}."),
                )
            }
            Insight::RestUsed => self.text_t(
                "A freeze kept your Pelita this week; today's goal keeps it lit.",
                "حمى التجميد البيليتا هذا الأسبوع، وهدف اليوم يبقيها مضاءة.",
                "التجميد حافظ على البيليتا الأسبوع ده، وهدف النهارده يخليها منوّرة.",
            ),
        }
    }

    fn text_t(&self, en: &str, ar: &str, eg: &str) -> String {
        l(self.lang, en, ar, eg)
    }
}

/// Everything the dashboard reads.
pub fn time_stats(coach: &Coach, db: &Db) -> TimeStats {
    let events = coach.events.read();
    let today = coach.today();
    let goal =
        coach.profile.read().as_ref().map_or(0, |profile| {
            u32::from(crate::coach::plan_for(db, profile, &events, today).size.minutes())
        });
    TimeStats::new(entries(&events, &coach.zone()), today.0, goal).with_streak(pelita(&events, today))
}

/// The dashboard on Stats.
#[component]
pub fn TimeSection() -> Element {
    let ui = use_context::<Ui>();
    let (Some(coach), Some(db)) = (try_use_context::<Coach>(), try_use_context::<Db>()) else {
        return rsx! {};
    };
    let stats = time_stats(&coach, &db);
    let settings = ui.settings.read();
    let (lang, eastern) = (settings.ui_language, settings.eastern_digits);
    drop(settings);
    let words = std::rc::Rc::new(Words { lang, eastern });
    rsx! {
        style { {TIME_DASHBOARD_CSS} }
        div { class: "section-head", h2 { {l(lang, "Study time", "وقت الدراسة", "وقت المذاكرة")} } }
        TimeDashboard {
            stats,
            hide_calendar: true,
            text: move |d: DashText| words.text(d, &|c: &str, u: &str| title(lang, c, u)),
            title: move |(c, u): (String, String)| title(lang, &c, &u),
            on_open: move |target: Target| go(ui, target),
        }
    }
}

fn go(ui: Ui, target: Target) {
    let mut screen = ui.screen;
    match target {
        Target::Today => screen.set(Screen::Today),
        Target::Goal => screen.set(Screen::Coach),
        Target::Unit { unit, .. } if !unit.is_empty() => journey::open_unit(ui, unit),
        Target::Course(c) | Target::Unit { course: c, .. } if c == REVIEW => screen.set(Screen::Review),
        Target::Course(c) | Target::Unit { course: c, .. } if c == PRACTICE => screen.set(Screen::Play),
        Target::Course(c) | Target::Unit { course: c, .. } if c == WORDS => screen.set(Screen::Reader),
        _ => screen.set(Screen::Journey),
    }
}

#[cfg(test)]
mod tests {
    use kabar_protocol::coach::LessonActivityUnit;
    use kabar_protocol::{DeviceId, Hlc};

    use super::*;

    fn event(id: &str, day: i32, at_hour: u64, seconds: u32, kind: ActivityKind) -> ActivityEvent {
        ActivityEvent {
            id: id.into(),
            hlc: Hlc { wall_ms: 0, counter: 0, device: DeviceId("t".into()) },
            date: LocalDate(day),
            at_ms: day as u64 * 86_400_000 + at_hour * 3_600_000,
            kind,
            seconds,
        }
    }

    #[test]
    fn activities_become_lesson_and_answer_time_once_each() {
        let zone = kabar_core::coach::zone::Zone::with_history(120, &[], 0);
        let unit = journey::curriculum("id").unwrap().levels[0].units[0].id.clone();
        let lesson = ActivityKind::LessonStep {
            unit_id: LessonActivityUnit { id: unit.clone(), plan_item_id: None },
            done: true,
        };
        let events = vec![
            event("a", 20_000, 18, 600, lesson.clone()),
            event("a", 20_000, 18, 600, lesson),
            event("b", 20_000, 19, 120, ActivityKind::Reviews { cards: 10, correct: 8 }),
            event("c", 20_000, 19, 0, ActivityKind::PlanItemDone { item_id: "x".into() }),
        ];
        let e = entries(&events, &zone);
        assert_eq!(e.len(), 2, "replays and plan ticks add no time");
        assert_eq!(
            (e[0].kind, e[0].unit.as_str(), e[0].hour, e[0].ms),
            (Kind::Lesson, unit.as_str(), 20, 600_000)
        );
        assert!(!e[0].course.is_empty(), "a unit is placed in its level");
        assert_eq!((e[1].kind, e[1].answers, e[1].right), (Kind::Answers, 10, 8));
        assert!(title(UiLanguage::En, &e[0].course, &unit).contains(" · "));
        assert_eq!(title(UiLanguage::ArEg, REVIEW, ""), "مراجعة الكروت");
    }

    #[test]
    fn words_agree_in_every_language() {
        let eg = Words { lang: UiLanguage::ArEg, eastern: false };
        let en = Words { lang: UiLanguage::En, eastern: false };
        assert_eq!(eg.minutes(80), "ساعة و20 دقيقة");
        assert_eq!(eg.days(2), "يومين");
        assert_eq!(en.minutes(125), "2 hours 5 min");
        assert_eq!(en.short(80), "1h 20m");
        assert_eq!(eg.hour(21), "9م");
        let none = |_: &str, _: &str| String::new();
        assert_eq!(en.text(DashText::Change { change: Change::Up(12), points: false }, &none), "+12%");
    }
}
