//! What a search text asks of a file's name: a part of the name (or a `*`/`?` pattern), and, with `ext:`, its extension.
//!
//! `ext:pdf`, `ext:.pdf`, `ext:jpg,png` and `ext:jpg;png` name extensions; the words beside it are the name part as before
//! (`rapor ext:pdf,docx`). A text may hold several `ext:` words: their extensions add up. `-ext:lnk` leaves those extensions
//! out (issue 1068: the Desktop folder without its shortcuts); it goes with `ext:` and with a name part alike. The filter of the open folder, the search
//! of the subfolders on the disk and the one in the name index all read a text through this, so the three agree. (`kind:video` is
//! turned into such a list by the app before it gets here: which extensions a kind has is the app's table.)

/// The parts of a search text (see the module).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameFilter {
    /// What is left for the name, trimmed: a substring, or a pattern when it holds `*` or `?`. Empty: every name.
    pub name: String,
    /// The extensions asked for, lower case, without the dot. Empty: any.
    pub exts: Vec<String>,
    /// The extensions left out (`-ext:` words), the same way.
    pub not_exts: Vec<String>,
    /// `re:` / `regex:` word: a regular expression the whole name is tested against (case ignored), as Everything's `regex:`
    /// and Kensaku's `re:`. `re:"a b"` holds spaces.
    pub regex: Option<String>,
    /// `content:` / `hex:` word: what the inside of a file must hold (only the subfolder search reads files).
    pub content: Option<Content>,
}

/// What a file must hold: `content:facture` (text, case ignored, UTF-8 or UTF-16), `content:re:\bTVA\d+` (a regular
/// expression on the bytes), `hex:4D5A90` or `hex:"4D 5A 90"` (bytes as they are).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Content {
    Text(String),
    Regex(String),
    Hex(Vec<u8>),
}

/// The keyword of a word that takes the rest of it as its value (`re:`, `regex:`, `content:`, `hex:`), case ignored.
fn special_head(word: &str) -> Option<(&'static str, usize)> {
    for k in ["regex:", "re:", "content:", "hex:"] {
        if word.len() > k.len() && word.get(..k.len()).is_some_and(|h| h.eq_ignore_ascii_case(k)) {
            return Some((k, k.len()));
        }
    }
    None
}

/// The words of a search text: split on spaces, but a special word's value in quotes (`re:"a b"`) stays one word.
fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let end = match special_head(rest) {
            Some((k, n)) => {
                // (content:re:"..." too)
                let n = if k == "content:" && rest[n..].get(..3).is_some_and(|h| h.eq_ignore_ascii_case("re:")) { n + 3 } else { n };
                if rest[n..].starts_with('"') {
                    rest[n + 1..].find('"').map_or(rest.len(), |i| n + 1 + i + 1)
                } else {
                    rest.find(char::is_whitespace).unwrap_or(rest.len())
                }
            }
            None => rest.find(char::is_whitespace).unwrap_or(rest.len()),
        };
        out.push(&rest[..end]);
        rest = rest[end..].trim_start();
    }
    out
}

fn unquote(v: &str) -> &str {
    let v = v.strip_prefix('"').unwrap_or(v);
    v.strip_suffix('"').unwrap_or(v)
}

/// Bytes of a `hex:` value: pairs of hex digits, spaces, `0x` and `\x` ignored. `None` for anything else or an odd count.
pub fn parse_hex(v: &str) -> Option<Vec<u8>> {
    let digits: String = v.replace("0x", "").replace("0X", "").replace("\\x", "").chars().filter(|c| !c.is_whitespace() && *c != ',' && *c != '-').collect();
    if digits.is_empty() || digits.len() % 2 != 0 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    (0..digits.len()).step_by(2).map(|i| u8::from_str_radix(&digits[i..i + 2], 16).ok()).collect()
}

/// Does `text` hold a `re:`, `regex:`, `content:` or `hex:` word? (Cheap, as [`has_ext_word`].)
pub fn has_special_word(text: &str) -> bool {
    text.split_whitespace().any(|w| special_head(w).is_some())
}

/// Does `text` ask about the inside of files (`content:`, `hex:`)? Such a search reads files: neither name index answers it.
pub fn reads_contents(text: &str) -> bool {
    text.split_whitespace().any(|w| matches!(special_head(w), Some(("content:" | "hex:", _))))
}

/// The regular expression of a `re:` word, compiled to test names (case ignored).
pub fn name_regex(pattern: &str) -> Result<regex::Regex, String> {
    regex::RegexBuilder::new(pattern).case_insensitive(true).size_limit(1 << 22).build().map_err(|e| e.to_string())
}

