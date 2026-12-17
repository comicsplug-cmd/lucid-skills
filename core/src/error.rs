use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Text { line: usize, message: String },
    Model(String),
    Wire(String),
    Io(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Text { line, message } => write!(f, "textproto line {line}: {message}"),
            Error::Model(m) => write!(f, "model: {m}"),
            Error::Wire(m) => write!(f, "wire: {m}"),
            Error::Io(m) => write!(f, "io: {m}"),
        }
    }
}

impl std::error::Error for Error {}
