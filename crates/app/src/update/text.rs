//! Updates' own strings (Settings › Updates, the banner and the
//! "new version" notification).

use kabar_core::locale::UiLanguage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum U {
    Build,
    // why updates are off here
    OffDev,
    OffKey,
    OffPlatform,
    OffBundle,
    // where things stand
    UpToDate,
    Checking,
    CheckNow,
    NotForDevice,
    Available,
    Download,
    Downloading,
    Ready,
    InstallNow,
    InstallRestart,
    Installing,
    InstallingAndroid,
    NeedsPermission,
    OpenPermission,
    TryAgain,
    Installed,
    RestartNow,
    NextLaunch,
    FailedNetwork,
    FailedDownload,
    FailedVerify,
    FailedInstall,
    TooNew,
    KeyChanged,
    NotPublished,
    FollowAlpha,
    NothingPublishedYet,
    SwitchingChannel,
    Later,
    // mode and channel
    Mode,
    ModeAuto,
    ModeAutoHint,
    ModeNotify,
    ModeNotifyHint,
    ModeOff,
    ModeOffHint,
    Channel,
    Alpha,
    Beta,
    Stable,
    Preview,
    PreviewChannelNote,
    WhatsNew,
    // the notification Android shows once the new Kabar is in
    DoneTitle,
    DoneBody,
    ReadyTitle,
    // the "new version" notification (Android, Mac) and its switch
    NoticeAvailable,
    NoticeReady,
    NoticeInstalled,
    NoticeTapAvailable,
    NoticeTapReady,
    NoticeTapInstalled,
    NoticeChannel,
    NotifyToggle,
    // the "what's new" sheet (sheet.rs)
    WhatsNewAsk,
    History,
    HistoryHint,
    HistoryEmpty,
    LessonsNews,
    LessonsEmpty,
    UpdatedTitle,
    KindNew,
    KindImproved,
    KindFixed,
    BadgeLatest,
    BadgeInstalled,
    BadgeNew,
    BadgeContent,
    ContentWaiting,
    Today,
    Yesterday,
    TwoDaysAgo,
    DaysAgo,
    ShowAll,
    ShowLess,
    // a long release's summary, its finished lessons, and changelog search
    Digest,
    AndApp,
    FinishedChanged,
    Search,
    AllLevels,
    AllKinds,
    ClearSearch,
    NoMatch,
    Found,
    Earlier,
    ShowOlder,
    Close,
    GotIt,
    NoDetails,
    // Settings › Updates: what's on this device, and what a check found
    AppRow,
    ContentRow,
    ContentUpdated,
    ContentWaitingShort,
    ContentSame,
    ContentFailed,
    ContentDownloading,
    ContentDownloadingShort,
    PacksRefreshed,
    LastChecked,
    NeverChecked,
    CheckFailedShort,
    OffShort,
    ReopenHint,
    OnThisDevice,
    HowItWorks,
    // one view per update step, and the mobile-data question (stage.rs)
    PermissionHint,
    OpenReleases,
    MeteredTitle,
    MeteredBody,
    MeteredNote,
    MeteredNow,
    MeteredWait,
    StageBackground,
    StageShowNotes,
    StageHideNotes,
    WifiQueued,
}