/// The expression that finds `c` in the bytes of a file.
pub fn content_regex(c: &Content) -> Result<regex::bytes::Regex, String> {
    let pattern = match c {
        Content::Regex(r) => r.clone(),
        Content::Hex(b) => format!("(?-u){}", b.iter().map(|x| format!("\\x{x:02X}")).collect::<String>()),
        // the text in UTF-8, or in UTF-16 (little endian: Windows' own text files, the registry's exports), case ignored
        Content::Text(t) => {
            let utf16: String = t
                .encode_utf16()
                .map(|u| {
                    let (lo, hi) = (u as u8, (u >> 8) as u8);
                    let ch = char::from(lo);
                    if hi == 0 && ch.is_ascii_alphabetic() {
                        format!("[\\x{:02X}\\x{:02X}]\\x00", ch.to_ascii_lowercase() as u8, ch.to_ascii_uppercase() as u8)
                    } else {
                        format!("\\x{lo:02X}\\x{hi:02X}")
                    }
                })
                .collect();
            format!("(?i:{})|(?-u:{utf16})", regex::escape(t))
        }
    };
    regex::bytes::RegexBuilder::new(&pattern).size_limit(1 << 22).build().map_err(|e| e.to_string())
}

/// What is wrong with the special words of `text`, said for the person (an expression that does not compile, a `hex:` that
/// is not bytes); `None` when nothing is.
pub fn problem(text: &str) -> Option<String> {
    let f = parse(text);
    if let Some(r) = &f.regex
        && let Err(e) = name_regex(r)
    {
        return Some(format!("re: {e}"));
    }
    for w in words(text) {
        if let Some(("hex:", n)) = special_head(w)
            && parse_hex(unquote(&w[n..])).is_none()
        {
            return Some(format!("hex: {}", unquote(&w[n..])));
        }
    }
    if let Some(c) = &f.content
        && let Err(e) = content_regex(c)
    {
        return Some(format!("content: {e}"));
    }
    None
}

/// Does `text` hold an `ext:` word? (The cheap question, asked before [`parse`] where every name of a folder is tested.)
pub fn has_ext_word(text: &str) -> bool {
    text.split_whitespace().any(|w| ext_list(w).is_some())
}

/// The list of an `ext:` word and whether it leaves them out (`-ext:`); `None` for any other word, and for `ext:` with nothing
/// after it: that is a name being typed.
fn ext_list(word: &str) -> Option<(bool, &str)> {
    let (out, word) = match word.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, word),
    };
    let head = word.get(..4)?;
    let rest = &word[4..];
    (head.eq_ignore_ascii_case("ext:") && !rest.trim_matches(['.', ',', ';', '=']).is_empty()).then_some((out, rest))
}

pub fn parse(text: &str) -> NameFilter {
    let (mut exts, mut not_exts): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let mut name: Vec<&str> = Vec::new();
    let (mut regex, mut content) = (None, None);
    for word in words(text) {
        if let Some((k, n)) = special_head(word) {
            let v = &word[n..];
            match k {
                "content:" => {
                    content = Some(match v.get(..3).filter(|h| h.eq_ignore_ascii_case("re:")) {
                        Some(_) if v.len() > 3 => Content::Regex(unquote(&v[3..]).to_string()),
                        _ => Content::Text(unquote(v).to_string()),
                    })
                }
                // (a hex: that is not bytes is said by `problem`; it asks for nothing here)
                "hex:" => {
                    if let Some(b) = parse_hex(unquote(v)) {
                        content = Some(Content::Hex(b));
                    }
                }
                _ => regex = Some(unquote(v).to_string()),
            }
            continue;
        }
        match ext_list(word) {
            Some((out, list)) => {
                let exts = if out { &mut not_exts } else { &mut exts };
                // ("ext:=pdf" too: Windows' own search writes its filters with "=")
                for e in list.trim_start_matches('=').split([',', ';']) {
                    use unicode_normalization::UnicodeNormalization as _;
                    let e: String = e.trim().trim_start_matches(['*', '.']).nfc().flat_map(char::to_lowercase).collect();
                    if !e.is_empty() && !exts.contains(&e) {
                        exts.push(e);
                    }
                }
            }
            None => name.push(word),
        }
    }
    NameFilter { name: name.join(" "), exts, not_exts, regex, content }
}

