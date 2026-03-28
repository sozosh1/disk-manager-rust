use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlockId {
    filename: String,
    block_number: i64,
}

impl BlockId {
    pub fn new(filename: impl Into<String>, block_number: i64) -> Self {
        Self {
            filename: filename.into(),
            block_number,
        }
    }

    pub fn filename(&self) -> &str {
        &self.filename
    }

    pub fn block_number(&self) -> i64 {
        self.block_number
    }

    pub fn is_valid(&self) -> bool {
        !self.filename.is_empty() && self.block_number >= 0
    }
}

impl Display for BlockId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[file {}, block {}]", self.filename, self.block_number)
    }
}
