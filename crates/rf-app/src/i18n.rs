//! UI language. English is the source: the English text is the key, `t!("New folder")`, and every other language, Turkish
//! included, comes from `locales/<code>.json` (embedded at build time, see build.rs). The texts were written in Turkish until 1.4.
//!
//! `t!("New folder")` returns the string for the active language. Everything is looked up at render time (nothing is cached at
//! startup), so switching the language only needs a window refresh. Strings produced on worker threads (e.g. date-group labels in
//! a finished listing) are translated again where they are drawn, via [`td`].
//!
//! A locale file maps ids to text: the id of a key is its FNV-1a 32 hash in hex (`locales/_source.json` lists every key with its
//! id; `scripts/i18n_check.py` checks files). A missing text falls back to English. A word with two meanings carries its context
//! before a U+0004 ("weather\u{4}Clear"), which English does not show.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{LazyLock, OnceLock};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

/// The language setting. `Other(i)` is `LOCALES[i]`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    /// Follow the Windows UI language.
    #[default]
    System,
    Tr,
    En,
    Other(u16),
}

impl Lang {
    /// "system", "tr", "en" (kept as they were stored before), or a locale code ("de-DE").
    pub fn code(self) -> &'static str {
        match self {
            Lang::System => "system",
            Lang::Tr => "tr",
            Lang::En => "en",
            Lang::Other(i) => LOCALES.get(i as usize).map_or("en", |l| l.0),
        }
    }

    pub fn from_code(code: &str) -> Lang {
        match code {
            "system" => Lang::System,
            "tr" | "tr-TR" => Lang::Tr,
            "en" | "en-US" => Lang::En,
            c => LOCALES.iter().position(|l| l.0.eq_ignore_ascii_case(c)).map_or(Lang::System, |i| Lang::Other(i as u16)),
        }
    }

    /// `System` resolved to a concrete language.
    pub fn resolve(self) -> Lang {
        match self {
            Lang::System => system_lang(),
            other => other,
        }
    }

    /// The language's own name for itself ("Deutsch", "日本語").
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::System => "",
            Lang::Tr => "Türkçe",
            Lang::En => "English",
            Lang::Other(_) => {
                let code = self.code();
                NATIVE.iter().find(|n| n.0 == code).map_or(code, |n| n.1)
            }
        }
    }

    /// Every language offered: English, Turkish, then the locale files, by name. Right-to-left
    /// languages are left out until GPUI lays text out right to left (they draw reversed now).
    pub fn all() -> Vec<Lang> {
        let mut v = vec![Lang::En, Lang::Tr];
        let mut others: Vec<Lang> = (0..LOCALES.len() as u16).map(Lang::Other).filter(|l| !l.is_rtl()).collect();
        others.sort_by_key(|l| l.native_name().to_lowercase());
        v.extend(others);
        v
    }
}

impl Lang {
    fn is_rtl(self) -> bool {
        RTL.contains(&self.code())
    }
}

/// Written right to left; translated, but not offered yet (see [`Lang::all`]).
const RTL: &[&str] = &["ar", "he-IL", "fa-IR"];

impl Serialize for Lang {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Lang {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Lang::from_code(&String::deserialize(d)?))
    }
}

/// Names in their own language, for every locale Files ships (shown when a file exists).
const NATIVE: &[(&str, &str)] = &[
    ("af", "Afrikaans"),
    ("ar", "العربية"),
    ("be-BY", "Беларуская"),
    ("bg", "Български"),
    ("ca", "Català"),
    ("cs-CZ", "Čeština"),
    ("da", "Dansk"),
    ("de-DE", "Deutsch"),
    ("el", "Ελληνικά"),
    ("en-GB", "English (United Kingdom)"),
    ("es-419", "Español (Latinoamérica)"),
    ("es-ES", "Español (España)"),
    ("fa-IR", "فارسی"),
    ("fi-FI", "Suomi"),
    ("fil-PH", "Filipino"),
    ("fr-FR", "Français"),
    ("he-IL", "עברית"),
    ("hi-IN", "हिन्दी"),
    ("hr-HR", "Hrvatski"),
    ("hu-HU", "Magyar"),
    ("hy-AM", "Հայերեն"),
    ("id-ID", "Bahasa Indonesia"),
    ("it-IT", "Italiano"),
    ("ja-JP", "日本語"),
    ("ka", "ქართული"),
    ("km-KH", "ខ្មែរ"),
    ("ko-KR", "한국어"),
    ("lt-LT", "Lietuvių"),
    ("lv-LV", "Latviešu"),
    ("ms-MY", "Bahasa Melayu"),
    ("nb-NO", "Norsk bokmål"),
    ("nl-NL", "Nederlands"),
    ("pl-PL", "Polski"),
    ("pt-BR", "Português (Brasil)"),
    ("pt-PT", "Português (Portugal)"),
    ("ro-RO", "Română"),
    ("ru-RU", "Русский"),
    ("sk-SK", "Slovenčina"),
    ("sq-AL", "Shqip"),
    ("sr-Cyrl", "Српски"),
    ("sv-SE", "Svenska"),
    ("ta", "தமிழ்"),
    ("th-TH", "ไทย"),
    ("uk-UA", "Українська"),
    ("vi", "Tiếng Việt"),
    ("zh-Hans", "简体中文"),
    ("zh-Hant", "繁體中文"),
];

