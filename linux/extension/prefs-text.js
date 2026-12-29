// What the window says, Arabic then English. The same words as on Windows,
// but for what differs on Ubuntu.

// Keeps "=d" from showing as "d=" in an Arabic line.
const LTR = '‎';

const TEXT = {
    shortcuts: ['اختصاراتي', 'Shortcuts'],
    howTo: ['كيف أستعمله', 'How to use'],
    about: ['حول البرنامج', 'About'],
    otherLanguage: ['English', 'العربية'],
    edit: ['أضف اختصارًا أو عدّله', 'Add or change a shortcut'],
    name: ['الاختصار (ثم مسافة)', 'Shortcut (then Space)'],
    output: ['النص الذي يظهر', 'Text that appears'],
    insertDate: ['أدرج التاريخ', 'Insert date'],
    insertTime: ['أدرج الوقت', 'Insert time'],
    suggestions: ['اقتراحات جاهزة', 'Ready-made shortcuts'],
    add: ['أضف', 'Add'],
    addChosen: ['أضف المختار', 'Add chosen'],
    saveChange: ['احفظ التعديل', 'Save change'],
    delete: ['احذف', 'Delete'],
    clear: ['فرّغ الخانتين', 'Clear'],
    confirmDelete: ['أتحذف هذا الاختصار؟', 'Delete this shortcut?'],
    cancel: ['إلغاء', 'Cancel'],
    confirmClose: [
        'كتبت اختصارًا ولم تحفظه. أتغلق النافذة؟',
        'A shortcut you typed is not saved. Close the window?',
    ],
    closeAnyway: ['أغلق دون حفظ', 'Close without saving'],
    goBack: ['ارجع', 'Go back'],
    unreadable: [
        'تعذّرت قراءة shortcuts.txt، فلن نغيّره.',
        'shortcuts.txt cannot be read, so it is left alone.',
    ],
    changed: [
        'تغيّر الملف خارج البرنامج فأُعيد تحميله. أعد المحاولة.',
        'The file changed outside Qallap and was reloaded. Try again.',
    ],
    notSaved: ['تعذّر الحفظ.', 'Could not save.'],
    saved: ['حُفظ.', 'Saved.'],
    none: ['لا اختصارات بعد.', 'No shortcuts yet.'],
    fixWord: ['إصلاح الكلمة', 'Fix a word'],
    selection: ['النص المحدد', 'Selection'],
    shortcutsFeature: ['الاختصارات', 'Shortcuts'],
    pause: ['الإيقاف', 'Pause'],
    tryIt: ['مكان للتجربة، لا يُحفظ ما فيه', 'A place to try things; nothing here is saved'],
    tryFixWord: [
        'جرّب هنا: اكتب lvpfh ثم اضغط Shift مرتين',
        'Try here: type lvpfh, then press Shift twice',
    ],
    trySelection: [
        'جرّب هنا: اكتب lvpfh وحدّدها، ثم Ctrl + اضغط Shift مرتين',
        'Try here: type lvpfh, select it, then Ctrl + press Shift twice',
    ],
    tryShortcuts: [`جرّب هنا: اكتب ${LTR}=d ثم مسافة`, 'Try here: type =d, then Space'],
    tryPause: [
        'جرّب هنا: Ctrl + Shift + F12 للإيقاف، ثم مرة أخرى للاستئناف',
        'Try here: Ctrl + Shift + F12 to pause, and again to resume',
    ],
    general: ['عام', 'General'],
    startWithComputer: ['يبدأ مع الجهاز', 'Start with the computer'],
    startNote: [
        'إن أطفأته بدأ قلّاب موقوفًا، وتستأنفه من قائمة الأيقونة.',
        'When off, Qallap starts paused; resume it from the icon’s menu.',
    ],
    settingsUnreadable: [
        'تعذّرت قراءة settings.ini، فلن نغيّره.',
        'settings.ini cannot be read, so it is left alone.',
    ],
    version: ['الإصدار', 'Version'],
    aboutText: [
        'برنامج حر برخصة MIT، لا يتصل بأي شبكة.\nيستفيد من منطق gswitch (© 2025 arumata).',
        'Free software under the MIT licence. It uses no network.\nBuilds on logic from gswitch (© 2025 arumata).',
    ],
    contact: ['للتواصل', 'Contact'],
    copy: ['انسخ', 'Copy'],
    copied: ['نُسخ', 'Copied'],
    project: ['صفحة البرنامج في GitHub', 'Qallap on GitHub'],
    issues: ['افتح صفحة الملاحظات في GitHub', 'Open the feedback page on GitHub'],
    shareEdit: ['رسالة المشاركة، عدّلها كما تحب قبل نسخها',
        'The message for friends. Change it as you like, then copy it'],
    share: ['انسخ رسالة لمشاركة البرنامج', 'Copy a message to share Qallap'],
};

