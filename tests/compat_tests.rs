use disk_manager_rust::{BlockId, FileMgr, Page};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const BLOCK_SIZE: usize = 256;
const FILENAME: &str = "compat.tbl";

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
            std::env::temp_dir().join(format!("disk_manager_compat_{}_{}", std::process::id(), ts));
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

trait CompatComponent {
    fn name(&self) -> &'static str;
    fn append(&self, filename: &str) -> Result<i64, String>;
    fn len(&self, filename: &str) -> Result<usize, String>;
    fn write_payload(
        &self,
        filename: &str,
        block_number: i64,
        int_value: i32,
        string_value: &str,
    ) -> Result<(), String>;
    fn read_payload(&self, filename: &str, block_number: i64) -> Result<(i32, String), String>;
    fn read_raw_block(&self, filename: &str, block_number: i64) -> Result<Vec<u8>, String>;
}

struct FileMgrAdapter {
    mgr: FileMgr,
    name: &'static str,
}

impl FileMgrAdapter {
    fn new(name: &'static str, db_dir: &Path) -> Self {
        let mgr = FileMgr::new(db_dir, BLOCK_SIZE).expect("FileMgr should be created");
        Self { mgr, name }
    }
}

impl CompatComponent for FileMgrAdapter {
    fn name(&self) -> &'static str {
        self.name
    }

    fn append(&self, filename: &str) -> Result<i64, String> {
        self.mgr
            .append(filename)
            .map(|blk| blk.block_number())
            .map_err(|err| err.to_string())
    }

    fn len(&self, filename: &str) -> Result<usize, String> {
        self.mgr.len(filename).map_err(|err| err.to_string())
    }

    fn write_payload(
        &self,
        filename: &str,
        block_number: i64,
        int_value: i32,
        string_value: &str,
    ) -> Result<(), String> {
        let mut page = Page::new(BLOCK_SIZE);
        page.set_int(0, int_value).map_err(|err| err.to_string())?;
        page.set_string(4, string_value)
            .map_err(|err| err.to_string())?;

        self.mgr
            .write(&BlockId::new(filename, block_number), &page)
            .map_err(|err| err.to_string())
    }

    fn read_payload(&self, filename: &str, block_number: i64) -> Result<(i32, String), String> {
        let mut page = Page::new(BLOCK_SIZE);
        self.mgr
            .read(&BlockId::new(filename, block_number), &mut page)
            .map_err(|err| err.to_string())?;

        let int_value = page.get_int(0).map_err(|err| err.to_string())?;
        let string_value = page.get_string(4).map_err(|err| err.to_string())?;
        Ok((int_value, string_value))
    }

    fn read_raw_block(&self, filename: &str, block_number: i64) -> Result<Vec<u8>, String> {
        let mut page = Page::new(BLOCK_SIZE);
        self.mgr
            .read(&BlockId::new(filename, block_number), &mut page)
            .map_err(|err| err.to_string())?;
        Ok(page.contents().to_vec())
    }
}

fn components_under_test(db_dir: &Path) -> (Box<dyn CompatComponent>, Box<dyn CompatComponent>) {
    let component_a: Box<dyn CompatComponent> =
        Box::new(FileMgrAdapter::new("component-a", db_dir));

    // Replace this adapter with your second Rust component implementation.
    // Example:
    // let component_b: Box<dyn CompatComponent> =
    //     Box::new(AnotherComponentAdapter::new("component-b", db_dir));
    let component_b: Box<dyn CompatComponent> =
        Box::new(FileMgrAdapter::new("component-b", db_dir));

    (component_a, component_b)
}

#[test]
fn compat_a_writes_b_reads() {
    let temp = TempDir::new();
    let (a, b) = components_under_test(temp.path());

    let blk = a
        .append(FILENAME)
        .unwrap_or_else(|err| panic!("{} append failed: {err}", a.name()));
    a.write_payload(FILENAME, blk, 2026, "hello from A")
        .unwrap_or_else(|err| panic!("{} write failed: {err}", a.name()));

    let (int_value, string_value) = b
        .read_payload(FILENAME, blk)
        .unwrap_or_else(|err| panic!("{} read failed: {err}", b.name()));

    assert_eq!(int_value, 2026);
    assert_eq!(string_value, "hello from A");
}

#[test]
fn compat_b_writes_a_reads() {
    let temp = TempDir::new();
    let (a, b) = components_under_test(temp.path());

    let blk = b
        .append(FILENAME)
        .unwrap_or_else(|err| panic!("{} append failed: {err}", b.name()));
    b.write_payload(FILENAME, blk, 77, "hello from B")
        .unwrap_or_else(|err| panic!("{} write failed: {err}", b.name()));

    let (int_value, string_value) = a
        .read_payload(FILENAME, blk)
        .unwrap_or_else(|err| panic!("{} read failed: {err}", a.name()));

    assert_eq!(int_value, 77);
    assert_eq!(string_value, "hello from B");
}

#[test]
fn compat_len_consistency_between_components() {
    let temp = TempDir::new();
    let (a, b) = components_under_test(temp.path());

    a.append(FILENAME)
        .unwrap_or_else(|err| panic!("{} append failed: {err}", a.name()));
    a.append(FILENAME)
        .unwrap_or_else(|err| panic!("{} append failed: {err}", a.name()));

    let len_a = a
        .len(FILENAME)
        .unwrap_or_else(|err| panic!("{} len failed: {err}", a.name()));
    let len_b = b
        .len(FILENAME)
        .unwrap_or_else(|err| panic!("{} len failed: {err}", b.name()));

    assert_eq!(len_a, 2);
    assert_eq!(len_b, 2);
}

#[test]
fn compat_read_beyond_eof_behaviour_matches() {
    let temp = TempDir::new();
    let (a, b) = components_under_test(temp.path());

    let raw_a = a
        .read_raw_block(FILENAME, 10)
        .unwrap_or_else(|err| panic!("{} read_raw failed: {err}", a.name()));
    let raw_b = b
        .read_raw_block(FILENAME, 10)
        .unwrap_or_else(|err| panic!("{} read_raw failed: {err}", b.name()));

    assert_eq!(raw_a.len(), BLOCK_SIZE);
    assert_eq!(raw_b.len(), BLOCK_SIZE);
    assert!(raw_a.iter().all(|v| *v == 0));
    assert!(raw_b.iter().all(|v| *v == 0));
}