/// Picks the translation for a Windows language tag ("de-AT", "zh-TW", "sr-Cyrl-RS").
fn match_tag(tag: &str) -> Lang {
    let tag = tag.trim();
    let lower = tag.to_ascii_lowercase();
    let lang = lower.split('-').next().unwrap_or("");
    match lang {
        "tr" => return Lang::Tr,
        "en" if lower != "en-gb" => return Lang::En,
        // right to left: English until GPUI can draw it
        "ar" | "he" | "iw" | "fa" => return Lang::En,
        _ => {}
    }
    let pick = |code: &str| LOCALES.iter().position(|l| l.0.eq_ignore_ascii_case(code)).map(|i| Lang::Other(i as u16));
    // exact tag first ("pt-BR", "en-GB", "es-ES")
    if let Some(l) = pick(tag) {
        return l;
    }
    let special = match lang {
        "zh" => Some(if ["-tw", "-hk", "-mo", "-hant"].iter().any(|s| lower.contains(s)) { "zh-Hant" } else { "zh-Hans" }),
        "sr" => Some("sr-Cyrl"),
        "no" | "nb" | "nn" => Some("nb-NO"),
        "es" => Some(if lower == "es-es" { "es-ES" } else { "es-419" }),
        "pt" => Some(if lower == "pt-br" { "pt-BR" } else { "pt-PT" }),
        "en" => Some("en-GB"),
        _ => None,
    };
    if let Some(l) = special.and_then(pick) {
        return l;
    }
    // same language, any region ("de-AT" → "de-DE")
    LOCALES
        .iter()
        .position(|l| l.0.split('-').next().is_some_and(|x| x.eq_ignore_ascii_case(lang)))
        .map_or(Lang::En, |i| Lang::Other(i as u16))
}

/// The Windows UI language's best translation (English when there is none).
fn system_lang() -> Lang {
    use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
    let mut buf = [0u16; 85];
    let n = unsafe { LCIDToLocaleName(GetUserDefaultUILanguage() as u32, Some(&mut buf), 0) };
    if n <= 1 {
        return Lang::En;
    }
    match_tag(&String::from_utf16_lossy(&buf[..n as usize - 1]))
}

// 0 = Tr, 1 = En, 2 + i = LOCALES[i] (resolved; never System). English until `set` is called.
static ACTIVE: AtomicU16 = AtomicU16::new(1);

// IN A TEST BUILD the language a test sets is its own thread's (every test runs on a thread of its own): one test goes through all
// the languages and loads every locale file, which takes long enough that tests comparing texts on other threads failed now and
// then in a full run (two different ones in two runs on 2026-11-14, each fine alone). A thread that set nothing reads the
// process's value, which no test changes, so it stays English. (The number-format words in rf-core are still one value for the
// process.)
#[cfg(test)]
thread_local! {
    static TEST_ACTIVE: std::cell::Cell<Option<u16>> = const { std::cell::Cell::new(None) };
}

