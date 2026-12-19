//! Regular expressions made from a file name, for the "Regex pattern" card: from the name itself to its general shape.
//!
//! `IMG_20240512_1430.jpg` gives, from the narrowest to the widest:
//! * exact: `^IMG_20240512_1430\.jpg$`
//! * same shape: `^IMG_\d{8}_\d{4}\.jpg$` (the numbers become as many digits)
//! * same start: `^IMG_.*\.jpg$` (what comes before the first number, then anything, the same extension)
//! * generic: `^\p{L}+_\d+_\d+\.jpg$` (letters and numbers of any length, the separators kept)
//!
//! The extension is kept as it is in every one: a pattern of names is nearly always one of a kind of file.

/// One suggestion: what it keeps of the name (an English text of the interface) and the expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub label: &'static str,
    pub regex: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Run {
    Digits,
    Letters,
    Other,
}

fn kind(c: char) -> Run {
    if c.is_ascii_digit() {
        Run::Digits
    } else if c.is_alphabetic() {
        Run::Letters
    } else {
        Run::Other
    }
}

/// The runs of a text: digits, letters, anything else (each other character a run of its own).
fn runs(s: &str) -> Vec<(Run, &str)> {
    let mut out: Vec<(Run, &str)> = Vec::new();
    let mut start = 0;
    let mut last: Option<Run> = None;
    for (i, c) in s.char_indices() {
        let k = kind(c);
        if let Some(l) = last
            && (l != k || k == Run::Other)
        {
            out.push((l, &s[start..i]));
            start = i;
        }
        last = Some(k);
    }
    if let Some(l) = last {
        out.push((l, &s[start..]));
    }
    out
}

/// The name without its extension, and the extension with its dot ("" when it has none; `.gitignore` has none).
fn split_ext(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => (&name[..i], &name[i..]),
        _ => (name, ""),
    }
}

/// The suggestions for `name`, narrowest first, each different from those before it. Empty for an empty name.
pub fn suggest(name: &str) -> Vec<Suggestion> {
    let name = name.trim();
    if name.is_empty() {
        return Vec::new();
    }
    let (stem, ext) = split_ext(name);
    let ext_re = regex::escape(ext);
    let parts = runs(stem);
    let shape: String = parts
        .iter()
        .map(|(k, s)| match k {
            Run::Digits => format!("\\d{{{}}}", s.len()),
            _ => regex::escape(s),
        })
        .collect();
    let generic: String = parts
        .iter()
        .map(|(k, s)| match k {
            Run::Digits => "\\d+".to_string(),
            Run::Letters => "\\p{L}+".to_string(),
            Run::Other => regex::escape(s),
        })
        .collect();
    let head: String = parts.iter().take_while(|(k, _)| *k != Run::Digits).map(|(_, s)| regex::escape(s)).collect();
    let mut out = vec![Suggestion { label: "Exact name", regex: format!("^{}{ext_re}$", regex::escape(stem)) }];
    let mut push = |label: &'static str, regex: String| {
        if !out.iter().any(|s| s.regex == regex) {
            out.push(Suggestion { label, regex });
        }
    };
    push("Same shape, other numbers", format!("^{shape}{ext_re}$"));
    if !head.is_empty() && head.len() < regex::escape(stem).len() {
        push("Same start", format!("^{head}.*{ext_re}$"));
    }
    push("Same pattern, any length", format!("^{generic}{ext_re}$"));
    if !ext.is_empty() {
        push("Same extension", format!("{ext_re}$"));
    }
    out
}

/// Where `re` matches in `name` (byte range), for the examples of the card; `None` when it does not.
pub fn match_range(re: &regex::Regex, name: &str) -> Option<std::ops::Range<usize>> {
    re.find(name).map(|m| m.range())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(name: &str) -> Vec<String> {
        suggest(name).into_iter().map(|s| s.regex).collect()
    }

    #[test]
    fn a_camera_name_from_narrow_to_wide() {
        assert_eq!(
            all("IMG_20240512_1430.jpg"),
            [r"^IMG_20240512_1430\.jpg$", r"^IMG_\d{8}_\d{4}\.jpg$", r"^IMG_.*\.jpg$", r"^\p{L}+_\d+_\d+\.jpg$", r"\.jpg$"]
        );
    }

    #[test]
    fn each_suggestion_matches_the_name_it_was_made_from() {
        for name in ["IMG_20240512_1430.jpg", "Facture 2024-03 (copie).pdf", "rapport.final.v2.docx", "Été_2023.mp4", ".gitignore", "README", "a+b[1].txt"] {
            for s in suggest(name) {
                let re = crate::namefilter::name_regex(&s.regex).unwrap_or_else(|e| panic!("{}: {e}", s.regex));
                assert!(re.is_match(name), "{} does not match {name}", s.regex);
            }
        }
    }

    #[test]
    fn the_shape_finds_the_siblings_and_not_the_others() {
        let shape = crate::namefilter::name_regex(&suggest("IMG_20240512_1430.jpg")[1].regex).unwrap();
        assert!(shape.is_match("img_20991231_0000.JPG"));
        assert!(!shape.is_match("IMG_2024051_1430.jpg") && !shape.is_match("IMG_20240512_1430.png"));
    }

    #[test]
    fn names_without_numbers_or_extension() {
        assert_eq!(all("README"), [r"^README$", r"^\p{L}+$"]);
        assert_eq!(all(".gitignore")[0], r"^\.gitignore$");
        assert!(suggest("  ").is_empty());
        let re = regex::Regex::new(r"\d+").unwrap();
        assert_eq!(match_range(&re, "a12b"), Some(1..3));
    }
}