pub fn ut(lang: UiLanguage, u: U) -> &'static str {
    use U::*;
    use UiLanguage::*;
    match (u, lang) {
        (Build, ArEg | Ar) => "بناء",
        (Build, En) => "build",

        (OffDev, ArEg) => {
            "دي نسخة تطوير، فمش بتدوّر على تحديثات. النسخ اللي على الموبايل والتابلت والماك هي اللي بتتحدّث."
        }
        (OffDev, Ar) => {
            "هذا إصدار تطوير، فلا يبحث عن تحديثات. الإصدارات المثبّتة على الهاتف واللوحي والماك هي التي تتحدّث."
        }
        (OffDev, En) => {
            "This is a development build, so it doesn't look for updates. The builds on your phone, tablet and Mac do."
        }
        (OffKey, ArEg) => {
            "التحديث التلقائي هيشتغل أول ما مفتاح التحديثات يتعمل على الماك (خطوة واحدة يوم النسخة الأولى)."
        }
        (OffKey, Ar) => {
            "سيعمل التحديث التلقائي بمجرد إنشاء مفتاح التحديثات على الماك (خطوة واحدة يوم الإصدار الأول)."
        }
        (OffKey, En) => "Updates switch on once the update key is made on the Mac (one step on release day).",
        (OffPlatform, ArEg) => "مفيش نسخ منشورة للجهاز ده.",
        (OffPlatform, Ar) => "لا توجد إصدارات منشورة لهذا الجهاز.",
        (OffPlatform, En) => "No builds are published for this device.",
        (OffBundle, ArEg) => "Kabar شغال من فولدر البناء مش من Kabar.app، فمش هيقدر يبدّل نفسه.",
        (OffBundle, Ar) => "يعمل Kabar من مجلد البناء لا من Kabar.app، فلا يمكنه استبدال نفسه.",
        (OffBundle, En) => {
            "Kabar is running from a build folder, not from Kabar.app, so it can't replace itself."
        }

        (UpToDate, ArEg) => "معاك أحدث نسخة",
        (UpToDate, Ar) => "لديك أحدث إصدار",
        (UpToDate, En) => "You have the newest Kabar",
        (Checking, ArEg) => "بندوّر على تحديث…",
        (Checking, Ar) => "جارٍ البحث عن تحديث…",
        (Checking, En) => "Looking for an update…",
        (CheckNow, ArEg) => "دوّر على تحديث",
        (CheckNow, Ar) => "ابحث عن تحديث",
        (CheckNow, En) => "Check for updates",
        (NotForDevice, ArEg) => "فيه نسخة جديدة، بس لسه مش جاهزة للجهاز ده.",
        (NotForDevice, Ar) => "يوجد إصدار جديد، لكنه غير جاهز لهذا الجهاز بعد.",
        (NotForDevice, En) => "A new version is out, but not for this device yet.",
        (Available, ArEg) => "نزلت نسخة جديدة",
        (Available, Ar) => "صدر إصدار جديد",
        (Available, En) => "A new Kabar is out",
        (Download, ArEg) => "نزّلها",
        (Download, Ar) => "نزّله",
        (Download, En) => "Download",
        (Downloading, ArEg) => "بتنزل…",
        (Downloading, Ar) => "جارٍ التنزيل…",
        (Downloading, En) => "Downloading…",
        (Ready, ArEg) => "النسخة الجديدة جاهزة",
        (Ready, Ar) => "الإصدار الجديد جاهز",
        (Ready, En) => "The new Kabar is ready",
        (InstallNow, ArEg) => "ثبّتها دلوقتي",
        (InstallNow, Ar) => "ثبّته الآن",
        (InstallNow, En) => "Install now",
        (InstallRestart, ArEg) => "حدّث وافتح من جديد",
        (InstallRestart, Ar) => "حدّث وأعد التشغيل",
        (InstallRestart, En) => "Update and restart",
        (Installing, ArEg) => "بنثبّت…",
        (Installing, Ar) => "جارٍ التثبيت…",
        (Installing, En) => "Installing…",
        (InstallingAndroid, ArEg) => {
            "لو أندرويد سألك، دوس «تثبيت». Kabar هيقفل ثانية ويرجع بالنسخة الجديدة، وكل حاجة محفوظة."
        }
        (InstallingAndroid, Ar) => {
            "إن سألك أندرويد فاضغط «تثبيت». سيُغلق Kabar لحظة ويعود بالإصدار الجديد، وكل شيء محفوظ."
        }
        (InstallingAndroid, En) => {
            "If Android asks, tap Install. Kabar closes for a moment and comes back new; everything is saved."
        }
        (NeedsPermission, ArEg) => {
            "عشان Kabar يقدر يحدّث نفسه، شغّل «السماح من هذا المصدر» في الصفحة اللي فتحت، وارجع هنا."
        }
        (NeedsPermission, Ar) => {
            "ليتمكن Kabar من تحديث نفسه، فعّل «السماح من هذا المصدر» في الصفحة التي فُتحت ثم عُد إلى هنا."
        }
        (NeedsPermission, En) => {
            "To let Kabar update itself, turn on “Allow from this source” on the page that opened, then come back."
        }
        (OpenPermission, ArEg) => "افتح الإعداد",
        (OpenPermission, Ar) => "افتح الإعداد",
        (OpenPermission, En) => "Open the setting",
        (TryAgain, ArEg) => "جرّب تاني",
        (TryAgain, Ar) => "حاول مجددًا",
        (TryAgain, En) => "Try again",
        (Installed, ArEg) => "النسخة الجديدة اتحطّت مكان القديمة",
        (Installed, Ar) => "حلّ الإصدار الجديد محل القديم",
        (Installed, En) => "The new Kabar is in place",
        (RestartNow, ArEg) => "افتح من جديد دلوقتي",
        (RestartNow, Ar) => "أعد التشغيل الآن",
        (RestartNow, En) => "Restart now",
        (NextLaunch, ArEg) => "أو هتشتغل لوحدها المرة الجاية اللي تفتح فيها Kabar.",
        (NextLaunch, Ar) => "أو سيعمل تلقائيًا في المرة القادمة التي تفتح فيها Kabar.",
        (NextLaunch, En) => "Or it starts by itself the next time you open Kabar.",
        (FailedNetwork, ArEg) => "ماعرفناش نوصل لمكان التحديثات. Kabar هيجرّب تاني بعدين لوحده.",
        (FailedNetwork, Ar) => "تعذّر الوصول إلى مصدر التحديثات. سيحاول Kabar مجددًا لاحقًا.",
        (FailedNetwork, En) => "Couldn't reach the update server. Kabar will try again later by itself.",
        (FailedDownload, ArEg) => "التنزيل ماكملش. النسخة اللي معاك سليمة، جرّب تاني بعد شوية.",
        (FailedDownload, Ar) => "لم يكتمل التنزيل. نسختك الحالية سليمة، حاول مجددًا بعد قليل.",
        (FailedDownload, En) => "The download didn't finish. Your current Kabar is fine; try again in a bit.",
        (FailedVerify, ArEg) => "التحديث ده ماعدّاش فحص الأمان (التوقيع أو البصمة)، فـKabar ماثبّتوش.",
        (FailedVerify, Ar) => "لم يجتز هذا التحديث فحص الأمان (التوقيع أو البصمة)، فلم يثبّته Kabar.",
        (FailedVerify, En) => {
            "This update didn't pass Kabar's safety check (signature or checksum), so it wasn't installed."
        }
        (FailedInstall, ArEg) => "التثبيت ماكملش. نسختك الحالية سليمة زي ما هي.",
        (FailedInstall, Ar) => "لم يكتمل التثبيت. إصدارك الحالي سليم كما هو.",
        (FailedInstall, En) => "Installing didn't finish. Your current Kabar is untouched.",
        (TooNew, ArEg) => "التحديث ده محتاج تثبيت بإيدك مرة واحدة (من الماك)، وبعدها يرجع تلقائي.",
        (TooNew, Ar) => "يحتاج هذا التحديث إلى تثبيت يدوي مرة واحدة (من الماك)، ثم يعود تلقائيًا.",
        (TooNew, En) => {
            "This update needs one install by hand (from the Mac); after that it's automatic again."
        }
        (KeyChanged, ArEg) => {
            "مفتاح توقيع نسخ المعاينة اتغيّر، فالنسخة دي مش هتقدر تتأكد من الجديد. نزّل kabar-preview.apk بإيدك مرة واحدة، وبعدها يرجع تلقائي."
        }
        (KeyChanged, Ar) => {
            "تغيّر مفتاح توقيع إصدارات المعاينة، فلا يستطيع هذا الإصدار التحقق من الجديد. نزّل kabar-preview.apk يدويًا مرة واحدة، ثم يعود تلقائيًا."
        }
        (KeyChanged, En) => {
            "The preview signing key changed, so this build can't verify new ones. Install the newest kabar-preview.apk by hand once; after that it's automatic again."
        }
        (NotPublished, ArEg) => {
            "لسه مفيش ولا نسخة اتنشرت على القناة دي، فمفيش منها تحديثات ولا دروس جديدة. ارجع لألفا عشان التحديثات توصلك."
        }
        (NotPublished, Ar) => {
            "لم يُنشر أي إصدار على هذه القناة بعد، فلا تصل منها تحديثات ولا دروس جديدة. ارجع إلى ألفا لتصلك التحديثات."
        }
        (NotPublished, En) => {
            "Nothing has been published on this channel yet, so no updates or new lessons come from it. Switch back to alpha to get them."
        }
        (FollowAlpha, ArEg) => "ارجع لألفا",
        (FollowAlpha, Ar) => "ارجع إلى ألفا",
        (FollowAlpha, En) => "Switch to alpha",
        (NothingPublishedYet, ArEg) => "لسه مفيش نسخ اتنشرت عليها، فالقناة ماتغيّرتش.",
        (NothingPublishedYet, Ar) => "لم يُنشر عليها أي إصدار بعد، فلم تتغيّر القناة.",
        (NothingPublishedYet, En) => "nothing has been published there yet, so the channel didn't change.",
        (SwitchingChannel, ArEg) => "بيحوّل على القناة دي…",
        (SwitchingChannel, Ar) => "جارٍ التحويل إلى هذه القناة…",
        (SwitchingChannel, En) => "switching to this channel…",
        (Later, ArEg) => "بعدين",
        (Later, Ar) => "لاحقًا",
        (Later, En) => "Later",

        (Mode, ArEg) => "إزاي يحصل التحديث",
        (Mode, Ar) => "طريقة التحديث",
        (Mode, En) => "How updates happen",
        (ModeAuto, ArEg) => "تلقائي",
        (ModeAuto, Ar) => "تلقائي",
        (ModeAuto, En) => "Automatic",
        (ModeAutoHint, ArEg) => {
            "بينزل لوحده في الخلفية، ويتثبّت في وقت هادي: على الماك المرة الجاية اللي تفتحه، وعلى أندرويد وKabar في الخلفية ومش في نص درس."
        }
        (ModeAutoHint, Ar) => {
            "ينزل وحده في الخلفية ويُثبَّت في وقت هادئ: على الماك عند الفتح التالي، وعلى أندرويد حين يكون Kabar في الخلفية وليس في منتصف درس."
        }
        (ModeAutoHint, En) => {
            "Downloads in the background and installs at a calm moment: on the Mac at the next launch, on Android while Kabar is in the background and not mid-lesson."
        }
        (ModeNotify, ArEg) => "قولّي الأول",
        (ModeNotify, Ar) => "أخبرني أولًا",
        (ModeNotify, En) => "Tell me first",
        (ModeNotifyHint, ArEg) => "بيدوّر لوحده ويقولّك، وانت تختار إمتى تنزّل وتثبّت.",
        (ModeNotifyHint, Ar) => "يبحث وحده ويخبرك، وأنت تختار متى تنزّل وتثبّت.",
        (ModeNotifyHint, En) => "Looks by itself and tells you; you choose when to download and install.",
        (ModeOff, ArEg) => "بس لما أدوس",
        (ModeOff, Ar) => "فقط عندما أطلب",
        (ModeOff, En) => "Only when I check",
        (ModeOffHint, ArEg) => "مش هيدوّر لوحده خالص.",
        (ModeOffHint, Ar) => "لن يبحث وحده أبدًا.",
        (ModeOffHint, En) => "Never looks by itself.",
        (Channel, ArEg) => "القناة",
        (Channel, Ar) => "القناة",
        (Channel, En) => "Channel",
        (Alpha, ArEg | Ar) => "ألفا",
        (Alpha, En) => "Alpha",
        (Beta, ArEg | Ar) => "بيتا",
        (Beta, En) => "Beta",
        (Stable, ArEg) => "ثابتة",
        (Stable, Ar) => "مستقرة",
        (Stable, En) => "Stable",
        (Preview, ArEg | Ar) => "معاينة",
        (Preview, En) => "Preview",
        (PreviewChannelNote, ArEg) => {
            "المعاينة بتنزل مع كل تعديل، فممكن تلاقي فيها حاجة لسه مش مظبوطة. على الماك هيوصلك منها المحتوى بس. ترجع للألفا وقت ما تحب."
        }
        (PreviewChannelNote, Ar) => {
            "تصل المعاينة مع كل تعديل، وقد تجد فيها ما لم يكتمل بعد. على الماك يصلك منها المحتوى فقط. يمكنك الرجوع إلى ألفا متى شئت."
        }
        (PreviewChannelNote, En) => {
            "Preview brings every change as it lands, so some things may still be rough. On the Mac it brings content only. Switch back to alpha any time."
        }
        (WhatsNew, ArEg) => "الجديد",
        (WhatsNew, Ar) => "الجديد",
        (WhatsNew, En) => "What's new",

        (DoneTitle, ArEg) => "Kabar اتحدّث",
        (DoneTitle, Ar) => "تحدّث Kabar",
        (DoneTitle, En) => "Kabar was updated",
        (DoneBody, ArEg) => "افتحه وكمّل من مكانك.",
        (DoneBody, Ar) => "افتحه وتابع من حيث توقفت.",
        (DoneBody, En) => "Open it and carry on where you left off.",
        (ReadyTitle, ArEg) => "تحديث Kabar جاهز: دوس عشان تثبّته",
        (ReadyTitle, Ar) => "تحديث Kabar جاهز: المس للتثبيت",
        (ReadyTitle, En) => "Kabar's update is ready: tap to install",

        (NoticeAvailable, ArEg) => "نزلت نسخة جديدة من Kabar",
        (NoticeAvailable, Ar) => "صدر إصدار جديد من Kabar",
        (NoticeAvailable, En) => "A new Kabar is out",
        (NoticeReady, ArEg) => "نسخة Kabar الجديدة جاهزة تتثبّت",
        (NoticeReady, Ar) => "إصدار Kabar الجديد جاهز للتثبيت",
        (NoticeReady, En) => "The new Kabar is ready to install",
        (NoticeInstalled, ArEg) => "نسخة Kabar الجديدة اتحطّت",
        (NoticeInstalled, Ar) => "ثُبّت إصدار Kabar الجديد",
        (NoticeInstalled, En) => "The new Kabar is in place",
        (NoticeTapAvailable, ArEg) => "دوس تشوف الجديد وتنزّلها.",
        (NoticeTapAvailable, Ar) => "المس لترى الجديد وتنزّله.",
        (NoticeTapAvailable, En) => "Tap to see what's new and download it.",
        (NoticeTapReady, ArEg) => "اتنزّلت واتأكدنا منها. دوس عشان تثبّتها.",
        (NoticeTapReady, Ar) => "نُزّل وتُحقّق منه. المس للتثبيت.",
        (NoticeTapReady, En) => "Downloaded and checked. Tap to install it.",
        (NoticeTapInstalled, ArEg) => "هتشتغل أول ما تفتح Kabar تاني.",
        (NoticeTapInstalled, Ar) => "سيعمل عند فتح Kabar مرة أخرى.",
        (NoticeTapInstalled, En) => "It starts the next time you open Kabar.",
        (NoticeChannel, ArEg) => "نسخ Kabar الجديدة",
        (NoticeChannel, Ar) => "إصدارات Kabar الجديدة",
        (NoticeChannel, En) => "New Kabar versions",
        (NotifyToggle, ArEg) => "ابعتلي إشعار أول ما تنزل نسخة جديدة",
        (NotifyToggle, Ar) => "أرسل إشعارًا عند صدور إصدار جديد",
        (NotifyToggle, En) => "Send a notification when a new version is out",

        (WhatsNewAsk, ArEg) => "إيه الجديد؟",
        (WhatsNewAsk, Ar) => "ما الجديد؟",
        (WhatsNewAsk, En) => "What's new?",
        (History, ArEg | Ar) => "سجل التغييرات",
        (History, En) => "Changelog",
        (HistoryHint, ArEg) => "كل نسخة واللي اتغيّر فيها، من الأحدث للأقدم.",
        (HistoryHint, Ar) => "كل إصدار وما تغيّر فيه، من الأحدث إلى الأقدم.",
        (HistoryHint, En) => "Every build and what it changed, newest first.",
        (LessonsNews, ArEg) => "الجديد في الدروس",
        (LessonsNews, Ar) => "الجديد في الدروس",
        (LessonsNews, En) => "What's new in the lessons",
        (LessonsEmpty, ArEg) => "لسه مفيش دروس اتضافت أو اتغيّرت متسجّلة. هتظهر هنا مع أول تحديث للدروس.",
        (LessonsEmpty, Ar) => "لم تُسجَّل دروس جديدة أو معدَّلة بعد. ستظهر هنا مع أول تحديث للدروس.",
        (LessonsEmpty, En) => {
            "No lesson changes recorded yet. They show up here with the next lesson update."
        }
        (HistoryEmpty, ArEg) => "لسه مفيش تغييرات متسجّلة. هتظهر هنا مع أول تحديث.",
        (HistoryEmpty, Ar) => "لا توجد تغييرات مسجّلة بعد. ستظهر هنا مع أول تحديث.",
        (HistoryEmpty, En) => "Nothing recorded yet. Changes show up here with the next update.",
        (UpdatedTitle, ArEg) => "Kabar اتحدّث",
        (UpdatedTitle, Ar) => "تم تحديث Kabar",
        (UpdatedTitle, En) => "Kabar was updated",
        (KindNew, ArEg | Ar) => "جديد",
        (KindNew, En) => "New",
        (KindImproved, ArEg) => "اتحسّن",
        (KindImproved, Ar) => "تحسينات",
        (KindImproved, En) => "Improved",
        (KindFixed, ArEg) => "اتصلّح",
        (KindFixed, Ar) => "إصلاحات",
        (KindFixed, En) => "Fixed",
        (BadgeLatest, ArEg | Ar) => "الأحدث",
        (BadgeLatest, En) => "Latest",
        (BadgeInstalled, ArEg) => "اللي معاك",
        (BadgeInstalled, Ar) => "المثبّت",
        (BadgeInstalled, En) => "Installed",
        (BadgeNew, ArEg | Ar) => "جديد عليك",
        (BadgeNew, En) => "Not installed yet",
        (BadgeContent, ArEg) => "تحديث محتوى",
        (BadgeContent, Ar) => "تحديث محتوى",
        (BadgeContent, En) => "Content update",
        (ContentWaiting, ArEg) => "دروس ومحتوى جديد نزلوا، وهيظهروا أول ما تفتح Kabar تاني، من غير تثبيت.",
        (ContentWaiting, Ar) => "نُزِّل محتوى جديد، وسيظهر عند فتح Kabar في المرة القادمة، دون تثبيت.",
        (ContentWaiting, En) => {
            "New lessons and content are in; they show the next time Kabar opens, with nothing to install."
        }
        (Today, ArEg) => "النهارده",
        (Today, Ar) => "اليوم",
        (Today, En) => "Today",
        (Yesterday, ArEg) => "امبارح",
        (Yesterday, Ar) => "أمس",
        (Yesterday, En) => "Yesterday",
        (TwoDaysAgo, ArEg) => "من يومين",
        (TwoDaysAgo, Ar) => "منذ يومين",
        (TwoDaysAgo, En) => "2 days ago",
        (DaysAgo, ArEg) => "من {n} أيام",
        (DaysAgo, Ar) => "منذ {n} أيام",
        (DaysAgo, En) => "{n} days ago",
        (ShowAll, ArEg) => "اعرض الكل ({n})",
        (ShowAll, Ar) => "عرض الكل ({n})",
        (ShowAll, En) => "Show all ({n})",
        (Digest, ArEg) => {
            "{changes|تغيير واحد|تغييرين|تغييرات|تغيير|تغيير} في {levels|مستوى واحد|مستويين|مستويات|مستوى|مستوى}{app}؛ الأكتر: {top} ({n})"
        }
        (Digest, Ar) => {
            "{changes|تغيير واحد|تغييران|تغييرات|تغييرًا|تغيير} في {levels|مستوى واحد|مستويين|مستويات|مستوًى|مستوى}{app}؛ الأكثر: {top} ({n})"
        }
        (Digest, En) => "{changes|change|changes} in {levels|level|levels}{app}; most: {top} ({n})",
        (AndApp, ArEg) => " والتطبيق",
        (AndApp, Ar) => " والتطبيق",
        (AndApp, En) => " and the app",
        (FinishedChanged, ArEg) => {
            "{n|درس خلصته اتغيّر|درسين خلصتهم اتغيّروا|دروس خلصتها اتغيّرت|درس خلصتهم اتغيّروا|درس خلصتهم اتغيّروا}"
        }
        (FinishedChanged, Ar) => {
            "{n|درس أنهيته تغيّر|درسان أنهيتهما تغيّرا|دروس أنهيتها تغيّرت|درسًا أنهيتها تغيّرت|درس أنهيته تغيّر}"
        }
        (FinishedChanged, En) => "{n|lesson you finished changed|lessons you finished changed}",
        (Search, ArEg) => "دوّر في التغييرات",
        (Search, Ar) => "ابحث في التغييرات",
        (Search, En) => "Search the changes",
        (AllLevels, ArEg) => "كل المستويات",
        (AllLevels, Ar) => "كل المستويات",
        (AllLevels, En) => "All levels",
        (AllKinds, ArEg) => "كل الأنواع",
        (AllKinds, Ar) => "كل الأنواع",
        (AllKinds, En) => "All kinds",
        (ClearSearch, ArEg) => "امسح البحث",
        (ClearSearch, Ar) => "امسح البحث",
        (ClearSearch, En) => "Clear search",
        (NoMatch, ArEg) => "مفيش تغيير بالكلام ده",
        (NoMatch, Ar) => "لا يوجد تغيير بهذه الكلمات",
        (NoMatch, En) => "No change has these words",
        (Found, ArEg) => "{n|تغيير واحد|تغييرين|تغييرات|تغيير|تغيير} في {b|نسخة واحدة|نسختين|نسخ|نسخة|نسخة}",
        (Found, Ar) => {
            "{n|تغيير واحد|تغييران|تغييرات|تغييرًا|تغيير} في {b|إصدار واحد|إصدارين|إصدارات|إصدارًا|إصدار}"
        }
        (Found, En) => "{n|change|changes} in {b|build|builds}",
        (ShowLess, ArEg) => "اعرض أقل",
        (ShowLess, Ar) => "عرض أقل",
        (ShowLess, En) => "Show less",
        (Earlier, ArEg) => "نسخ قبل كده",
        (Earlier, Ar) => "إصدارات سابقة",
        (Earlier, En) => "Earlier builds",
        (ShowOlder, ArEg) => "اعرض الأقدم",
        (ShowOlder, Ar) => "عرض الأقدم",
        (ShowOlder, En) => "Show older",
        (Close, ArEg) => "اقفل",
        (Close, Ar) => "إغلاق",
        (Close, En) => "Close",
        (GotIt, ArEg) => "تمام",
        (GotIt, Ar) => "حسنًا",
        (GotIt, En) => "Got it",
        (NoDetails, ArEg) => "النسخة دي مفيهاش تفاصيل مكتوبة.",
        (NoDetails, Ar) => "لا توجد تفاصيل مكتوبة لهذا الإصدار.",
        (NoDetails, En) => "This build came without details.",
        (AppRow, ArEg) => "البرنامج",
        (AppRow, Ar) => "التطبيق",
        (AppRow, En) => "The app",
        (ContentRow, ArEg) => "الدروس والشكل",
        (ContentRow, Ar) => "الدروس والمظهر",
        (ContentRow, En) => "Lessons and look",
        (ContentUpdated, ArEg) => "اتحدّثت من غير تثبيت",
        (ContentUpdated, Ar) => "حُدِّثت دون تثبيت",
        (ContentUpdated, En) => "Updated without an install",
        (ContentWaitingShort, ArEg) => "دروس جديدة نزلت: اقفل Kabar وافتحه",
        (ContentWaitingShort, Ar) => "نُزِّل محتوى جديد: أغلق Kabar وافتحه",
        (ContentWaitingShort, En) => "New lessons are in: reopen Kabar",
        (ContentSame, ArEg) => "الدروس والشكل على آخر حاجة",
        (ContentSame, Ar) => "الدروس والمظهر محدَّثة",
        (ContentSame, En) => "Lessons and look are up to date",
        (ContentFailed, ArEg) => "في دروس جديدة بس ماعرفناش ننزّلها. هنجرّب تاني في الفحص الجاي.",
        (ContentFailed, Ar) => "يوجد محتوى جديد لكن تعذّر تنزيله. سنحاول في الفحص القادم.",
        (ContentFailed, En) => "New lessons are out but didn't come through. The next check tries again.",
        (ContentDownloading, ArEg) => "بينزّل ملف الدروس الجديد",
        (ContentDownloading, Ar) => "يُنزَّل ملف الدروس الجديد",
        (ContentDownloading, En) => "Downloading the new lessons file",
        (ContentDownloadingShort, ArEg) => "بينزّل الدروس",
        (ContentDownloadingShort, Ar) => "يُنزِّل الدروس",
        (ContentDownloadingShort, En) => "Downloading lessons",
        (PacksRefreshed, ArEg) => "واتحدّث كمان {n|باك صوت واحد|باكين صوت|باكات صوت|باك صوت|باك صوت}.",
        (PacksRefreshed, Ar) => "وحُدِّثت أيضًا {n|حزمة صوت واحدة|حزمتا صوت|حزم صوت|حزمة صوت|حزمة صوت}.",
        (PacksRefreshed, En) => "{n|audio pack was|audio packs were} refreshed too.",
        (LastChecked, ArEg) => "آخر فحص: {when}",
        (LastChecked, Ar) => "آخر فحص: {when}",
        (LastChecked, En) => "Last checked: {when}",
        (NeverChecked, ArEg) => "لسه مافحصناش",
        (NeverChecked, Ar) => "لم يُفحص بعد",
        (NeverChecked, En) => "Not checked yet",
        (CheckFailedShort, ArEg) => "آخر فحص ماوصلش",
        (CheckFailedShort, Ar) => "تعذّر الفحص الأخير",
        (CheckFailedShort, En) => "The last check didn't get through",
        (OffShort, ArEg) => "التحديثات مقفولة هنا",
        (OffShort, Ar) => "التحديثات متوقفة هنا",
        (OffShort, En) => "Updates are off here",
        (ReopenHint, ArEg) => "اقفل Kabar خالص وافتحه تاني عشان تشوفها.",
        (ReopenHint, Ar) => "أغلق Kabar تمامًا وافتحه من جديد لتظهر.",
        (ReopenHint, En) => "Close Kabar fully and open it again to see them.",
        (OnThisDevice, ArEg) => "على الجهاز ده",
        (OnThisDevice, Ar) => "على هذا الجهاز",
        (OnThisDevice, En) => "On this device",
        (HowItWorks, ArEg) => "إزاي بيتحدّث",
        (HowItWorks, Ar) => "طريقة التحديث",
        (HowItWorks, En) => "How it updates",
        (PermissionHint, ArEg) => "افتح الإعداد، فعّله لـ Kabar، وارجع دوس «جرّب تاني».",
        (PermissionHint, Ar) => "افتح الإعداد وفعّله لـ Kabar، ثم ارجع واضغط «حاول مجددًا».",
        (PermissionHint, En) => "Open the setting, allow it for Kabar, then come back and tap Try again.",
        (OpenReleases, ArEg) => "افتح صفحة النسخ",
        (OpenReleases, Ar) => "افتح صفحة الإصدارات",
        (OpenReleases, En) => "Open the releases page",
        (MeteredTitle, ArEg) => "إنت على نت الموبايل",
        (MeteredTitle, Ar) => "أنت على بيانات الجوال",
        (MeteredTitle, En) => "You're on mobile data",
        (MeteredBody, ArEg) => "النسخة الجديدة هتاخد من باقتك",
        (MeteredBody, Ar) => "سيستهلك الإصدار الجديد من باقتك",
        (MeteredBody, En) => "The new version will use your data plan",
        (MeteredNote, ArEg) => "لو استنيت، هتنزل لوحدها أول ما تتوصّل بواي فاي، ومش هتحتاج تعمل حاجة.",
        (MeteredNote, Ar) => "إن انتظرت، سيُنزَّل تلقائيًا عند اتصالك بشبكة واي فاي دون أن تفعل شيئًا.",
        (MeteredNote, En) => "If you wait, it downloads by itself on Wi-Fi; nothing else to do.",
        (MeteredNow, ArEg) => "نزّل دلوقتي",
        (MeteredNow, Ar) => "نزّل الآن",
        (MeteredNow, En) => "Download now",
        (MeteredWait, ArEg) => "استنى الواي فاي",
        (MeteredWait, Ar) => "انتظر الواي فاي",
        (MeteredWait, En) => "Wait for Wi-Fi",
        (StageBackground, ArEg) => "كمّل في الخلفية",
        (StageBackground, Ar) => "تابِع في الخلفية",
        (StageBackground, En) => "Keep going in the background",
        (StageShowNotes, ArEg) => "إيه الجديد فيها؟",
        (StageShowNotes, Ar) => "ما الجديد فيه؟",
        (StageShowNotes, En) => "What's in it?",
        (StageHideNotes, ArEg) => "اخفي التغييرات",
        (StageHideNotes, Ar) => "أخفِ التغييرات",
        (StageHideNotes, En) => "Hide the changes",
        (WifiQueued, ArEg) => "هتنزل لوحدها أول ما تتوصّل بواي فاي",
        (WifiQueued, Ar) => "سيُنزَّل تلقائيًا عند الاتصال بواي فاي",
        (WifiQueued, En) => "It downloads by itself once you're on Wi-Fi",
    }
}

