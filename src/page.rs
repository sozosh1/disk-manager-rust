use crate::DiskManagerError;
use std::mem::size_of;

#[derive(Debug, Clone)]
pub struct Page {
    buffer: Vec<u8>,
}

impl Page {
    pub fn new(block_size: usize) -> Self {
        Self {
            buffer: vec![0; block_size],
        }
    }

    pub fn from_bytes(buffer: Vec<u8>) -> Self {
        Self { buffer }
    }

    pub fn get_int(&self, offset: usize) -> Result<i32, DiskManagerError> {
        self.check_alignment(offset)?;
        self.check_bounds(offset, size_of::<i32>())?;

        let mut bytes = [0_u8; size_of::<i32>()];
        bytes.copy_from_slice(&self.buffer[offset..offset + size_of::<i32>()]);
        Ok(i32::from_ne_bytes(bytes))
    }

    pub fn set_int(&mut self, offset: usize, value: i32) -> Result<(), DiskManagerError> {
        self.check_alignment(offset)?;
        self.check_bounds(offset, size_of::<i32>())?;

        let bytes = value.to_ne_bytes();
        self.buffer[offset..offset + size_of::<i32>()].copy_from_slice(&bytes);
        Ok(())
    }

    pub fn get_bytes(&self, offset: usize) -> Result<Vec<u8>, DiskManagerError> {
        let len = self.get_int(offset)?;
        let len_usize =
            usize::try_from(len).map_err(|_| DiskManagerError::InvalidByteLength { len })?;

        let start = offset
            .checked_add(size_of::<i32>())
            .ok_or(DiskManagerError::NumericOverflow)?;
        self.check_bounds(start, len_usize)?;
        let end = start
            .checked_add(len_usize)
            .ok_or(DiskManagerError::NumericOverflow)?;
        Ok(self.buffer[start..end].to_vec())
    }

    pub fn set_bytes(&mut self, offset: usize, data: &[u8]) -> Result<(), DiskManagerError> {
        let len = i32::try_from(data.len()).map_err(|_| DiskManagerError::NumericOverflow)?;
        let start = offset
            .checked_add(size_of::<i32>())
            .ok_or(DiskManagerError::NumericOverflow)?;
        self.check_bounds(start, data.len())?;

        self.set_int(offset, len)?;
        let end = start
            .checked_add(data.len())
            .ok_or(DiskManagerError::NumericOverflow)?;
        self.buffer[start..end].copy_from_slice(data);
        Ok(())
    }

    pub fn get_string(&self, offset: usize) -> Result<String, DiskManagerError> {
        let bytes = self.get_bytes(offset)?;
        Ok(String::from_utf8(bytes)?)
    }

    pub fn set_string(&mut self, offset: usize, value: &str) -> Result<(), DiskManagerError> {
        self.set_bytes(offset, value.as_bytes())
    }

    pub fn max_len(strlen: usize) -> usize {
        size_of::<i32>() + strlen
    }

    pub fn contents(&self) -> &[u8] {
        &self.buffer
    }

    pub fn contents_mut(&mut self) -> &mut [u8] {
        &mut self.buffer
    }

    fn check_alignment(&self, offset: usize) -> Result<(), DiskManagerError> {
        if !offset.is_multiple_of(size_of::<i32>()) {
            return Err(DiskManagerError::UnalignedOffset { offset });
        }
        Ok(())
    }

    fn check_bounds(&self, offset: usize, data_len: usize) -> Result<(), DiskManagerError> {
        let end = offset
            .checked_add(data_len)
            .ok_or(DiskManagerError::NumericOverflow)?;
        if offset > self.buffer.len() || end > self.buffer.len() {
            return Err(DiskManagerError::InvalidOffset {
                offset,
                len: self.buffer.len(),
            });
        }
        Ok(())
    }
}
