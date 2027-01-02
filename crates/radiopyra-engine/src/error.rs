//! Why a station does not play, in a form the interface can put into words.

use crate::decode::DecodeError;
use crate::http::HttpError;
use crate::output::OutputError;
use crate::source::SourceError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// The server cannot be reached, or the connection broke.
    Network,
    /// The server answered with this HTTP status.
    Status(u16),
    /// No secure connection (e.g. an expired certificate).
    Tls,
    /// A web page or something else that is not a radio station.
    NotAudio,
    /// Sound that cannot be decoded.
    Format,
    /// The sound device.
    Device,
    /// The station closed the stream.
    Ended,
    /// The proxy server cannot be reached.
    Proxy,
    /// The proxy server wants another user name or password.
    ProxyLogin,
    Other,
}

/// `text` is technical and in English, for the log.
#[derive(Debug, Clone, thiserror::Error)]
#[error("{text}")]
pub struct PlayerError {
    pub kind: ErrorKind,
    pub text: String,
}

impl PlayerError {
    pub fn new(kind: ErrorKind, text: impl ToString) -> Self {
        Self {
            kind,
            text: text.to_string(),
        }
    }
}

impl From<SourceError> for PlayerError {
    fn from(e: SourceError) -> Self {
        let kind = match &e {
            SourceError::Http(HttpError::Connect(_) | HttpError::Io(_)) => ErrorKind::Network,
            SourceError::Http(HttpError::Status(code)) => ErrorKind::Status(*code),
            SourceError::Http(HttpError::Tls(_)) => ErrorKind::Tls,
            SourceError::Http(HttpError::Proxy(_)) => ErrorKind::Proxy,
            SourceError::Http(HttpError::ProxyLogin) => ErrorKind::ProxyLogin,
            SourceError::Http(_) => ErrorKind::Other,
            SourceError::EmptyPlaylist | SourceError::NotAudio(_) | SourceError::TooDeep => {
                ErrorKind::NotAudio
            }
        };
        Self::new(kind, e)
    }
}

impl From<DecodeError> for PlayerError {
    fn from(e: DecodeError) -> Self {
        let kind = match &e {
            DecodeError::Status(code) => ErrorKind::Status(*code),
            DecodeError::Io(_) => ErrorKind::Network,
            DecodeError::Ended => ErrorKind::Ended,
            DecodeError::Spawn(_) | DecodeError::Ffmpeg(_) => ErrorKind::Other,
            _ => ErrorKind::Format,
        };
        Self::new(kind, e)
    }
}

impl From<OutputError> for PlayerError {
    fn from(e: OutputError) -> Self {
        Self::new(ErrorKind::Device, e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        let kind = |e: HttpError| PlayerError::from(SourceError::Http(e)).kind;
        assert_eq!(
            kind(HttpError::Connect("DNS radio.example".into())),
            ErrorKind::Network
        );
        assert_eq!(kind(HttpError::Status(404)), ErrorKind::Status(404));
        assert_eq!(kind(HttpError::ProxyLogin), ErrorKind::ProxyLogin);
        assert_eq!(
            kind(HttpError::Proxy("cannot connect: refused".into())),
            ErrorKind::Proxy
        );
        let e = PlayerError::from(SourceError::NotAudio("text/html".into()));
        assert_eq!(e.kind, ErrorKind::NotAudio);
        assert_eq!(e.to_string(), "server returned text/html, not audio");
    }
}
