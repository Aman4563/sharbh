//! Pure-Rust read-only parser for Git 3.0 binary reftable files (`REFT` v1 SHA-1 / v2 SHA-256).
//!
//! Reads `.git/reftable/tables.list` and `.ref` table files without spawning `git`.
//! Writes remain routed through hardened `git` subprocess calls (`specs/collab.md`).

use crate::VcsError;
use crate::runner::{MAX_REF_NAME_BYTES, validate_ref_name};
use srx_proto::{Oid, RepoHashAlgo};
use std::fs;
use std::io::Read;
use std::path::Path;

/// Magic header and footer bytes for Git reftable files.
pub const REFTABLE_MAGIC: &[u8; 4] = b"REFT";
/// Maximum size of one `.ref` binary table read into memory (`16 MiB`).
pub const MAX_REFTABLE_BYTES: usize = 16 * 1024 * 1024;
/// Maximum cumulative byte size across one `tables.list` stack (`64 MiB`).
pub const MAX_REFTABLE_STACK_BYTES: usize = 64 * 1024 * 1024;
/// Maximum number of tables permitted inside one `tables.list` stack.
pub const MAX_REFTABLE_TABLES: usize = 256;
/// Maximum number of ref records parsed from one `.ref` table.
pub const MAX_REFTABLE_REFS: usize = 65_536;
/// Maximum cumulative ref records parsed across one `tables.list` stack.
pub const MAX_REFTABLE_STACK_REFS: usize = 262_144;
/// Maximum symbolic ref indirection depth while resolving a reference.
pub const MAX_SYMREF_DEPTH: usize = 16;

const MAX_TABLES_LIST_BYTES: u64 = 64 * 1024;
const V1_HEADER_LEN: usize = 24;
const V2_HEADER_LEN: usize = 28;
const FOOTER_TAIL_LEN: usize = 44;

/// Binary reftable format version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReftableVersion {
    /// Format version 1 (SHA-1, 24-byte header).
    V1Sha1,
    /// Format version 2 (SHA-1 or SHA-256 via 4-byte hash ID, 28-byte header).
    V2Sha256,
}

/// Parsed reftable header metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReftableHeader {
    pub version: ReftableVersion,
    pub algo: RepoHashAlgo,
    pub block_size: u32,
    pub min_update_index: u64,
    pub max_update_index: u64,
}

/// Decoded value of a single reftable ref record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReftableValue {
    /// Tombstone deletion masking older tables in the stack.
    Deletion,
    /// Direct object ID target.
    Direct(Oid),
    /// Annotated tag object ID and its peeled target object ID.
    Peeled { target: Oid, peeled: Oid },
    /// Symbolic reference pointing at another ref name.
    Symref(String),
}

/// Single reference record decoded from a reftable `r` block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReftableRefRecord {
    pub name: String,
    pub update_index: u64,
    pub value: ReftableValue,
}

/// Parsed binary reftable file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReftableTable {
    pub header: ReftableHeader,
    pub refs: Vec<ReftableRefRecord>,
}

/// Ordered stack of reftable files loaded from `tables.list` (oldest to newest).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReftableStack {
    algo: RepoHashAlgo,
    tables: Vec<ReftableTable>,
}

fn read_u24_be(bytes: &[u8]) -> Result<usize, VcsError> {
    if bytes.len() < 3 {
        return Err(VcsError::Io("truncated reftable 24-bit integer".to_owned()));
    }
    Ok(u32::from_be_bytes([0, bytes[0], bytes[1], bytes[2]]) as usize)
}

fn read_u64_be(bytes: &[u8]) -> Result<u64, VcsError> {
    let arr: [u8; 8] = bytes
        .try_into()
        .map_err(|_| VcsError::Io("truncated reftable 64-bit integer".to_owned()))?;
    Ok(u64::from_be_bytes(arr))
}

fn read_reftable_varint(bytes: &[u8], pos: &mut usize) -> Result<u64, VcsError> {
    let Some(&first) = bytes.get(*pos) else {
        return Err(VcsError::Io("unexpected EOF in reftable varint".to_owned()));
    };
    *pos += 1;
    let mut val = u64::from(first & 0x7f);
    let mut cont = (first & 0x80) != 0;
    let mut rounds = 0usize;
    while cont {
        rounds += 1;
        if rounds > 10 {
            return Err(VcsError::Io("reftable varint exceeds 64 bits".to_owned()));
        }
        let Some(&next) = bytes.get(*pos) else {
            return Err(VcsError::Io("truncated reftable varint".to_owned()));
        };
        *pos += 1;
        let bumped = val
            .checked_add(1)
            .ok_or_else(|| VcsError::Io("reftable varint overflow".to_owned()))?;
        let shifted = bumped
            .checked_shl(7)
            .ok_or_else(|| VcsError::Io("reftable varint shift overflow".to_owned()))?;
        val = shifted | u64::from(next & 0x7f);
        cont = (next & 0x80) != 0;
    }
    Ok(val)
}