impl crate::i18n::Text for U {
    fn text(self, lang: UiLanguage) -> &'static str {
        ut(lang, self)
    }
}

/// "and 3 more" after a short list of changes, with Arabic's dual and plural.
pub fn more_changes(lang: UiLanguage, n: usize) -> String {
    match lang {
        UiLanguage::ArEg => match n {
            1 => "وحاجة كمان".to_owned(),
            2 => "وحاجتين كمان".to_owned(),
            _ if (3..=10).contains(&(n % 100)) => format!("و{n} حاجات كمان"),
            _ => format!("و{n} حاجة كمان"),
        },
        UiLanguage::Ar => match n {
            1 => "وتغيير آخر".to_owned(),
            2 => "وتغييران آخران".to_owned(),
            _ if (3..=10).contains(&(n % 100)) => format!("و{n} تغييرات أخرى"),
            _ if (11..=99).contains(&(n % 100)) => format!("و{n} تغييرًا آخر"),
            _ => format!("و{n} تغيير آخر"),
        },
        UiLanguage::En => format!("and {n} more"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_changes_counts_like_arabic_does() {
        let eg: Vec<String> = [1, 2, 3, 11, 100, 303].map(|n| more_changes(UiLanguage::ArEg, n)).into();
        assert_eq!(
            eg,
            [
                "وحاجة كمان",
                "وحاجتين كمان",
                "و3 حاجات كمان",
                "و11 حاجة كمان",
                "و100 حاجة كمان",
                "و303 حاجات كمان",
            ]
        );
        assert_eq!(more_changes(UiLanguage::Ar, 2), "وتغييران آخران");
        assert_eq!(more_changes(UiLanguage::Ar, 115), "و115 تغييرًا آخر");
        assert_eq!(more_changes(UiLanguage::Ar, 100), "و100 تغيير آخر");
        assert_eq!(more_changes(UiLanguage::Ar, 303), "و303 تغييرات أخرى");
        assert_eq!(more_changes(UiLanguage::En, 1), "and 1 more");
    }

    #[test]
    fn update_templates_agree_for_zero_and_hundreds() {
        fn found(lang: UiLanguage, n: &str, b: &str) -> String {
            crate::i18n::fill(lang, ut(lang, U::Found), &[("n", n), ("b", b)])
        }
        fn packs(lang: UiLanguage, n: &str) -> String {
            crate::i18n::fill(lang, ut(lang, U::PacksRefreshed), &[("n", n)])
        }
        assert_eq!(found(UiLanguage::ArEg, "100", "201"), "100\u{a0}تغيير في 201\u{a0}نسخة");
        assert_eq!(found(UiLanguage::Ar, "100", "201"), "100\u{a0}تغيير في 201\u{a0}إصدار");
        assert_eq!(found(UiLanguage::ArEg, "0", "0"), "0\u{a0}تغيير في 0\u{a0}نسخة");
        assert_eq!(packs(UiLanguage::En, "1"), "1\u{a0}audio pack was refreshed too.");
        assert_eq!(packs(UiLanguage::En, "2"), "2\u{a0}audio packs were refreshed too.");
        assert_eq!(packs(UiLanguage::ArEg, "1"), "واتحدّث كمان باك صوت واحد.");
        assert_eq!(packs(UiLanguage::ArEg, "2"), "واتحدّث كمان باكين صوت.");
        assert_eq!(packs(UiLanguage::ArEg, "5"), "واتحدّث كمان 5\u{a0}باكات صوت.");
    }
}