/// Sets the UI language (resolving `System`) and the number-format words in rf-core.
pub fn set(lang: Lang) {
    // the shared crates' own texts (errors of file operations and archives) go through the same translations (issue 1225)
    rf_core::tr::set_translator(t);
    rf_win::tr::set_translator(t);
    rf_archive::tr::set_translator(t);
    let l = lang.resolve();
    let code = match l {
        Lang::Tr | Lang::System => 0,
        Lang::En => 1,
        Lang::Other(i) => 2 + i,
    };
    #[cfg(test)]
    TEST_ACTIVE.set(Some(code));
    #[cfg(not(test))]
    ACTIVE.store(code, Ordering::Relaxed);
    rf_core::format::set_english(l != Lang::Tr);
    rf_core::format::set_relative_words(relative_words);
    // (the size names of the language, where it has its own: issue 283, "МБ instead of MB" in Russian)
    rf_core::format::set_units(match l {
        Lang::Other(_) => rf_core::format::units_for(l.code()),
        _ => None,
    });
}

/// The words of the relative times ("5 minutes ago") in the active language, for `rf-core` (which has no table of its own).
///
/// "Just now" is the Start panel's own text. The three counted ones are templates ("{n} min ago", "vor {n} Min.", "3 分钟前"),
/// because the place of the number differs: Turkish puts it first ("5 dakika önce"), German and Chinese do not. A language
/// that has not translated them falls back to English, as every other missing text does.
fn relative_words(kind: rf_core::format::Relative) -> &'static str {
    use rf_core::format::Relative;
    match kind {
        Relative::Now => t("Just now"),
        Relative::Minute => lookup("@ago_minute").unwrap_or("{n} min ago"),
        Relative::Hour => lookup("@ago_hour").unwrap_or("{n} h ago"),
        Relative::Day => lookup("@ago_day").unwrap_or("{n} d ago"),
    }
}

/// The active (resolved) language.
pub fn active() -> Lang {
    #[cfg(test)]
    let code = TEST_ACTIVE.get().unwrap_or_else(|| ACTIVE.load(Ordering::Relaxed));
    #[cfg(not(test))]
    let code = ACTIVE.load(Ordering::Relaxed);
    match code {
        0 => Lang::Tr,
        1 => Lang::En,
        n => Lang::Other(n - 2),
    }
}

pub fn is_tr() -> bool {
    active() == Lang::Tr
}

/// The Turkish translation: a locale file like the others, kept out of `LOCALES` because Turkish has its own [`Lang::Tr`].
static TR_JSON: &str = include_str!("../locales/tr.json");

fn parse(code: &str, json: &str) -> HashMap<u32, &'static str> {
    let raw: HashMap<String, String> = serde_json::from_str(json).unwrap_or_else(|e| {
        log::warn!("i18n: {code} unreadable: {e}");
        HashMap::new()
    });
    raw.into_iter()
        .filter_map(|(k, v)| Some((u32::from_str_radix(&k, 16).ok()?, &*Box::leak(v.into_boxed_str()))))
        .collect()
}

/// Parsed locale files, each on first use. Texts are leaked once (a few thousand per language).
static TABLES: LazyLock<Vec<OnceLock<HashMap<u32, &'static str>>>> = LazyLock::new(|| LOCALES.iter().map(|_| OnceLock::new()).collect());
static TR: LazyLock<HashMap<u32, &'static str>> = LazyLock::new(|| parse("tr", TR_JSON));

fn table(i: u16) -> Option<&'static HashMap<u32, &'static str>> {
    let cell = TABLES.get(i as usize)?;
    Some(cell.get_or_init(|| parse(LOCALES[i as usize].0, LOCALES[i as usize].1)))
}

/// The table of the active language; none for English, the source.
fn active_table() -> Option<&'static HashMap<u32, &'static str>> {
    match active() {
        Lang::En | Lang::System => None,
        Lang::Tr => Some(&TR),
        Lang::Other(i) => table(i),
    }
}

/// What English shows of a key: a word with two meanings carries its context first, "weather\u{4}Clear".
fn english(key: &str) -> &str {
    key.rsplit_once('\u{4}').map_or(key, |(_, s)| s)
}

/// The key a text stands for: the text itself when it is one, else the key of a text written in Turkish (the language texts were
/// written in until 1.4: they are still in settings people saved, such as the names of their tags, and may come back from a lower
/// crate's message).
fn known(s: &str) -> Option<&'static str> {
    static KNOWN: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
        let mut m: HashMap<&'static str, &'static str> = crate::i18n_en::EN.iter().map(|k| (*k, *k)).collect();
        for key in crate::i18n_en::EN {
            if let Some(tr) = TR.get(&key_id(key)) {
                m.entry(*tr).or_insert(key);
            }
        }
        m
    });
    KNOWN.get(s).copied()
}

