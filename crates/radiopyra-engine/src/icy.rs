//! SHOUTcast/Icecast in-band metadata ("ICY") demultiplexing.
//!
//! When a client sends `Icy-MetaData: 1`, the server inserts a metadata block
//! every `icy-metaint` audio bytes: one length byte (×16) followed by text such
//! as `StreamTitle='Artist - Title';StreamUrl='';`.

use std::io::{self, Read};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IcyMetadata {
    /// Empty when the station says that nothing (with a title) is on.
    pub stream_title: Option<String>,
    pub stream_url: Option<String>,
}

pub type MetaCallback = Box<dyn FnMut(IcyMetadata) + Send>;

/// Reader that strips metadata blocks and returns only audio bytes.
pub struct IcyReader<R: Read> {
    inner: R,
    metaint: usize,
    page: CodePage,
    until_meta: usize,
    last_raw: Vec<u8>,
    on_meta: MetaCallback,
}

impl<R: Read> IcyReader<R> {
    pub fn new(inner: R, metaint: usize, page: CodePage, on_meta: MetaCallback) -> Self {
        Self {
            inner,
            metaint,
            page,
            until_meta: metaint,
            last_raw: Vec::new(),
            on_meta,
        }
    }

    fn read_meta_block(&mut self) -> io::Result<()> {
        let mut len = [0u8; 1];
        self.inner.read_exact(&mut len)?;
        let len = usize::from(len[0]) * 16;
        if len > 0 {
            let mut block = vec![0u8; len];
            self.inner.read_exact(&mut block)?;
            // Servers repeat the same block; only report changes.
            if block != self.last_raw {
                let meta = parse_metadata(&block, self.page);
                self.last_raw = block;
                (self.on_meta)(meta);
            }
        }
        self.until_meta = self.metaint;
        Ok(())
    }
}

impl<R: Read> Read for IcyReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.until_meta == 0 {
            match self.read_meta_block() {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(0),
                Err(e) => return Err(e),
            }
        }
        let max = buf.len().min(self.until_meta);
        let n = self.inner.read(&mut buf[..max])?;
        self.until_meta -= n;
        Ok(n)
    }
}

/// What a station that does not send UTF-8 most likely means by bytes
/// above 127: the Windows code page of its country.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CodePage {
    /// Western European (1252), also what most old servers send.
    #[default]
    Western,
    /// Central European (1250).
    Central,
    /// Cyrillic (1251).
    Cyrillic,
    /// Greek (1253).
    Greek,
    /// Turkish (1254).
    Turkish,
}

impl CodePage {
    /// For a country code such as "HU".
    pub fn of_country(code: &str) -> Self {
        match code {
            "PL" | "CZ" | "SK" | "HU" | "RO" | "HR" | "SI" | "BA" | "RS" | "ME" | "AL" => {
                Self::Central
            }
            "RU" | "UA" | "BG" | "BY" | "MK" | "KZ" | "KG" => Self::Cyrillic,
            "GR" | "CY" => Self::Greek,
            "TR" => Self::Turkish,
            _ => Self::Western,
        }
    }

    fn decode(self, b: u8) -> char {
        let table = match self {
            _ if b < 0x80 => return char::from(b),
            Self::Western => return cp1252(b),
            Self::Central => CP1250,
            Self::Cyrillic => CP1251,
            Self::Greek => CP1253,
            Self::Turkish => CP1254,
        };
        table
            .chars()
            .nth(usize::from(b - 0x80))
            .unwrap_or(char::REPLACEMENT_CHARACTER)
    }
}

// Characters of the bytes 0x80..=0xFF.
#[rustfmt::skip]
const CP1250: &str = "\
    €�‚�„…†‡�‰Š‹ŚŤŽŹ�‘’“”•–—�™š›śťžź\
    \u{a0}ˇ˘Ł¤Ą¦§¨©Ş«¬\u{ad}®Ż°±˛ł´µ¶·¸ąş»Ľ˝ľż\
    ŔÁÂĂÄĹĆÇČÉĘËĚÍÎĎĐŃŇÓÔŐÖ×ŘŮÚŰÜÝŢß\
    ŕáâăäĺćçčéęëěíîďđńňóôőö÷řůúűüýţ˙";
#[rustfmt::skip]
const CP1251: &str = "\
    ЂЃ‚ѓ„…†‡€‰Љ‹ЊЌЋЏђ‘’“”•–—�™љ›њќћџ\
    \u{a0}ЎўЈ¤Ґ¦§Ё©Є«¬\u{ad}®Ї°±Ііґµ¶·ё№є»јЅѕї\
    АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ\
    абвгдежзийклмнопрстуфхцчшщъыьэюя";
