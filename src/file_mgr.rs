use crate::{BlockId, DiskManagerError, Page};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const TEMP_PREFIX: &str = "temp";

#[derive(Debug)]
struct FileHandler {
    file: Mutex<File>,
}

#[derive(Debug)]
pub struct FileMgr {
    db_directory: PathBuf,
    block_size: usize,
    is_new: bool,
    opened_files: Mutex<HashMap<String, Arc<FileHandler>>>,
}

impl FileMgr {
    pub fn new(
        db_directory: impl AsRef<Path>,
        block_size: usize,
    ) -> Result<Self, DiskManagerError> {
        if block_size == 0 {
            return Err(DiskManagerError::InvalidBlockSize { block_size });
        }

        let db_directory = db_directory.as_ref().to_path_buf();
        let is_new = !db_directory.exists();

        if is_new {
            fs::create_dir_all(&db_directory)?;
        }

        for entry in fs::read_dir(&db_directory)? {
            let entry = entry?;
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|v| v.to_str()) {
                if name.starts_with(TEMP_PREFIX) {
                    if path.is_dir() {
                        fs::remove_dir_all(path)?;
                    } else {
                        fs::remove_file(path)?;
                    }
                }
            }
        }

        Ok(Self {
            db_directory,
            block_size,
            is_new,
            opened_files: Mutex::new(HashMap::new()),
        })
    }

    pub fn read(&self, blk: &BlockId, page: &mut Page) -> Result<(), DiskManagerError> {
        self.ensure_block_number(blk)?;
        self.ensure_page(page)?;

        let handler = self.get_file_handler(blk.filename())?;
        let mut file = handler
            .file
            .lock()
            .map_err(|_| DiskManagerError::PoisonedLock("file"))?;

        let offset = self.block_offset(blk.block_number())?;
        file.seek(SeekFrom::Start(offset))?;

        let buf = page.contents_mut();
        match file.read_exact(buf) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::UnexpectedEof => {
                buf.fill(0);
                Ok(())
            }
            Err(err) => Err(DiskManagerError::Io(err)),
        }
    }

    pub fn write(&self, blk: &BlockId, page: &Page) -> Result<(), DiskManagerError> {
        self.ensure_block_number(blk)?;
        self.ensure_page(page)?;

        let handler = self.get_file_handler(blk.filename())?;
        let mut file = handler
            .file
            .lock()
            .map_err(|_| DiskManagerError::PoisonedLock("file"))?;

        let offset = self.block_offset(blk.block_number())?;
        file.seek(SeekFrom::Start(offset))?;
        file.write_all(page.contents())?;
        file.flush()?;
        Ok(())
    }

    pub fn append(&self, filename: &str) -> Result<BlockId, DiskManagerError> {
        if filename.is_empty() {
            return Err(DiskManagerError::InvalidFileName);
        }

        let handler = self.get_file_handler(filename)?;
        let mut file = handler
            .file
            .lock()
            .map_err(|_| DiskManagerError::PoisonedLock("file"))?;

        let end = file.seek(SeekFrom::End(0))?;
        let block_size_u64 =
            u64::try_from(self.block_size).map_err(|_| DiskManagerError::NumericOverflow)?;
        let new_blk_num = end / block_size_u64;

        let block = vec![0_u8; self.block_size];
        file.write_all(&block)?;
        file.flush()?;

        let block_number =
            i64::try_from(new_blk_num).map_err(|_| DiskManagerError::NumericOverflow)?;
        Ok(BlockId::new(filename.to_string(), block_number))
    }

    pub fn len(&self, filename: &str) -> Result<usize, DiskManagerError> {
        if filename.is_empty() {
            return Err(DiskManagerError::InvalidFileName);
        }

        let handler = self.get_file_handler(filename)?;
        let mut file = handler
            .file
            .lock()
            .map_err(|_| DiskManagerError::PoisonedLock("file"))?;

        let end = file.seek(SeekFrom::End(0))?;
        let end = usize::try_from(end).map_err(|_| DiskManagerError::NumericOverflow)?;
        Ok(end / self.block_size)
    }

    pub fn is_new_db(&self) -> bool {
        self.is_new
    }

    pub fn block_size(&self) -> usize {
        self.block_size
    }

    fn get_file_handler(&self, filename: &str) -> Result<Arc<FileHandler>, DiskManagerError> {
        if filename.is_empty() {
            return Err(DiskManagerError::InvalidFileName);
        }

        {
            let opened_files = self
                .opened_files
                .lock()
                .map_err(|_| DiskManagerError::PoisonedLock("opened_files"))?;
            if let Some(handler) = opened_files.get(filename) {
                return Ok(Arc::clone(handler));
            }
        }

        let mut opened_files = self
            .opened_files
            .lock()
            .map_err(|_| DiskManagerError::PoisonedLock("opened_files"))?;

        if let Some(handler) = opened_files.get(filename) {
            return Ok(Arc::clone(handler));
        }

        let file_path = self.db_directory.join(filename);
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(file_path)?;
        let handler = Arc::new(FileHandler {
            file: Mutex::new(file),
        });

        opened_files.insert(filename.to_string(), Arc::clone(&handler));
        Ok(handler)
    }

    fn ensure_page(&self, page: &Page) -> Result<(), DiskManagerError> {
        let actual = page.contents().len();
        if actual != self.block_size {
            return Err(DiskManagerError::BlockSizeMismatch {
                expected: self.block_size,
                actual,
            });
        }
        Ok(())
    }

    fn ensure_block_number(&self, blk: &BlockId) -> Result<(), DiskManagerError> {
        if blk.block_number() < 0 {
            return Err(DiskManagerError::InvalidBlockNumber {
                block_number: blk.block_number(),
            });
        }
        Ok(())
    }

    fn block_offset(&self, block_number: i64) -> Result<u64, DiskManagerError> {
        let block_number = u64::try_from(block_number)
            .map_err(|_| DiskManagerError::InvalidBlockNumber { block_number })?;
        let block_size =
            u64::try_from(self.block_size).map_err(|_| DiskManagerError::NumericOverflow)?;
        block_number
            .checked_mul(block_size)
            .ok_or(DiskManagerError::NumericOverflow)
    }
}