fn parse_header(bytes: &[u8]) -> Result<(ReftableHeader, usize, usize), VcsError> {
    if bytes.len() < V1_HEADER_LEN {
        return Err(VcsError::Io(
            "reftable file shorter than 24-byte header".to_owned(),
        ));
    }
    if bytes.get(0..4) != Some(REFTABLE_MAGIC.as_slice()) {
        return Err(VcsError::Io("invalid reftable magic header".to_owned()));
    }
    let (version, header_len, algo, oid_len) = match bytes[4] {
        1 => (
            ReftableVersion::V1Sha1,
            V1_HEADER_LEN,
            RepoHashAlgo::Sha1,
            20usize,
        ),
        2 => {
            if bytes.len() < V2_HEADER_LEN {
                return Err(VcsError::Io(
                    "reftable v2 file shorter than 28-byte header".to_owned(),
                ));
            }
            let hash_id = bytes
                .get(24..28)
                .ok_or_else(|| VcsError::Io("missing reftable v2 hash id".to_owned()))?;
            let (algo, oid_len) = match hash_id {
                b"sha1" => (RepoHashAlgo::Sha1, 20usize),
                b"s256" => (RepoHashAlgo::Sha256, 32usize),
                _ => {
                    return Err(VcsError::Io(
                        "unsupported reftable v2 hash algorithm".to_owned(),
                    ));
                }
            };
            (ReftableVersion::V2Sha256, V2_HEADER_LEN, algo, oid_len)
        }
        other => {
            return Err(VcsError::Io(format!(
                "unsupported reftable version: {other}"
            )));
        }
    };

    let block_size = read_u24_be(
        bytes
            .get(5..8)
            .ok_or_else(|| VcsError::Io("missing reftable block size".to_owned()))?,
    )? as u32;
    if block_size > 0 && (block_size as usize) < header_len {
        return Err(VcsError::Io(
            "reftable block_size smaller than header".to_owned(),
        ));
    }
    let min_update_index = read_u64_be(
        bytes
            .get(8..16)
            .ok_or_else(|| VcsError::Io("missing reftable min update index".to_owned()))?,
    )?;
    let max_update_index = read_u64_be(
        bytes
            .get(16..24)
            .ok_or_else(|| VcsError::Io("missing reftable max update index".to_owned()))?,
    )?;
    if min_update_index > max_update_index {
        return Err(VcsError::Io(
            "reftable min_update_index exceeds max_update_index".to_owned(),
        ));
    }

    Ok((
        ReftableHeader {
            version,
            algo,
            block_size,
            min_update_index,
            max_update_index,
        },
        header_len,
        oid_len,
    ))
}

fn read_oid(
    bytes: &[u8],
    pos: &mut usize,
    algo: RepoHashAlgo,
    oid_len: usize,
) -> Result<Oid, VcsError> {
    let end = pos
        .checked_add(oid_len)
        .ok_or_else(|| VcsError::Io("reftable oid offset overflow".to_owned()))?;
    let slice = bytes
        .get(*pos..end)
        .ok_or_else(|| VcsError::Io("truncated reftable oid".to_owned()))?;
    *pos = end;
    Oid::from_slice(algo, slice)
        .ok_or_else(|| VcsError::Io("invalid reftable oid bytes".to_owned()))
}