impl NameFilter {
    /// Is the extension of `name` one of those asked for (any, when none was)? A name with no extension, and one that is only an
    /// extension (`.gitignore`), has none.
    /// And not one of those left out.
    pub fn ext_ok(&self, name: &str) -> bool {
        if self.exts.is_empty() && self.not_exts.is_empty() {
            return true;
        }
        let ext = match name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() => ext,
            // no extension: not one asked for, and not one left out
            _ => return self.exts.is_empty(),
        };
        let lower = (!ext.is_ascii()).then(|| {
            use unicode_normalization::UnicodeNormalization as _;
            ext.nfc().flat_map(char::to_lowercase).collect::<String>()
        });
        // (an ASCII extension, nearly every one, is compared as it is, with nothing made for it: this runs for every name in the list)
        let one_of = |list: &[String]| match &lower {
            None => list.iter().any(|e| e.eq_ignore_ascii_case(ext)),
            Some(l) => list.iter().any(|e| e == l),
        };
        !one_of(&self.not_exts) && (self.exts.is_empty() || one_of(&self.exts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ext_words_are_taken_out_of_the_text() {
        assert_eq!(parse("rapor ext:pdf"), NameFilter { name: "rapor".into(), exts: vec!["pdf".into()], not_exts: vec![], ..Default::default() });
        assert_eq!(parse("ext:.JPG,png;*.gif  yaz tatili"), NameFilter { name: "yaz tatili".into(), exts: vec!["jpg".into(), "png".into(), "gif".into()], not_exts: vec![], ..Default::default() });
        assert_eq!(parse("EXT:=mp4 ext:mov ext:mp4").exts, ["mp4", "mov"], "several words add up, each extension once");
        // nothing to take out
        assert_eq!(parse("  my text.txt "), NameFilter { name: "my text.txt".into(), exts: vec![], not_exts: vec![], ..Default::default() });
        assert_eq!(parse("ext:"), NameFilter { name: "ext:".into(), exts: vec![], not_exts: vec![], ..Default::default() }, "still being typed: a name");
        assert_eq!(parse("next:pdf").exts, Vec::<String>::new());
        assert!(has_ext_word("a ext:pdf") && !has_ext_word("a.ext b") && !has_ext_word("ext:") && !has_ext_word("ext:."));
    }

    #[test]
    fn the_extension_of_a_name_is_compared_without_case() {
        let f = parse("ext:pdf,jpeg");
        assert!(f.ext_ok("Rapor.PDF") && f.ext_ok("a.b.Jpeg"));
        assert!(!f.ext_ok("rapor.pdf.txt") && !f.ext_ok("pdf") && !f.ext_ok(".pdf") && !f.ext_ok("rapor.pd"));
        assert!(parse("rapor").ext_ok("anything"), "no extension asked for: any");
        let tr = parse("ext:İŞ");
        assert!(tr.ext_ok("a.i̇ş"));
    }

    /// Issue 1068: `-ext:lnk` shows the Desktop without its shortcuts.
    #[test]
    fn a_minus_ext_word_leaves_those_extensions_out() {
        let f = parse("-ext:lnk,url");
        assert_eq!(f, NameFilter { name: String::new(), exts: vec![], not_exts: vec!["lnk".into(), "url".into()], ..Default::default() });
        assert!(has_ext_word("-ext:lnk") && !has_ext_word("-ext:") && !has_ext_word("-lnk"));
        assert!(!f.ext_ok("Chrome.LNK") && !f.ext_ok("site.url"));
        assert!(f.ext_ok("rapor.pdf") && f.ext_ok("README") && f.ext_ok(".lnk"), "anything else stays, a name with no extension too");
        // with a list asked for and a name part
        let g = parse("rapor ext:pdf,docx -ext:docx");
        assert_eq!(g.name, "rapor");
        assert!(g.ext_ok("a.pdf") && !g.ext_ok("a.docx") && !g.ext_ok("a.txt"));
    }

    #[test]
    fn special_words_regex_content_hex() {
        let f = parse(r#"re:^IMG_\d{8} ext:jpg"#);
        assert_eq!(f.regex.as_deref(), Some(r"^IMG_\d{8}"));
        assert_eq!(f.exts, ["jpg"]);
        assert_eq!(f.name, "");
        assert_eq!(parse(r#"re:"a b" rapor"#).regex.as_deref(), Some("a b"));
        assert_eq!(parse(r#"rapor content:"facture 2024""#), NameFilter { name: "rapor".into(), content: Some(Content::Text("facture 2024".into())), ..Default::default() });
        assert_eq!(parse(r#"content:re:"TVA\s+\d""#).content, Some(Content::Regex(r"TVA\s+\d".into())));
        assert_eq!(parse("hex:4D5A90").content, Some(Content::Hex(vec![0x4D, 0x5A, 0x90])));
        assert_eq!(parse(r#"hex:"4d 5a 0x90""#).content, Some(Content::Hex(vec![0x4D, 0x5A, 0x90])));
        assert_eq!(parse("re:").name, "re:", "still being typed");
        assert!(has_special_word("a re:x") && !has_special_word("pre:x") && reads_contents("hex:00") && !reads_contents("re:x"));
        assert!(problem("re:(").is_some() && problem("hex:4D5").is_some() && problem("re:a+ content:x hex:00").is_none());
        let r = name_regex(r"^img_\d+\.JPG$").unwrap();
        assert!(r.is_match("IMG_2024.jpg") && !r.is_match("xIMG_2024.jpg"));
    }

    #[test]
    fn content_text_is_found_in_utf8_and_utf16() {
        let r = content_regex(&Content::Text("Facture".into())).unwrap();
        assert!(r.is_match(b"une FACTURE ici"));
        let utf16: Vec<u8> = "la facture".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        assert!(r.is_match(&utf16));
        assert!(!r.is_match(b"fact ure"));
        let h = content_regex(&Content::Hex(vec![0x4D, 0x5A, 0x00])).unwrap();
        assert!(h.is_match(b"..MZ\x00..") && !h.is_match(b"MZ"));
    }
}
