use disk_manager_rust::{DiskManagerError, Page};

#[test]
fn page_int_roundtrip() {
    let mut page = Page::new(64);
    page.set_int(0, 42).unwrap();
    assert_eq!(page.get_int(0).unwrap(), 42);
}

#[test]
fn page_bytes_and_string_roundtrip() {
    let mut page = Page::new(128);
    page.set_bytes(0, &[1, 2, 3, 4]).unwrap();
    page.set_string(8, "disk").unwrap();

    assert_eq!(page.get_bytes(0).unwrap(), vec![1, 2, 3, 4]);
    assert_eq!(page.get_string(8).unwrap(), "disk");
}

#[test]
fn page_get_int_requires_alignment() {
    let page = Page::new(32);
    let err = page.get_int(2).unwrap_err();

    match err {
        DiskManagerError::UnalignedOffset { offset } => assert_eq!(offset, 2),
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn page_set_bytes_checks_bounds() {
    let mut page = Page::new(12);
    let err = page.set_bytes(8, &[1, 2, 3, 4]).unwrap_err();

    match err {
        DiskManagerError::InvalidOffset { offset, len } => {
            assert_eq!(offset, 12);
            assert_eq!(len, 12);
        }
        other => panic!("unexpected error: {other}"),
    }
}