fn parse_ref_block(
    bytes: &[u8],
    records_start: usize,
    block_end: usize,
    header: &ReftableHeader,
    oid_len: usize,
    refs: &mut Vec<ReftableRefRecord>,
) -> Result<(), VcsError> {
    if block_end < records_start.saturating_add(2) {
        return Err(VcsError::Io(
            "reftable ref block shorter than restart count".to_owned(),
        ));
    }
    let restart_count_slice = bytes
        .get(block_end - 2..block_end)
        .ok_or_else(|| VcsError::Io("missing reftable restart count".to_owned()))?;
    let restart_count =
        u16::from_be_bytes([restart_count_slice[0], restart_count_slice[1]]) as usize;
    let restarts_bytes = restart_count
        .checked_mul(3)
        .ok_or_else(|| VcsError::Io("reftable restart table overflow".to_owned()))?;
    let trailer_len = restarts_bytes
        .checked_add(2)
        .ok_or_else(|| VcsError::Io("reftable trailer overflow".to_owned()))?;
    let records_end = block_end
        .checked_sub(trailer_len)
        .ok_or_else(|| VcsError::Io("reftable restart table exceeds block".to_owned()))?;
    if records_end < records_start {
        return Err(VcsError::Io(
            "reftable restart table overlaps block header".to_owned(),
        ));
    }

    let mut pos = records_start;
    let mut prev_key: Vec<u8> = Vec::new();
    while pos < records_end {
        if refs.len() >= MAX_REFTABLE_REFS {
            return Err(VcsError::Io(format!(
                "reftable exceeds {MAX_REFTABLE_REFS} ref records"
            )));
        }
        let prefix_len_u64 = read_reftable_varint(bytes, &mut pos)?;
        let suffix_and_type = read_reftable_varint(bytes, &mut pos)?;
        let prefix_len = usize::try_from(prefix_len_u64)
            .map_err(|_| VcsError::Io("reftable prefix length overflow".to_owned()))?;
        let suffix_len = usize::try_from(suffix_and_type >> 3)
            .map_err(|_| VcsError::Io("reftable suffix length overflow".to_owned()))?;
        let val_type = (suffix_and_type & 0x07) as u8;

        if prefix_len > prev_key.len()
            || suffix_len > MAX_REF_NAME_BYTES
            || prefix_len.saturating_add(suffix_len) > MAX_REF_NAME_BYTES
        {
            return Err(VcsError::Io(
                "reftable ref key exceeds bounds or prefix length".to_owned(),
            ));
        }
        let suffix_end = pos
            .checked_add(suffix_len)
            .ok_or_else(|| VcsError::Io("reftable suffix offset overflow".to_owned()))?;
        if suffix_end > records_end {
            return Err(VcsError::Io(
                "reftable ref suffix exceeds block records".to_owned(),
            ));
        }
        let mut key = Vec::with_capacity(prefix_len + suffix_len);
        key.extend_from_slice(&prev_key[..prefix_len]);
        key.extend_from_slice(&bytes[pos..suffix_end]);
        pos = suffix_end;

        let name = String::from_utf8(key.clone())
            .map_err(|_| VcsError::Io("reftable ref name is not valid UTF-8".to_owned()))?;
        if name.is_empty() || name.chars().any(srx_proto::is_invisible_or_control) {
            return Err(VcsError::Io(
                "reftable ref name is empty or contains control or invisible characters".to_owned(),
            ));
        }
        if !prev_key.is_empty() && key <= prev_key {
            return Err(VcsError::Io(
                "reftable ref keys are not strictly increasing".to_owned(),
            ));
        }

        let update_delta = read_reftable_varint(bytes, &mut pos)?;
        let update_index = header
            .min_update_index
            .checked_add(update_delta)
            .ok_or_else(|| VcsError::Io("reftable update_index overflow".to_owned()))?;
        if update_index > header.max_update_index {
            return Err(VcsError::Io(
                "reftable update_index exceeds header max_update_index".to_owned(),
            ));
        }

        let value = match val_type {
            0 => ReftableValue::Deletion,
            1 => ReftableValue::Direct(read_oid(bytes, &mut pos, header.algo, oid_len)?),
            2 => {
                let target = read_oid(bytes, &mut pos, header.algo, oid_len)?;
                let peeled = read_oid(bytes, &mut pos, header.algo, oid_len)?;
                ReftableValue::Peeled { target, peeled }
            }
            3 => {
                let sym_len_u64 = read_reftable_varint(bytes, &mut pos)?;
                let sym_len = usize::try_from(sym_len_u64)
                    .map_err(|_| VcsError::Io("reftable symref length overflow".to_owned()))?;
                if sym_len == 0 || sym_len > MAX_REF_NAME_BYTES {
                    return Err(VcsError::Io(
                        "reftable symref length out of bounds".to_owned(),
                    ));
                }
                let sym_end = pos
                    .checked_add(sym_len)
                    .ok_or_else(|| VcsError::Io("reftable symref offset overflow".to_owned()))?;
                if sym_end > records_end {
                    return Err(VcsError::Io(
                        "reftable symref exceeds block records".to_owned(),
                    ));
                }
                let target = std::str::from_utf8(&bytes[pos..sym_end])
                    .map_err(|_| {
                        VcsError::Io("reftable symref target is not valid UTF-8".to_owned())
                    })?
                    .to_owned();
                if target.chars().any(srx_proto::is_invisible_or_control) {
                    return Err(VcsError::Io(
                        "reftable symref target contains control or invisible characters"
                            .to_owned(),
                    ));
                }
                pos = sym_end;
                ReftableValue::Symref(target)
            }
            other => {
                return Err(VcsError::Io(format!(
                    "unsupported reftable value type: {other}"
                )));
            }
        };
        if pos > records_end {
            return Err(VcsError::Io(
                "reftable ref record value exceeds block boundary".to_owned(),
            ));
        }

        refs.push(ReftableRefRecord {
            name,
            update_index,
            value,
        });
        prev_key = key;
    }

    Ok(())
}

