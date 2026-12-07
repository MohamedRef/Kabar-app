//! The quiet study timer in the lesson's top bar (shared
//! `study_ui::StudyTimer`): today's study minutes toward the daily goal Kak
//! Nur's plan sets (`DailyPlan::size`, the minutes Today shows), and what is
//! left.
//!
//! Today's time is what the activity log already holds for today (finished
//! lessons, reviews and practice, on every device: `history::day`) plus the
//! active time in this lesson, which the log gets when the lesson ends.
//! Whether the numbers show is a synced setting (`study_timer_hidden`).

use dioxus::prelude::*;
use kabar_core::locale::UiLanguage;
use study_ui::TimerText;

use crate::coach::Coach;
use crate::coach::labels::minutes_text;
use crate::state::{Db, Ui};

/// The words, in the learner's language and digits.
pub(crate) fn words(lang: UiLanguage, num: impl Fn(u32) -> String, t: TimerText) -> String {
    use UiLanguage::*;
    let mins = |n: u32| minutes_text(lang, n, &num(n));
    match (t, lang) {
        (TimerText::Spent(n), En) => format!("{} min", num(n)),
        (TimerText::Spent(n), _) => format!("{} د", num(n)),
        (TimerText::Left(n), En) => format!("{} left", num(n)),
        (TimerText::Left(n), ArEg) => format!("فاضل {}", num(n)),
        (TimerText::Left(n), Ar) => format!("بقي {}", num(n)),
        (TimerText::Done, En) => "Goal met".into(),
        (TimerText::Done, ArEg) => "وصلت للهدف".into(),
        (TimerText::Done, Ar) => "بلغت الهدف".into(),
        (TimerText::Sitting(n), En) => format!("This lesson: {}", mins(n)),
        (TimerText::Sitting(n), ArEg) => format!("في الدرس ده: {}", mins(n)),
        (TimerText::Sitting(n), Ar) => format!("في هذا الدرس: {}", mins(n)),
        (TimerText::Today(n), En) => format!("Studied today: {}", mins(n)),
        (TimerText::Today(n), ArEg) => format!("ذاكرت النهارده: {}", mins(n)),
        (TimerText::Today(n), Ar) => format!("درست اليوم: {}", mins(n)),
        (TimerText::Clock, En) => "Studied today".into(),
        (TimerText::Clock, ArEg) => "ذاكرت النهارده".into(),
        (TimerText::Clock, Ar) => "درست اليوم".into(),
        (TimerText::Goal(n), En) => format!("Daily goal: {}", mins(n)),
        (TimerText::Goal(n), ArEg) => format!("هدفك اليومي: {}", mins(n)),
        (TimerText::Goal(n), Ar) => format!("هدفك اليومي: {}", mins(n)),
        (TimerText::LeftLong(n), En) => format!("Left to your goal: {}", mins(n)),
        (TimerText::LeftLong(n), ArEg) => format!("فاضل لهدفك: {}", mins(n)),
        (TimerText::LeftLong(n), Ar) => format!("بقي لهدفك: {}", mins(n)),
        (TimerText::DoneLong, En) => "You reached today's goal".into(),
        (TimerText::DoneLong, ArEg) => "وصلت لهدف النهارده".into(),
        (TimerText::DoneLong, Ar) => "بلغت هدف اليوم".into(),
        (TimerText::Paused, En) => "It pauses by itself when you leave the app or step away.".into(),
        (TimerText::Paused, ArEg) => "بيقف لوحده لما تسيب التطبيق أو تبعد عنه شوية.".into(),
        (TimerText::Paused, Ar) => "يتوقف وحده حين تترك التطبيق أو تبتعد عنه قليلًا.".into(),
        (TimerText::Hide, En) => "Hide the timer".into(),
        (TimerText::Hide, ArEg) => "اخفي العدّاد".into(),
        (TimerText::Hide, Ar) => "أخفِ العدّاد".into(),
        (TimerText::Show, En) => "Show the timer".into(),
        (TimerText::Show, ArEg) => "اظهر العدّاد".into(),
        (TimerText::Show, Ar) => "أظهر العدّاد".into(),
        (TimerText::Name, En) => "Study timer".into(),
        (TimerText::Name, ArEg | Ar) => "عدّاد المذاكرة".into(),
    }
}

/// The timer in the lesson bar. Test harnesses without the coach or the
/// database draw nothing.
#[component]
pub fn LessonTimer() -> Element {
    let ui = use_context::<Ui>();
    let (Some(coach), Some(db)) = (try_use_context::<Coach>(), try_use_context::<Db>()) else {
        return rsx! {};
    };
    // This lesson's active time; the log gets the lesson when it ends.
    let mut live = use_signal(|| 0i64);
    let today = coach.today();
    let events = coach.events.read();
    let logged_ms = u64::from(kabar_core::coach::history::day(&events, today).seconds) * 1000;
    let goal =
        coach.profile.read().as_ref().map_or(0, |profile| {
            u32::from(crate::coach::plan_for(&db, profile, &events, today).size.minutes())
        });
    drop(events);
    let settings = ui.settings.read();
    let (lang, eastern, hidden) =
        (settings.ui_language, settings.eastern_digits, settings.study_timer_hidden);
    drop(settings);
    let text = Callback::new(move |t: TimerText| {
        words(lang, |n| kabar_core::locale::format_number(u64::from(n), lang, eastern), t)
    });
    rsx! {
        study_ui::StudyTimer {
            today_ms: logged_ms + live().max(0) as u64,
            goal_min: goal,
            hidden,
            text,
            on_hidden: move |h: bool| ui.update_settings(&db, |s| s.study_timer_hidden = h),
            on_active: move |delta: i64| live += delta,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eg(t: TimerText) -> String {
        words(UiLanguage::ArEg, |n| n.to_string(), t)
    }

    #[test]
    fn minutes_agree_in_arabic_and_read_in_english() {
        assert_eq!(eg(TimerText::Today(1)), "ذاكرت النهارده: دقيقة");
        assert_eq!(eg(TimerText::LeftLong(2)), "فاضل لهدفك: دقيقتين");
        assert_eq!(eg(TimerText::Goal(30)), "هدفك اليومي: 30 دقيقة");
        assert_eq!(eg(TimerText::Sitting(7)), "في الدرس ده: 7 دقايق");
        assert_eq!(words(UiLanguage::En, |n| n.to_string(), TimerText::Left(35)), "35 left");
        assert_eq!(words(UiLanguage::Ar, |n| n.to_string(), TimerText::Spent(25)), "25 د");
    }
}
