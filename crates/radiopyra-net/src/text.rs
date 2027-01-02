//! Small text helpers.

/// Replace the XML/HTML character references that turn up in playlists,
/// RadioSure files and song titles: `&amp;`, `&lt;`, `&gt;`, `&quot;`,
/// `&apos;` and numeric ones. Anything else stays as it is.
pub fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let s = s
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'");
    // numeric references (&#233; &#xE9;), then &amp; last
    let mut out = String::with_capacity(s.len());
    let mut rest = s.as_str();
    while let Some(i) = rest.find("&#") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 2..];
        let decoded = tail.find(';').and_then(|end| {
            let num = &tail[..end];
            let code = match num.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok(),
                None => num.parse().ok(),
            };
            code.and_then(char::from_u32).map(|c| (c, end))
        });
        match decoded {
            Some((c, end)) => {
                out.push(c);
                rest = &tail[end + 1..];
            }
            None => {
                out.push_str("&#");
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out.replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescapes_entities() {
        assert_eq!(
            unescape("Z&#252;rich &#x141;&#xf3;d&#378; &amp;#65; &#bad; &lt;b&gt;"),
            "Zürich Łódź &#65; &#bad; <b>"
        );
    }
}
