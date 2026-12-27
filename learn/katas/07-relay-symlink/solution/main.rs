pub fn read_media_slice<'a>(
    is_symlink: bool,
    data: &'a [u8],
    offset: usize,
    len: usize,
) -> Option<&'a [u8]> {
    if is_symlink {
        return None;
    }
    let end = offset.checked_add(len)?;
    data.get(offset..end)
}

#[test]
fn rejects_symlink_and_out_of_range_media_slice() {
    let buf = b"srx-media-bytes";
    assert_eq!(read_media_slice(false, buf, 4, 5), Some(b"media".as_slice()));
    assert_eq!(read_media_slice(true, buf, 0, 3), None);
    assert_eq!(read_media_slice(false, buf, 10, 8), None);
    assert_eq!(read_media_slice(false, buf, usize::MAX, 2), None);
}