#[rustfmt::skip]
const CP1253: &str = "\
    €�‚ƒ„…†‡�‰�‹�����‘’“”•–—�™�›����\
    \u{a0}΅Ά£¤¥¦§¨©�«¬\u{ad}®―°±²³΄µ¶·ΈΉΊ»Ό½ΎΏ\
    ΐΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡ�ΣΤΥΦΧΨΩΪΫάέήί\
    ΰαβγδεζηθικλμνξοπρςστυφχψωϊϋόύώ�";
#[rustfmt::skip]
const CP1254: &str = "\
    €�‚ƒ„…†‡ˆ‰Š‹Œ����‘’“”•–—˜™š›œ��Ÿ\
    \u{a0}¡¢£¤¥¦§¨©ª«¬\u{ad}®¯°±²³´µ¶·¸¹º»¼½¾¿\
    ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏĞÑÒÓÔÕÖ×ØÙÚÛÜİŞß\
    àáâãäåæçèéêëìíîïğñòóôõö÷øùúûüışÿ";

/// Decode text from a radio server: UTF-8 when valid, otherwise `page`.
pub fn decode_text(bytes: &[u8], page: CodePage) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| page.decode(b)).collect(),
    }
}

fn cp1252(b: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    match b {
        0x80..=0x9F => HIGH[usize::from(b - 0x80)],
        _ => char::from(b),
    }
}

pub fn parse_metadata(block: &[u8], page: CodePage) -> IcyMetadata {
    let end = block.iter().position(|&b| b == 0).unwrap_or(block.len());
    let text = decode_text(&block[..end], page);
    IcyMetadata {
        stream_title: field(&text, "StreamTitle"),
        stream_url: field(&text, "StreamUrl").filter(|u| !u.is_empty()),
    }
}

/// Extract `Key='value';`. Values may contain apostrophes, so the value ends at
/// the next `';` (or the final `'`).
fn field(text: &str, key: &str) -> Option<String> {
    let start = text.find(&format!("{key}='"))? + key.len() + 2;
    let rest = &text[start..];
    let end = rest
        .find("';")
        .or_else(|| rest.rfind('\''))
        .unwrap_or(rest.len());
    // some stations write titles the way web pages do: &amp; &#1056;
    let v = radiopyra_net::text::unescape(&rest[..end]);
    Some(v.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::sync::{Arc, Mutex};

    #[test]
    fn strips_metadata_and_reports_title() {
        let metaint = 4;
        let meta = b"StreamTitle='Rock'n'Roll - Song';";
        let mut block = meta.to_vec();
        block.resize(48, 0);
        let mut data = b"AAAA".to_vec();
        data.push(3); // 3 * 16 = 48 bytes
        data.extend_from_slice(&block);
        data.extend_from_slice(b"BBBB");
        data.push(0); // empty metadata block
        data.extend_from_slice(b"CC");

        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        let mut r = IcyReader::new(
            Cursor::new(data),
            metaint,
            CodePage::Western,
            Box::new(move |m| s2.lock().unwrap().push(m.stream_title)),
        );
        let mut out = Vec::new();
        r.read_to_end(&mut out).unwrap();
        assert_eq!(out, b"AAAABBBBCC");
        assert_eq!(
            seen.lock().unwrap().as_slice(),
            &[Some("Rock'n'Roll - Song".to_string())]
        );
    }

    fn title(block: &[u8], country: &str) -> Option<String> {
        parse_metadata(block, CodePage::of_country(country)).stream_title
    }

    #[test]
    fn titles_that_are_not_utf8() {
        for (country, bytes, text) in [
            ("FR", &b"Caf\xe9 \x96 Ol\xe9"[..], "Café – Olé"),
            ("", b"Caf\xe9", "Café"),
            ("HU", b"Es\xf5 \xfbr", "Eső űr"),
            ("PL", b"\xafycie \x9cni si\xea", "Życie śni się"),
            ("RU", b"\xca\xe8\xed\xee", "Кино"),
            ("GR", b"\xc1\xe8\xde\xed\xe1", "Αθήνα"),
            ("TR", b"\xdeark\xfd", "Şarkı"),
        ] {
            let block = [b"StreamTitle='", bytes, b"';\0\0"].concat();
            assert_eq!(title(&block, country).as_deref(), Some(text), "{country}");
        }
        // UTF-8 is recognised whatever the country
        let block = "StreamTitle='Eső űr';".as_bytes();
        assert_eq!(title(block, "RU").as_deref(), Some("Eső űr"));
    }

    #[test]
    fn titles_with_entities_and_without_text() {
        let m = b"StreamTitle='&#1056;&#1072;&#1076;&#1080;&#1086; &amp; Co';StreamUrl='';";
        assert_eq!(title(m, "").as_deref(), Some("Радио & Co"));
        assert_eq!(parse_metadata(m, CodePage::Western).stream_url, None);
        assert_eq!(title(b"StreamTitle='';\0", "").as_deref(), Some(""));
        assert_eq!(title(b"StreamUrl='http://a';\0", ""), None);
    }
}