/// Parses a single Git binary reftable `.ref` file into header metadata and ref records.
pub fn parse_reftable_bytes(bytes: &[u8]) -> Result<ReftableTable, VcsError> {
    if bytes.len() > MAX_REFTABLE_BYTES {
        return Err(VcsError::Io(format!(
            "reftable size {} exceeds {MAX_REFTABLE_BYTES} bytes",
            bytes.len()
        )));
    }
    let (header, header_len, oid_len) = parse_header(bytes)?;
    let footer_len = header_len + FOOTER_TAIL_LEN;
    if bytes.len() < header_len + footer_len {
        return Err(VcsError::Io(
            "reftable file shorter than header and footer".to_owned(),
        ));
    }
    let footer_start = bytes.len() - footer_len;
    if bytes.get(footer_start..footer_start + header_len) != bytes.get(0..header_len) {
        return Err(VcsError::Io(
            "reftable footer header copy mismatch".to_owned(),
        ));
    }
    let data_end = footer_start;
    let footer_tail = bytes
        .get(footer_start + header_len..footer_start + footer_len)
        .ok_or_else(|| VcsError::Io("reftable footer tail truncated".to_owned()))?;
    let ref_index_pos = read_u64_be(&footer_tail[0..8])?;
    let obj_pos = read_u64_be(&footer_tail[8..16])? >> 5;
    let obj_index_pos = read_u64_be(&footer_tail[16..24])?;
    let log_pos = read_u64_be(&footer_tail[24..32])?;
    let log_index_pos = read_u64_be(&footer_tail[32..40])?;
    let mut ref_section_end = data_end;
    for off_u64 in [
        ref_index_pos,
        obj_pos,
        obj_index_pos,
        log_pos,
        log_index_pos,
    ] {
        if off_u64 == 0 {
            continue;
        }
        let off = usize::try_from(off_u64)
            .map_err(|_| VcsError::Io("reftable footer section offset overflow".to_owned()))?;
        if off < header_len || off > data_end {
            return Err(VcsError::Io(
                "reftable footer section offset out of bounds".to_owned(),
            ));
        }
        ref_section_end = ref_section_end.min(off);
    }

    let mut refs = Vec::new();
    let mut block_start = 0usize;

    while block_start < ref_section_end {
        let pos = if block_start == 0 {
            header_len
        } else {
            block_start
        };
        if pos >= ref_section_end || pos + 4 > ref_section_end {
            break;
        }
        let block_type = bytes[pos];
        let block_len = read_u24_be(&bytes[pos + 1..pos + 4])?;
        if block_type == 0 {
            if bytes[pos..ref_section_end].iter().any(|&b| b != 0) {
                return Err(VcsError::Io(
                    "non-zero trailing bytes after reftable padding".to_owned(),
                ));
            }
            break;
        }
        if block_type == b'g' {
            break;
        }
        if block_len == 0 {
            return Err(VcsError::Io("reftable block has zero length".to_owned()));
        }
        let block_end = if block_start == 0 {
            block_len
        } else {
            block_start
                .checked_add(block_len)
                .ok_or_else(|| VcsError::Io("reftable block offset overflow".to_owned()))?
        };
        if block_end <= pos + 4 || block_end > ref_section_end {
            return Err(VcsError::Io(
                "reftable block length exceeds table bounds".to_owned(),
            ));
        }

        match block_type {
            b'r' => {
                parse_ref_block(bytes, pos + 4, block_end, &header, oid_len, &mut refs)?;
            }
            b'i' | b'o' => {}
            _ => {
                return Err(VcsError::Io(format!(
                    "unsupported reftable block type byte: {block_type:#x}"
                )));
            }
        }

        let next = if header.block_size > 0 {
            let bs = header.block_size as usize;
            let rem = block_end % bs;
            let aligned = if rem == 0 {
                block_end
            } else {
                block_end
                    .checked_add(bs - rem)
                    .ok_or_else(|| VcsError::Io("reftable block alignment overflow".to_owned()))?
            };
            aligned.min(ref_section_end)
        } else {
            block_end
        };
        if next > block_end && bytes[block_end..next].iter().any(|&b| b != 0) {
            return Err(VcsError::Io(
                "non-zero bytes in reftable block alignment padding".to_owned(),
            ));
        }
        if next <= block_start {
            return Err(VcsError::Io(
                "reftable block scanner failed to advance".to_owned(),
            ));
        }
        block_start = next;
    }

    Ok(ReftableTable { header, refs })
}