const LINES = {
    fixWord: [
        [
            'كتبت بلغة وأنت تريد الأخرى؟ اضغط Shift مرتين فتنقلب الكلمة وتتبدّل اللغة.',
            'للتراجع أعد الحركة فورًا.',
            'افعلها بعد الكتابة مباشرة: النقر والأسهم وEnter تُنسي البرنامج الكلمة.',
        ],
        [
            'Typed in the wrong language? Press Shift twice: the word is rewritten and the layout switches.',
            'To undo, do it again at once.',
            'Do it straight after typing: a click, the arrows or Enter forget the word.',
        ],
    ],
    selection: [
        [
            'حدّد النص، ثم اضغط Shift مرتين وأنت ممسك بـ Ctrl.',
            'مثال: hgsghl ugd;l يصير «السلام عليكم».',
            'في Firefox حدّد بالفأرة أو بـ Shift مع الأسهم، لا بـ Ctrl + A.',
            'في الطرفية لا يُحوَّل تحديد.',
        ],
        [
            'Select the text, then press Shift twice while holding Ctrl.',
            'Example: hgsghl ugd;l becomes السلام عليكم.',
            'In Firefox, select with the mouse or Shift + arrows, not Ctrl + A.',
            'A selection in a terminal is not converted.',
        ],
    ],
    shortcutsFeature: [
        [
            'ابدأ الاختصار دائمًا بعلامة =، فدونها لا يظهر شيء.',
            `اكتب ${LTR}=d ثم مسافة فيظهر تاريخ اليوم.`,
            'لم ترد ذلك؟ اضغط Shift مرتين فورًا فيعود ما كتبت.',
            'أضف اختصاراتك من «اختصاراتي»، و{date} و{time} تاريخ اليوم والساعة.',
        ],
        [
            'Start a shortcut with = every time: without it nothing appears.',
            'Type =d then Space, and today’s date appears.',
            'Not wanted? At once, press Shift twice, and what you typed comes back.',
            'Add your own on the Shortcuts tab; {date} and {time} are today’s date and time.',
        ],
    ],
    pause: [
        [
            'الإيقاف أو الاستئناف: Ctrl + Shift + F12 والمؤشر في مكان كتابة، أو من قائمة الأيقونة.',
            'الأيقونة: ق للعربية وQ للإنجليزية، وتبهت عند الإيقاف.',
            'لا يعمل على شاشة القفل ولا في كلمات المرور التي يعلنها البرنامج. أوقفه قبل كلمة سر في الطرفية.',
        ],
        [
            'Pause or resume: Ctrl + Shift + F12 where you can type, or from the icon’s menu.',
            'The icon shows ق for Arabic, Q for English, and is dim when paused.',
            'Not on the lock screen, nor in passwords the program declares. Pause before a password in a terminal.',
        ],
    ],
};

/** The words of one language. */
export function words(arabic) {
    const pick = pair => pair[arabic ? 0 : 1];
    return {
        say: name => pick(TEXT[name]),
        lines: name => pick(LINES[name]),
    };
}
