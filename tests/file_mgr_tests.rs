use disk_manager_rust::{BlockId, FileMgr, Page};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should be valid")
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("disk_manager_rust_{}_{}", std::process::id(), ts));
        fs::create_dir_all(&path).expect("temp dir should be created");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn file_mgr_append_write_read_and_len() {
    let temp = TempDir::new();
    let db_path = temp.path().join("db");
    let mgr = FileMgr::new(&db_path, 256).unwrap();
    assert!(mgr.is_new_db());

    let blk = mgr.append("table.dat").unwrap();
    assert_eq!(blk.block_number(), 0);
    assert_eq!(mgr.len("table.dat").unwrap(), 1);

    let mut page = Page::new(256);
    page.set_int(0, 777).unwrap();
    page.set_string(4, "hello-rust").unwrap();
    mgr.write(&blk, &page).unwrap();

    let mut loaded = Page::new(256);
    mgr.read(&blk, &mut loaded).unwrap();
    assert_eq!(loaded.get_int(0).unwrap(), 777);
    assert_eq!(loaded.get_string(4).unwrap(), "hello-rust");
}

#[test]
fn file_mgr_read_beyond_eof_returns_zero_page() {
    let temp = TempDir::new();
    let mgr = FileMgr::new(temp.path(), 64).unwrap();

    let mut page = Page::new(64);
    mgr.read(&BlockId::new("empty.dat", 3), &mut page).unwrap();

    assert!(page.contents().iter().all(|v| *v == 0));
}

#[test]
fn file_mgr_removes_temp_files_on_startup() {
    let temp = TempDir::new();
    let temp_file = temp.path().join("temp_123.tmp");
    let keep_file = temp.path().join("data.tbl");
    fs::write(&temp_file, b"1").unwrap();
    fs::write(&keep_file, b"1").unwrap();

    let mgr = FileMgr::new(temp.path(), 128).unwrap();
    assert!(!mgr.is_new_db());
    assert!(!temp_file.exists());
    assert!(keep_file.exists());
}
