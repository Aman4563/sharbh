pub fn fnv_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

pub fn restore_snapshot<'a>(snapshots: &[(u64, &'a [u8])], digest: u64) -> Option<&'a [u8]> {
    let (_, bytes) = snapshots.iter().copied().find(|&(d, _)| d == digest)?;
    if fnv_hash(bytes) == digest {
        Some(bytes)
    } else {
        None
    }
}

#[test]
fn restores_exact_cas_digest_and_rejects_unknown() {
    let a = b"checkpoint-alpha".as_slice();
    let b = b"checkpoint-beta".as_slice();
    let da = fnv_hash(a);
    let db = fnv_hash(b);
    let store = [(da, a), (db, b), (0xdead_beef, b"corrupted")];
    assert_eq!(restore_snapshot(&store, db), Some(b));
    assert_eq!(restore_snapshot(&store, da), Some(a));
    assert_eq!(restore_snapshot(&store, 0x1234), None);
    assert_eq!(restore_snapshot(&store, 0xdead_beef), None);
}
