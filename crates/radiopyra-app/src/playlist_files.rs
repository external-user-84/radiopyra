//! Favourites as M3U and PLS playlists (spec F4.6), for other players.
//! Only name and address travel; RadioPyra's own JSON keeps everything.

use radiopyra_stations::model::Station;

/// Extended M3U: `#EXTINF:-1,Name` before each address.
pub fn to_m3u(stations: &[Station]) -> String {
    let mut out = String::from("#EXTM3U\n");
    for s in stations {
        out.push_str(&format!("#EXTINF:-1,{}\n{}\n", one_line(&s.name), s.url));
    }
    out
}

/// PLS version 2.
pub fn to_pls(stations: &[Station]) -> String {
    let mut out = String::from("[playlist]\n");
    for (i, s) in stations.iter().enumerate() {
        let n = i + 1;
        out.push_str(&format!(
            "File{n}={}\nTitle{n}={}\nLength{n}=-1\n",
            s.url,
            one_line(&s.name)
        ));
    }
    out.push_str(&format!("NumberOfEntries={}\nVersion=2\n", stations.len()));
    out
}

/// (name, address) pairs from an M3U, M3U8 or PLS file; entries without a
/// stream address (`http(s)://`) are skipped, a missing name becomes the
/// address.
pub fn parse(text: &str) -> Vec<(String, String)> {
    let text = text.trim_start_matches('\u{feff}');
    if text
        .trim_start()
        .to_ascii_lowercase()
        .starts_with("[playlist]")
    {
        parse_pls(text)
    } else {
        parse_m3u(text)
    }
}

/// The station a dropped file points to: a playlist (M3U, PLS), an ASX
/// list, a Windows internet shortcut (`.url`) or any text with an address.
/// Returns (name, address).
pub fn station_from_file(name: &str, text: &str) -> Option<(String, String)> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".url") {
        let url = text
            .lines()
            .find_map(|l| l.trim().strip_prefix("URL="))
            .map(str::trim)
            .filter(|u| is_stream(u))?;
        let title = std::path::Path::new(name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(url);
        return Some((title.to_string(), url.to_string()));
    }
    if let Some(first) = parse(text).into_iter().next() {
        return Some(first);
    }
    // ASX (<ref href="..."/>) or plain text: the first address in it
    let start = text
        .find("http://")
        .into_iter()
        .chain(text.find("https://"))
        .min()?;
    let url: String = text[start..]
        .chars()
        .take_while(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | '<' | '>'))
        .collect();
    Some((url.clone(), url))
}

fn parse_m3u(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut title: Option<String> = None;
    for line in text.lines().map(str::trim) {
        if let Some(info) = line.strip_prefix("#EXTINF:") {
            title = info
                .split_once(',')
                .map(|(_, t)| t.trim().to_string())
                .filter(|t| !t.is_empty());
        } else if is_stream(line) {
            out.push((
                title.take().unwrap_or_else(|| line.to_string()),
                line.to_string(),
            ));
        } else if !line.starts_with('#') && !line.is_empty() {
            title = None;
        }
    }
    out
}

fn parse_pls(text: &str) -> Vec<(String, String)> {
    let mut files = std::collections::BTreeMap::<u32, (Option<String>, Option<String>)>::new();
    for line in text.lines().map(str::trim) {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let (field, num) = if let Some(n) = key.strip_prefix("file") {
            (0, n)
        } else if let Some(n) = key.strip_prefix("title") {
            (1, n)
        } else {
            continue;
        };
        let Ok(n) = num.parse::<u32>() else { continue };
        let e = files.entry(n).or_default();
        let v = Some(value.trim().to_string());
        if field == 0 { e.0 = v } else { e.1 = v }
    }
    files
        .into_values()
        .filter_map(|(url, title)| {
            let url = url.filter(|u| is_stream(u))?;
            let name = title
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| url.clone());
            Some((name, url))
        })
        .collect()
}

fn is_stream(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://")
}

fn one_line(s: &str) -> String {
    s.replace(['\r', '\n'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(name: &str, url: &str) -> Station {
        Station {
            name: name.into(),
            url: url.into(),
            ..Default::default()
        }
    }

    #[test]
    fn round_trips() {
        let list = [
            st("Radio Pyra, Poznań", "https://a.pl/live"),
            st("Jazz\nNight", "http://b/x?y=1"),
        ];
        let want = vec![
            (
                "Radio Pyra, Poznań".to_string(),
                "https://a.pl/live".to_string(),
            ),
            ("Jazz Night".to_string(), "http://b/x?y=1".to_string()),
        ];
        assert_eq!(parse(&to_m3u(&list)), want);
        assert_eq!(parse(&to_pls(&list)), want);
    }

    #[test]
    fn dropped_files() {
        let url = "[InternetShortcut]\r\nURL=https://stream.example/live\r\n";
        assert_eq!(
            station_from_file("Moje Radio.url", url),
            Some(("Moje Radio".into(), "https://stream.example/live".into()))
        );
        let asx = "<asx version=\"3.0\"><entry><ref href=\"http://asx.example/s\"/></entry></asx>";
        assert_eq!(
            station_from_file("x.asx", asx),
            Some(("http://asx.example/s".into(), "http://asx.example/s".into()))
        );
        assert_eq!(
            station_from_file("a.pls", "[playlist]\nFile1=http://p/1\nTitle1=P\n")
                .unwrap()
                .0,
            "P"
        );
        assert_eq!(station_from_file("empty.m3u", "#EXTM3U\n"), None);
    }

    #[test]
    fn reads_other_players_files() {
        let m3u = "\u{feff}#EXTM3U\r\n#EXTINF:-1,RMF FM\r\nhttp://rmf/stream\r\nhttp://bare/url\r\nlocal.mp3\r\n";
        assert_eq!(
            parse(m3u),
            [
                ("RMF FM".into(), "http://rmf/stream".into()),
                ("http://bare/url".into(), "http://bare/url".into())
            ]
        );
        let pls =
            "[Playlist]\nNumberOfEntries=2\nFile2=http://two\nfile1=https://one\nTitle1=One\n";
        assert_eq!(
            parse(pls),
            [
                ("One".into(), "https://one".into()),
                ("http://two".into(), "http://two".into())
            ]
        );
    }
}