/// The English words of a text shown in the active language (a setting's name in Spanish: its English name), for a search that
/// finds things by the names people read in English issues, notes and changelogs (issue 381). `None` for English itself and for a
/// text no table has. A table per language from shown text to English, made once.
pub fn english_of(shown: &str) -> Option<&'static str> {
    static MAPS: LazyLock<parking_lot::Mutex<HashMap<u16, &'static HashMap<&'static str, &'static str>>>> =
        LazyLock::new(|| parking_lot::Mutex::new(HashMap::new()));
    let lang = match active() {
        Lang::En | Lang::System => return None,
        Lang::Tr => u16::MAX,
        Lang::Other(i) => i,
    };
    let map = *MAPS.lock().entry(lang).or_insert_with(|| {
        let mut m: HashMap<&'static str, &'static str> = HashMap::with_capacity(crate::i18n_en::EN.len());
        for key in crate::i18n_en::EN {
            let en = english(key);
            m.entry(lookup(key).unwrap_or(en)).or_insert(en);
        }
        Box::leak(Box::new(m))
    });
    map.get(shown).copied().filter(|en| *en != shown)
}

/// The id of a key: FNV-1a 32 over its UTF-8 bytes (same as the tools in scripts/).
pub fn key_id(key: &str) -> u32 {
    key.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// `key` in the active language other than English (None when English, or when the language lacks it).
fn lookup(key: &str) -> Option<&'static str> {
    active_table().and_then(|t| t.get(&key_id(key)).copied())
}

/// Runs a test's body in Turkish on this thread only (the number formats of rf-core, which are one value for the process, are
/// left alone): for the tests that check the words of a text.
#[cfg(test)]
pub(crate) fn in_turkish(body: impl FnOnce()) {
    let before = TEST_ACTIVE.get();
    TEST_ACTIVE.set(Some(0));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    TEST_ACTIVE.set(before);
    if let Err(e) = r {
        std::panic::resume_unwind(e);
    }
}