fn read_regular_bounded(path: &Path, max_bytes: u64, label: &str) -> Result<Vec<u8>, VcsError> {
    let pre = fs::symlink_metadata(path)
        .map_err(|e| VcsError::Io(format!("cannot stat {label}: {e}")))?;
    if pre.file_type().is_symlink() || !pre.file_type().is_file() {
        return Err(VcsError::Io(format!(
            "{label} must be a regular non-symlink file"
        )));
    }
    if pre.len() > max_bytes {
        return Err(VcsError::Io(format!(
            "{label} exceeds {max_bytes}-byte limit"
        )));
    }
    #[cfg(unix)]
    let file = {
        use std::os::unix::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .read(true)
            .custom_flags(srx_sys::UNIX_O_NOFOLLOW | srx_sys::UNIX_O_NONBLOCK)
            .open(path)
            .map_err(|e| VcsError::Io(format!("cannot open {label}: {e}")))?
    };
    #[cfg(not(unix))]
    let file =
        fs::File::open(path).map_err(|e| VcsError::Io(format!("cannot open {label}: {e}")))?;
    let meta = file
        .metadata()
        .map_err(|e| VcsError::Io(format!("cannot inspect {label}: {e}")))?;
    if !meta.file_type().is_file() || meta.len() > max_bytes {
        return Err(VcsError::Io(format!(
            "{label} changed or exceeds {max_bytes}-byte limit"
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if pre.dev() != meta.dev() || pre.ino() != meta.ino() {
            return Err(VcsError::Io(format!(
                "{label} changed between stat and open"
            )));
        }
    }
    let mut out = Vec::new();
    file.take(max_bytes + 1)
        .read_to_end(&mut out)
        .map_err(|e| VcsError::Io(format!("cannot read {label}: {e}")))?;
    if out.len() as u64 > max_bytes {
        return Err(VcsError::Io(format!(
            "{label} exceeded {max_bytes}-byte limit during read"
        )));
    }
    Ok(out)
}

impl ReftableStack {
    /// Builds a validated stack from already-parsed tables ordered oldest to newest.
    pub fn from_tables(tables: Vec<ReftableTable>) -> Result<Self, VcsError> {
        if tables.len() > MAX_REFTABLE_TABLES {
            return Err(VcsError::Io(format!(
                "reftable stack exceeds {MAX_REFTABLE_TABLES} tables"
            )));
        }
        let algo = tables
            .first()
            .map(|t| t.header.algo)
            .unwrap_or(RepoHashAlgo::Sha1);
        let mut total_refs = 0usize;
        for table in &tables {
            if table.header.algo != algo {
                return Err(VcsError::HashAlgoMismatch {
                    expected: algo,
                    found: table.header.algo,
                });
            }
            total_refs = total_refs
                .checked_add(table.refs.len())
                .ok_or_else(|| VcsError::Io("reftable stack ref count overflow".to_owned()))?;
            if total_refs > MAX_REFTABLE_STACK_REFS {
                return Err(VcsError::Io(format!(
                    "reftable stack exceeds {MAX_REFTABLE_STACK_REFS} ref records"
                )));
            }
        }
        Ok(Self { algo, tables })
    }

    /// Loads a validated reftable stack from a `.git/reftable` directory.
    pub fn load_from_reftable_dir(reftable_dir: &Path) -> Result<Self, VcsError> {
        let dir_meta = fs::symlink_metadata(reftable_dir)
            .map_err(|e| VcsError::Io(format!("cannot stat reftable dir: {e}")))?;
        if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
            return Err(VcsError::Io(
                "reftable directory must be a non-symlink directory".to_owned(),
            ));
        }

        let list_path = reftable_dir.join("tables.list");
        let list_bytes =
            read_regular_bounded(&list_path, MAX_TABLES_LIST_BYTES, "reftable tables.list")?;
        let list_text = String::from_utf8(list_bytes)
            .map_err(|_| VcsError::Io("reftable tables.list is not valid UTF-8".to_owned()))?;
        if list_text
            .chars()
            .any(|c| srx_proto::is_invisible_or_control(c) && !matches!(c, '\n' | '\r'))
        {
            return Err(VcsError::Io(
                "reftable tables.list contains control or invisible characters".to_owned(),
            ));
        }

        let mut tables = Vec::new();
        let mut seen_names = std::collections::BTreeSet::new();
        let mut total_bytes = 0usize;
        let mut total_refs = 0usize;
        for raw_line in list_text.lines() {
            let name = raw_line.trim();
            if name.is_empty() {
                continue;
            }
            if tables.len() >= MAX_REFTABLE_TABLES {
                return Err(VcsError::Io(format!(
                    "reftable tables.list exceeds {MAX_REFTABLE_TABLES} entries"
                )));
            }
            if name.len() > 255
                || name.starts_with('.')
                || name.contains("..")
                || !name.ends_with(".ref")
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
            {
                return Err(VcsError::Io(format!(
                    "invalid reftable entry name in tables.list: {name}"
                )));
            }
            if !seen_names.insert(name.to_ascii_lowercase()) {
                return Err(VcsError::Io(format!(
                    "duplicate reftable entry in tables.list: {name}"
                )));
            }
            let table_path = reftable_dir.join(name);
            let bytes =
                read_regular_bounded(&table_path, MAX_REFTABLE_BYTES as u64, "reftable .ref")?;
            total_bytes = total_bytes
                .checked_add(bytes.len())
                .ok_or_else(|| VcsError::Io("reftable stack byte size overflow".to_owned()))?;
            if total_bytes > MAX_REFTABLE_STACK_BYTES {
                return Err(VcsError::Io(format!(
                    "reftable stack exceeds {MAX_REFTABLE_STACK_BYTES} bytes"
                )));
            }
            let table = parse_reftable_bytes(&bytes)?;
            total_refs = total_refs
                .checked_add(table.refs.len())
                .ok_or_else(|| VcsError::Io("reftable stack ref count overflow".to_owned()))?;
            if total_refs > MAX_REFTABLE_STACK_REFS {
                return Err(VcsError::Io(format!(
                    "reftable stack exceeds {MAX_REFTABLE_STACK_REFS} ref records"
                )));
            }
            tables.push(table);
        }

        Self::from_tables(tables)
    }

    /// Returns the repository hash algorithm shared by all tables in this stack.
    pub const fn algo(&self) -> RepoHashAlgo {
        self.algo
    }

    /// Returns the latest raw record value matching `ref_name`, or `None` if absent.
    pub fn resolve_raw(&self, ref_name: &str) -> Option<&ReftableValue> {
        for table in self.tables.iter().rev() {
            for record in table.refs.iter().rev() {
                if record.name == ref_name {
                    return Some(&record.value);
                }
            }
        }
        None
    }

    /// Resolves `ref_name` across the stack, following symbolic references and peeling tags.
    pub fn resolve_ref(&self, ref_name: &str) -> Result<Option<Oid>, VcsError> {
        if ref_name != "HEAD" {
            validate_ref_name(ref_name, "ref_name")?;
        }
        let mut current = ref_name.to_owned();
        for _ in 0..MAX_SYMREF_DEPTH {
            let Some(value) = self.resolve_raw(&current) else {
                return Ok(None);
            };
            match value {
                ReftableValue::Deletion => return Ok(None),
                ReftableValue::Direct(oid) => return Ok(Some(*oid)),
                ReftableValue::Peeled { peeled, .. } => return Ok(Some(*peeled)),
                ReftableValue::Symref(target) => {
                    if target != "HEAD" {
                        validate_ref_name(target, "symref_target")?;
                    }
                    current = target.clone();
                }
            }
        }
        Err(VcsError::Io(
            "reftable symref cycle or depth limit exceeded".to_owned(),
        ))
    }
}

/// Summary produced by [`verify_git3_reftable_roundtrip`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReftableSelfCheckReport {
    pub version: u8,
    pub algo: RepoHashAlgo,
    pub ref_count: usize,
    pub head_oid_hex: String,
}

fn encode_varint(mut val: u64, out: &mut Vec<u8>) {
    let mut buf = [0u8; 10];
    let mut n = 0usize;
    buf[n] = (val & 0x7f) as u8;
    n += 1;
    while val > 0x7f {
        val = (val >> 7) - 1;
        buf[n] = 0x80 | ((val & 0x7f) as u8);
        n += 1;
    }
    for i in (0..n).rev() {
        out.push(buf[i]);
    }
}

fn encode_single_block_reftable(
    version: u8,
    algo: RepoHashAlgo,
    block_size: u32,
    min_update: u64,
    max_update: u64,
    entries: &[(&str, u64, ReftableValue)],
) -> Vec<u8> {
    let mut header = Vec::with_capacity(V2_HEADER_LEN);
    header.extend_from_slice(REFTABLE_MAGIC);
    header.push(version);
    let bs = block_size.to_be_bytes();
    header.extend_from_slice(&bs[1..4]);
    header.extend_from_slice(&min_update.to_be_bytes());
    header.extend_from_slice(&max_update.to_be_bytes());
    if version == 2 {
        match algo {
            RepoHashAlgo::Sha1 => header.extend_from_slice(b"sha1"),
            RepoHashAlgo::Sha256 => header.extend_from_slice(b"s256"),
        }
    }

    let mut records = Vec::new();
    let mut prev: Vec<u8> = Vec::new();
    for (name, update_index, value) in entries {
        let key = name.as_bytes();
        let prefix_len = prev
            .iter()
            .zip(key.iter())
            .take_while(|(a, b)| a == b)
            .count();
        let suffix = &key[prefix_len..];
        let val_type: u64 = match value {
            ReftableValue::Deletion => 0,
            ReftableValue::Direct(_) => 1,
            ReftableValue::Peeled { .. } => 2,
            ReftableValue::Symref(_) => 3,
        };
        encode_varint(prefix_len as u64, &mut records);
        encode_varint(((suffix.len() as u64) << 3) | val_type, &mut records);
        records.extend_from_slice(suffix);
        encode_varint(update_index.saturating_sub(min_update), &mut records);
        match value {
            ReftableValue::Deletion => {}
            ReftableValue::Direct(oid) => records.extend_from_slice(oid.as_bytes()),
            ReftableValue::Peeled { target, peeled } => {
                records.extend_from_slice(target.as_bytes());
                records.extend_from_slice(peeled.as_bytes());
            }
            ReftableValue::Symref(target) => {
                encode_varint(target.len() as u64, &mut records);
                records.extend_from_slice(target.as_bytes());
            }
        }
        prev = key.to_vec();
    }

    let block_len = header.len() + 4 + records.len() + 2;
    let mut out = header.clone();
    out.push(b'r');
    let bl = (block_len as u32).to_be_bytes();
    out.extend_from_slice(&bl[1..4]);
    out.extend_from_slice(&records);
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&header);
    out.extend_from_slice(&[0u8; FOOTER_TAIL_LEN]);
    out
}

