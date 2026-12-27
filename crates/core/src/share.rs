//! What both systems hand out: the address to write to, and a message for
//! friends.

/// The message to send friends, ready to paste into any chat.
pub fn message(arabic: bool) -> String {
    let version = env!("CARGO_PKG_VERSION");
    let repository = env!("CARGO_PKG_REPOSITORY");
    let download = format!("{repository}/releases/download/v{version}/qallap-{version}");
    let windows = format!("{download}-setup.exe");
    let ubuntu = format!("{download}-gnome.zip");
    let how = format!("{repository}#readme");
    let lines: &[&str] = if arabic {
        &[
            "السلام عليكم 🌿",
            "أنصحك تجرّب برنامج «قلّاب» 😄",
            "يصحّح لك الكتابة باللغة الخطأ: كتبتَ بالعربية والمفاتيح على الإنجليزية؟ \
             اضغط Shift مرتين، فتصير الكتابة صحيحة ✨",
            "مجاني ورائع جدًا!",
            "",
            "حمّله على ويندوز:",
            &windows,
            "",
            "أو على لينكس (أوبونتو 26.04):",
            &ubuntu,
            "وطريقة تثبيته هنا:",
            &how,
            "",
            "وإن حذّرك ويندوز فلأنه نسخة تجريبية غير موقّعة بعد 🙂",
        ]
    } else {
        &[
            "Hi there 🌿",
            "You should try Qallap 😄",
            "It fixes typing in the wrong language: typed Arabic with the keyboard on \
             English? Tap Shift twice and it comes out right ✨",
            "It's free, and really good!",
            "",
            "Get it for Windows:",
            &windows,
            "",
            "Or for Linux (Ubuntu 26.04):",
            &ubuntu,
            "How to install it:",
            &how,
            "",
            "If Windows warns you, it's because this beta isn't signed yet 🙂",
        ]
    };
    lines.join("\r\n")
}

/// Where to write to about the program.
pub const MAIL: &str = "qallap.app@gmail.com";
