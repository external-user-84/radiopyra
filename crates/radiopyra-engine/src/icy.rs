//! SHOUTcast/Icecast in-band metadata ("ICY") demultiplexing.
//!
//! When a client sends `Icy-MetaData: 1`, the server inserts a metadata block
//! every `icy-metaint` audio bytes: one length byte (×16) followed by text such
//! as `StreamTitle='Artist - Title';StreamUrl='';`.

use std::io::{self, Read};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IcyMetadata {
    pub stream_title: Option<String>,
    pub stream_url: Option<String>,
}

pub type MetaCallback = Box<dyn FnMut(IcyMetadata) + Send>;

/// Reader that strips metadata blocks and returns only audio bytes.
pub struct IcyReader<R: Read> {
    inner: R,
    metaint: usize,
    until_meta: usize,
    last_raw: Vec<u8>,
    on_meta: MetaCallback,
}

impl<R: Read> IcyReader<R> {
    pub fn new(inner: R, metaint: usize, on_meta: MetaCallback) -> Self {
        Self {
            inner,
            metaint,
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
                let meta = parse_metadata(&block);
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

/// Decode metadata text: UTF-8 when valid, otherwise Windows-1252/Latin-1,
/// which is what most old servers actually send.
pub fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| cp1252(b)).collect(),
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

pub fn parse_metadata(block: &[u8]) -> IcyMetadata {
    let end = block.iter().position(|&b| b == 0).unwrap_or(block.len());
    let text = decode_text(&block[..end]);
    IcyMetadata {
        stream_title: field(&text, "StreamTitle"),
        stream_url: field(&text, "StreamUrl"),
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
    let v = rest[..end].trim();
    (!v.is_empty()).then(|| v.to_string())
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

    #[test]
    fn latin1_fallback() {
        let m = parse_metadata(b"StreamTitle='Caf\xe9 \x96 Ol\xe9';\0\0");
        assert_eq!(m.stream_title.as_deref(), Some("Café – Olé"));
    }
}