/// Runs an in-memory Git 3.0 reftable `v2` (`s256`) encode, parse, and symref resolution check.
pub fn verify_git3_reftable_roundtrip() -> Result<ReftableSelfCheckReport, VcsError> {
    let expected_oid = Oid::from_slice(RepoHashAlgo::Sha256, &[0xABu8; 32])
        .ok_or_else(|| VcsError::Io("invalid self-test sha256 oid".to_owned()))?;
    let entries = [
        (
            "HEAD",
            1,
            ReftableValue::Symref("refs/heads/main".to_owned()),
        ),
        ("refs/heads/main", 1, ReftableValue::Direct(expected_oid)),
    ];
    let bytes = encode_single_block_reftable(2, RepoHashAlgo::Sha256, 0, 1, 1, &entries);
    let table = parse_reftable_bytes(&bytes)?;
    if table.header.version != ReftableVersion::V2Sha256
        || table.header.algo != RepoHashAlgo::Sha256
    {
        return Err(VcsError::Io(
            "reftable self-check header mismatch".to_owned(),
        ));
    }
    let ref_count = table.refs.len();
    let stack = ReftableStack::from_tables(vec![table])?;
    let resolved = stack.resolve_ref("HEAD")?;
    if resolved != Some(expected_oid) {
        return Err(VcsError::Io(
            "reftable self-check HEAD resolution mismatch".to_owned(),
        ));
    }
    Ok(ReftableSelfCheckReport {
        version: 2,
        algo: RepoHashAlgo::Sha256,
        ref_count,
        head_oid_hex: crate::runner::oid_to_hex(&expected_oid),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_test_reftable(
        version: u8,
        algo: RepoHashAlgo,
        block_size: u32,
        min_update: u64,
        max_update: u64,
        entries: &[(&str, u64, ReftableValue)],
    ) -> Vec<u8> {
        encode_single_block_reftable(version, algo, block_size, min_update, max_update, entries)
    }

    #[test]
    fn verify_git3_reftable_roundtrip_passes() -> Result<(), VcsError> {
        let rep = verify_git3_reftable_roundtrip()?;
        assert_eq!(rep.version, 2);
        assert_eq!(rep.algo, RepoHashAlgo::Sha256);
        assert_eq!(rep.ref_count, 2);
        assert_eq!(rep.head_oid_hex.len(), 64);
        assert!(rep.head_oid_hex.chars().all(|c| c.is_ascii_hexdigit()));
        Ok(())
    }

    fn sha1(byte: u8) -> Result<Oid, VcsError> {
        Oid::from_slice(RepoHashAlgo::Sha1, &[byte; 20])
            .ok_or_else(|| VcsError::Io("invalid test sha1 oid".to_owned()))
    }

    fn sha256(byte: u8) -> Result<Oid, VcsError> {
        Oid::from_slice(RepoHashAlgo::Sha256, &[byte; 32])
            .ok_or_else(|| VcsError::Io("invalid test sha256 oid".to_owned()))
    }

    #[test]
    fn parses_v1_sha1_prefix_compressed_refs_and_peeled_tags() -> Result<(), VcsError> {
        let a = sha1(0x11)?;
        let m = sha1(0x22)?;
        let t = sha1(0x33)?;
        let p = sha1(0x44)?;
        let entries = [
            ("refs/heads/alpha", 1, ReftableValue::Direct(a)),
            ("refs/heads/main", 2, ReftableValue::Direct(m)),
            (
                "refs/tags/v1.0",
                2,
                ReftableValue::Peeled {
                    target: t,
                    peeled: p,
                },
            ),
        ];
        let raw = encode_test_reftable(1, RepoHashAlgo::Sha1, 4096, 1, 2, &entries);
        let table = parse_reftable_bytes(&raw)?;
        assert_eq!(table.header.version, ReftableVersion::V1Sha1);
        assert_eq!(table.header.algo, RepoHashAlgo::Sha1);
        assert_eq!(table.refs.len(), 3);
        let stack = ReftableStack::from_tables(vec![table])?;
        assert_eq!(stack.resolve_ref("refs/heads/alpha")?, Some(a));
        assert_eq!(stack.resolve_ref("refs/heads/main")?, Some(m));
        assert_eq!(stack.resolve_ref("refs/tags/v1.0")?, Some(p));
        Ok(())
    }

    #[test]
    fn parses_v2_sha256_reftable_and_resolves_symrefs() -> Result<(), VcsError> {
        let m = sha256(0xab)?;
        let entries = [
            (
                "HEAD",
                5,
                ReftableValue::Symref("refs/heads/main".to_owned()),
            ),
            ("refs/heads/main", 5, ReftableValue::Direct(m)),
        ];
        let raw = encode_test_reftable(2, RepoHashAlgo::Sha256, 0, 5, 5, &entries);
        let table = parse_reftable_bytes(&raw)?;
        assert_eq!(table.header.version, ReftableVersion::V2Sha256);
        assert_eq!(table.header.algo, RepoHashAlgo::Sha256);
        let stack = ReftableStack::from_tables(vec![table])?;
        assert_eq!(stack.resolve_ref("HEAD")?, Some(m));
        Ok(())
    }

    #[test]
    fn resolves_multi_table_stack_shadowing_and_deletions_from_dir() -> Result<(), VcsError> {
        let dir = std::env::temp_dir().join(format!(
            "srx-reftable-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        fs::create_dir_all(&dir).map_err(|e| VcsError::Io(e.to_string()))?;

        let old_m = sha1(0x01)?;
        let old_o = sha1(0x02)?;
        let new_m = sha1(0x09)?;
        let t1 = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            1,
            2,
            &[
                ("refs/heads/main", 1, ReftableValue::Direct(old_m)),
                ("refs/heads/old", 2, ReftableValue::Direct(old_o)),
            ],
        );
        let t2 = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            3,
            4,
            &[
                ("refs/heads/main", 3, ReftableValue::Direct(new_m)),
                ("refs/heads/old", 4, ReftableValue::Deletion),
            ],
        );
        fs::write(dir.join("0001.ref"), &t1).map_err(|e| VcsError::Io(e.to_string()))?;
        fs::write(dir.join("0002.ref"), &t2).map_err(|e| VcsError::Io(e.to_string()))?;
        fs::write(dir.join("tables.list"), "0001.ref\n0002.ref\n")
            .map_err(|e| VcsError::Io(e.to_string()))?;

        let stack = ReftableStack::load_from_reftable_dir(&dir)?;
        assert_eq!(stack.resolve_ref("refs/heads/main")?, Some(new_m));
        assert_eq!(stack.resolve_ref("refs/heads/old")?, None);

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn rejects_symref_cycles_and_malformed_reftables() -> Result<(), VcsError> {
        assert!(parse_reftable_bytes(b"NOPE").is_err());
        assert!(parse_reftable_bytes(b"REFT\x09").is_err());
        let mut bad_magic = encode_test_reftable(1, RepoHashAlgo::Sha1, 0, 1, 1, &[]);
        bad_magic[0] = b'X';
        assert!(parse_reftable_bytes(&bad_magic).is_err());

        let loop_raw = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            1,
            1,
            &[
                (
                    "refs/heads/a",
                    1,
                    ReftableValue::Symref("refs/heads/b".to_owned()),
                ),
                (
                    "refs/heads/b",
                    1,
                    ReftableValue::Symref("refs/heads/a".to_owned()),
                ),
            ],
        );
        let stack = ReftableStack::from_tables(vec![parse_reftable_bytes(&loop_raw)?])?;
        assert!(stack.resolve_ref("refs/heads/a").is_err());
        Ok(())
    }

    #[test]
    fn rejects_reftable_invariant_violations_and_bad_tables_list() -> Result<(), VcsError> {
        let oid = sha1(0x55)?;

        // update_index > max_update_index
        let bad_idx = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            1,
            2,
            &[("refs/heads/main", 3, ReftableValue::Direct(oid))],
        );
        assert!(parse_reftable_bytes(&bad_idx).is_err());

        // duplicate or out-of-order ref keys within one block
        let dup_keys = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            1,
            2,
            &[
                ("refs/heads/main", 1, ReftableValue::Direct(oid)),
                ("refs/heads/main", 2, ReftableValue::Direct(oid)),
            ],
        );
        assert!(parse_reftable_bytes(&dup_keys).is_err());
        let ooo_keys = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            1,
            2,
            &[
                ("refs/heads/z", 1, ReftableValue::Direct(oid)),
                ("refs/heads/a", 2, ReftableValue::Direct(oid)),
            ],
        );
        assert!(parse_reftable_bytes(&ooo_keys).is_err());

        // control/BiDi chars in ref name and symref target
        let bidi_name = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            1,
            1,
            &[("refs/heads/a\u{202E}b", 1, ReftableValue::Direct(oid))],
        );
        assert!(parse_reftable_bytes(&bidi_name).is_err());
        let bidi_sym = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            1,
            1,
            &[(
                "HEAD",
                1,
                ReftableValue::Symref("refs/heads/a\u{202E}b".to_owned()),
            )],
        );
        assert!(parse_reftable_bytes(&bidi_sym).is_err());

        // block_size smaller than header
        let small_bs = encode_test_reftable(1, RepoHashAlgo::Sha1, 8, 1, 1, &[]);
        assert!(parse_reftable_bytes(&small_bs).is_err());

        // zero-length 'r' block
        let mut zero_len = encode_test_reftable(1, RepoHashAlgo::Sha1, 0, 1, 1, &[]);
        zero_len[V1_HEADER_LEN] = b'r';
        zero_len[V1_HEADER_LEN + 1] = 0;
        zero_len[V1_HEADER_LEN + 2] = 0;
        zero_len[V1_HEADER_LEN + 3] = 0;
        assert!(parse_reftable_bytes(&zero_len).is_err());

        // non-zero trailing byte after block_type == 0 padding
        let mut header = Vec::with_capacity(V1_HEADER_LEN);
        header.extend_from_slice(REFTABLE_MAGIC);
        header.push(1);
        header.extend_from_slice(&[0, 0, 0]);
        header.extend_from_slice(&1u64.to_be_bytes());
        header.extend_from_slice(&1u64.to_be_bytes());
        let mut bad_pad = header.clone();
        bad_pad.extend_from_slice(&[0, 0, 0, 0, 0x01]);
        bad_pad.extend_from_slice(&header);
        bad_pad.extend_from_slice(&[0u8; FOOTER_TAIL_LEN]);
        assert!(parse_reftable_bytes(&bad_pad).is_err());

        // duplicate/case-aliased entries and unsafe filenames in tables.list
        let dir = std::env::temp_dir().join(format!(
            "srx-reftable-bad-list-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        fs::create_dir_all(&dir).map_err(|e| VcsError::Io(e.to_string()))?;
        let t1 = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            0,
            1,
            1,
            &[("refs/heads/main", 1, ReftableValue::Direct(oid))],
        );
        fs::write(dir.join("0001.ref"), &t1).map_err(|e| VcsError::Io(e.to_string()))?;
        for bad_list in ["0001.ref\n0001.REF\n", "C:evil.ref\n", ".hidden.ref\n"] {
            fs::write(dir.join("tables.list"), bad_list)
                .map_err(|e| VcsError::Io(e.to_string()))?;
            assert!(ReftableStack::load_from_reftable_dir(&dir).is_err());
        }
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn parses_unpadded_ref_block_followed_by_log_section_and_rejects_bad_footer_offset()
    -> Result<(), VcsError> {
        let oid = sha1(0x77)?;
        let base = encode_test_reftable(
            1,
            RepoHashAlgo::Sha1,
            4096,
            1,
            1,
            &[("refs/heads/main", 1, ReftableValue::Direct(oid))],
        );
        let footer_len = V1_HEADER_LEN + FOOTER_TAIL_LEN;
        let ref_end = base.len() - footer_len;
        assert!(ref_end < 4096);

        let log_block = [
            b'g', 0x00, 0x00, 0x0c, 0x78, 0xda, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00,
        ];
        let mut with_log = Vec::with_capacity(base.len() + log_block.len());
        with_log.extend_from_slice(&base[..ref_end]);
        with_log.extend_from_slice(&log_block);
        let footer_start = with_log.len();
        with_log.extend_from_slice(&base[ref_end..]);
        let log_pos_off = footer_start + V1_HEADER_LEN + 24;
        with_log[log_pos_off..log_pos_off + 8].copy_from_slice(&(ref_end as u64).to_be_bytes());

        let parsed = parse_reftable_bytes(&with_log)?;
        assert_eq!(parsed.refs.len(), 1);
        assert_eq!(parsed.refs[0].name, "refs/heads/main");
        assert_eq!(parsed.refs[0].value, ReftableValue::Direct(oid));

        // Corrupt log_position past footer_start and confirm fail-closed rejection.
        let mut bad_footer = with_log;
        bad_footer[log_pos_off..log_pos_off + 8]
            .copy_from_slice(&((footer_start + 1) as u64).to_be_bytes());
        assert!(parse_reftable_bytes(&bad_footer).is_err());
        Ok(())
    }
}
