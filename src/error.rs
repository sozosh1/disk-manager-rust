use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum DiskManagerError {
    Io(std::io::Error),
    InvalidOffset { offset: usize, len: usize },
    UnalignedOffset { offset: usize },
    InvalidByteLength { len: i32 },
    StringEncoding(std::string::FromUtf8Error),
    InvalidBlockSize { block_size: usize },
    InvalidBlockNumber { block_number: i64 },
    InvalidFileName,
    BlockSizeMismatch { expected: usize, actual: usize },
    NumericOverflow,
    PoisonedLock(&'static str),
}

impl Display for DiskManagerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::InvalidOffset { offset, len } => {
                write!(f, "invalid offset {offset} for buffer size {len}")
            }
            Self::UnalignedOffset { offset } => {
                write!(f, "unaligned access at offset {offset}")
            }
            Self::InvalidByteLength { len } => write!(f, "invalid byte length {len}"),
            Self::StringEncoding(err) => write!(f, "string encoding error: {err}"),
            Self::InvalidBlockSize { block_size } => write!(f, "invalid block size {block_size}"),
            Self::InvalidBlockNumber { block_number } => {
                write!(f, "invalid block number {block_number}")
            }
            Self::InvalidFileName => write!(f, "filename must not be empty"),
            Self::BlockSizeMismatch { expected, actual } => {
                write!(
                    f,
                    "page size mismatch: expected {expected} bytes, got {actual} bytes"
                )
            }
            Self::NumericOverflow => write!(f, "numeric overflow"),
            Self::PoisonedLock(name) => write!(f, "poisoned lock: {name}"),
        }
    }
}

impl std::error::Error for DiskManagerError {}

impl From<std::io::Error> for DiskManagerError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<std::string::FromUtf8Error> for DiskManagerError {
    fn from(value: std::string::FromUtf8Error) -> Self {
        Self::StringEncoding(value)
    }
}