/// A key's Turkish whatever the active language: for the tests of the models that are given their words.
#[cfg(test)]
pub fn turkish(key: &'static str) -> &'static str {
    TR.get(&key_id(key)).copied().unwrap_or_else(|| english(key))
}

/// Translates an English literal. A missing translation shows the English.
pub fn t(key: &'static str) -> &'static str {
    lookup(key).unwrap_or_else(|| english(key))
}

/// [`t`] for a tooltip with its key at the end ("Undo  (Ctrl+Z)"): a language that has no entry for the whole text gets the
/// words translated on their own and the key as it is (issue 415: Undo and Redo's buttons were untranslated in Polish).
pub fn t_tip(key: &'static str) -> String {
    if let Some(s) = lookup(key) {
        return s.to_string();
    }
    match key.split_once("  (") {
        Some((words, shortcut)) => format!("{}  ({shortcut}", t(words)),
        None => t(key).to_string(),
    }
}

/// A text that ends with a code in brackets, "<text> (code <number>)": the text and the number.
fn coded(s: &str) -> Option<(&str, &str)> {
    let (head, code) = s.strip_suffix(')')?.rsplit_once(" (code ")?;
    (!head.is_empty() && !code.is_empty() && code.chars().all(|c| c.is_ascii_digit() || c == '-')).then_some((head, code))
}

/// Translates a dynamic string that may be a known text (error messages from the lower crates, group labels, built-in tag
/// names...), or one written in Turkish before 1.4. `"Folder not found: C:\x"` is handled by translating each part around
/// `": "`. Unknown strings are returned unchanged.
pub fn td(s: &str) -> String {
    if let Some(k) = known(s) {
        return t(k).to_string();
    }
    // "<text> (code 87)": a text with a system code after it. The number makes the whole text one nobody listed, so it was shown
    // untranslated in every language (issue 23, with a picture: a listing error and its code).
    if let Some((head, code)) = coded(s) {
        return format!("{} ({} {code})", known(head).map_or(head, |k| t(k)), t("code"));
    }
    // "<what>: <why>", each part on its own: an FTP error is "InternetConnect: timed out", whose first part is a name and whose
    // second is listed (issue 376: the reason stayed untranslated)
    if s.contains(": ") {
        let parts: Vec<&str> = s.split(": ").collect();
        if parts.iter().any(|p| known(p).is_some()) {
            return parts.iter().map(|p| known(p).map_or(*p, |k| t(k))).collect::<Vec<_>>().join(": ");
        }
    }
    s.to_string()
}

/// Percentage in the UI language's order: English "53%", Turkish "%53", French "53 %".
pub fn pct(v: f32) -> String {
    let v = format!("{v:.0}");
    lookup("@percent").unwrap_or("{v}%").replace("{v}", &v)
}

fn counted(n: usize, one: &str, other: &str, en_one: &str, en_other: &str) -> String {
    let fallback = if n == 1 { en_one } else { en_other };
    lookup(if n == 1 { one } else { other }).unwrap_or(fallback).replace("{n}", &n.to_string())
}

/// "1 item" / "5 items" (En), "1 öğe" / "5 öğe" (Tr).
pub fn items(n: usize) -> String {
    counted(n, "@items_one", "@items_other", "{n} item", "{n} items")
}

/// "3 items selected".
pub fn items_selected(n: usize) -> String {
    counted(n, "@selected_one", "@selected_other", "{n} item selected", "{n} items selected")
}

#[macro_export]
macro_rules! t {
    ($s:literal) => {
        $crate::i18n::t($s)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_unique_and_nonempty() {
        let mut seen = std::collections::HashSet::new();
        for key in crate::i18n_en::EN {
            assert!(seen.insert(key_id(key)), "two keys share the id of {key:?}");
            assert!(!english(key).is_empty(), "empty text {key:?}");
        }
    }

    #[test]
    fn ids_match_the_tools() {
        // python: fnv1a32("Text to find") in scripts
        assert_eq!(format!("{:08x}", key_id("Aranacak metin")), "29b4f21c");
        assert_eq!(format!("{:08x}", key_id("Text to find")), python_fnv("Text to find"));
    }

    /// The same FNV-1a 32 as scripts/i18n_source.py, written out again so the test does not only compare the function with itself.
    fn python_fnv(s: &str) -> String {
        let mut h: u64 = 0x811C9DC5;
        for b in s.as_bytes() {
            h = ((h ^ *b as u64) * 0x01000193) & 0xFFFF_FFFF;
        }
        format!("{h:08x}")
    }

    #[test]
    fn codes_round_trip_and_windows_tags_match() {
        assert_eq!(Lang::from_code("tr"), Lang::Tr);
        assert_eq!(Lang::from_code("en"), Lang::En);
        assert_eq!(Lang::from_code("system"), Lang::System);
        assert_eq!(Lang::from_code("xx-YY"), Lang::System);
        assert_eq!(match_tag("tr-TR"), Lang::Tr);
        assert_eq!(match_tag("en-US"), Lang::En);
        for l in Lang::all() {
            assert_eq!(Lang::from_code(l.code()), l);
            assert!(!l.native_name().is_empty());
            assert!(!l.is_rtl());
        }
        assert_eq!(match_tag("ar-SA"), Lang::En);
        if let Some(i) = LOCALES.iter().position(|l| l.0 == "de-DE") {
            assert_eq!(match_tag("de-AT"), Lang::Other(i as u16));
        }
        if let Some(i) = LOCALES.iter().position(|l| l.0 == "zh-Hant") {
            assert_eq!(match_tag("zh-TW"), Lang::Other(i as u16));
        }
        if let Some(i) = LOCALES.iter().position(|l| l.0 == "es-419") {
            assert_eq!(match_tag("es-MX"), Lang::Other(i as u16));
        }
        assert!(LOCALES.iter().all(|l| l.0 != "tr"), "Turkish has its own Lang::Tr");
    }

    #[test]
    fn english_is_the_source_and_turkish_a_translation() {
        // One test mutates the language; keep everything in it.
        set(Lang::En);
        for key in crate::i18n_en::EN {
            assert_eq!(t(key), english(key));
        }
        assert_eq!(t("weather\u{4}Clear"), "Clear", "the context is not shown");
        assert_eq!(items(1), "1 item");
        assert_eq!(items(3), "3 items");
        assert_eq!(items_selected(2), "2 items selected");
        assert_eq!(pct(53.), "53%");
        assert_eq!(td("Folder not found: C:/x"), "Folder not found: C:/x");
        // a text written in Turkish before 1.4 (a saved tag's name, an old message) still finds its key
        assert_eq!(td("Yeni klasör"), "New folder");
        assert_eq!(td("Klasör bulunamadı: C:/x"), "Folder not found: C:/x");
        assert_eq!(td("Listing error (code 87)"), "Listing error (code 87)");
        // issue 376: every part of "<step>: <reason>" (FTP's errors), a name that is not listed kept as it is
        assert_eq!(td("InternetConnect: timed out"), "InternetConnect: timed out");
        assert_eq!(td("an unlisted text (code 3)"), "an unlisted text (code 3)", "a text nobody listed keeps its words");
        assert_eq!(td("report (code none).txt"), "report (code none).txt", "a file's name that only looks like it is left alone");
        assert_eq!(coded("Listing error (code 87)"), Some(("Listing error", "87")));
        assert_eq!(coded("(code 87)"), None);
        assert_eq!(coded("Listing error (code )"), None);
        assert_eq!(rf_core::format::size(1536), "1.50 KB");
        assert_eq!(relative_words(rf_core::format::Relative::Now), "Just now");
        assert_eq!(relative_words(rf_core::format::Relative::Minute), "{n} min ago");
        assert_eq!(relative_words(rf_core::format::Relative::Day), "{n} d ago");
        assert_eq!(english_of("New folder"), None);

        set(Lang::Tr);
        assert_eq!(t("New folder"), "Yeni klasör");
        assert_eq!(t("weather\u{4}Clear"), "Açık");
        assert_eq!(t("Clear"), "Temizle", "the other meaning keeps its own word");
        assert_eq!(items(1), "1 öğe");
        assert_eq!(pct(53.), "%53");
        assert_eq!(td("Listing error (code 87)"), "Listeleme hatası (kod 87)");
        assert_eq!(td("FTP connection: timed out"), "FTP bağlantısı: zaman aşımı");
        assert_eq!(td("an unlisted text (code 3)"), "an unlisted text (kod 3)");
        assert_eq!(english_of("Yeni klasör"), Some("New folder"));
        assert_eq!(english_of("bambaşka bir metin"), None);
        assert_eq!(rf_core::format::size(1536), "1,50 KB");
        assert_eq!(relative_words(rf_core::format::Relative::Now), "Az önce");
        assert_eq!(relative_words(rf_core::format::Relative::Minute), "{n} dakika önce");

        // every locale file: readable, and a missing text falls back to English
        for i in 0..LOCALES.len() as u16 {
            set(Lang::Other(i));
            assert!(!table(i).unwrap().is_empty(), "{} is empty or unreadable", LOCALES[i as usize].0);
            assert!(!t("New folder").is_empty());
            assert!(items(5).contains('5'));
            // issue 381: a shown name leads to its English one (the settings search)
            let shown = t("New folder");
            assert!(shown == "New folder" || english_of(shown) == Some("New folder"), "{}: {shown}", LOCALES[i as usize].0);
            // every locale has the three counted relative times, and the number is in them
            for kind in [rf_core::format::Relative::Minute, rf_core::format::Relative::Hour, rf_core::format::Relative::Day] {
                let words = relative_words(kind);
                assert!(words.contains("{n}"), "{}: {words:?} has no number", LOCALES[i as usize].0);
            }
        }
        if let Some(i) = LOCALES.iter().position(|l| l.0 == "zh-Hans") {
            set(Lang::Other(i as u16));
            assert_eq!(relative_words(rf_core::format::Relative::Minute), "{n} 分钟前");
            assert_eq!(relative_words(rf_core::format::Relative::Hour), "{n} 小时前");
            assert_eq!(relative_words(rf_core::format::Relative::Day), "{n} 天前");
        }
        if let Some(i) = LOCALES.iter().position(|l| l.0 == "fr-FR") {
            set(Lang::Other(i as u16));
            assert_eq!(t("New folder"), "Nouveau dossier");
            assert_eq!(td("Yeni klasör"), "Nouveau dossier", "a Turkish text saved before 1.4 is translated too");
        }
        set(Lang::En);
    }
}
