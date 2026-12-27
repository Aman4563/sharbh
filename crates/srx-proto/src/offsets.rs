//! Typed coordinate offset newtypes (`ADR-0004`).

use serde::{Deserialize, Serialize};

/// UTF-8 byte offset from the start of a text buffer.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct ByteOffset(pub u64);

/// Unicode scalar value (`char`) offset from the start of a text buffer.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct CharOffset(pub u64);

/// UTF-16 code-unit offset for LSP position interoperability.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct Utf16UnitOffset(pub u64);

/// Monotonic buffer revision counter for compare-and-swap edits.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct BufferRev(pub u64);

/// Typed coordinate span within one buffer revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByteSpan {
    pub start: ByteOffset,
    pub end: ByteOffset,
    pub rev: BufferRev,
}

impl ByteSpan {
    /// Returns true when the span start does not exceed its end.
    pub const fn is_valid(self) -> bool {
        self.start.0 <= self.end.0
    }
}

/// Negotiated LSP character-position encoding (`ADR-0004`, `ADR-0035`).
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PositionEncoding {
    Utf8 = 1,
    #[default]
    Utf16 = 2,
    Utf32 = 3,
}

impl PositionEncoding {
    /// Returns the official LSP `positionEncoding` string value.
    pub const fn as_lsp_str(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Utf16 => "utf-16",
            Self::Utf32 => "utf-32",
        }
    }

    /// Parses an LSP `positionEncoding` string value.
    pub fn from_lsp_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "utf-8" | "utf8" => Some(Self::Utf8),
            "utf-16" | "utf16" => Some(Self::Utf16),
            "utf-32" | "utf32" => Some(Self::Utf32),
            _ => None,
        }
    }
}

/// Zero-based LSP line and character position interpreted under [`PositionEncoding`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LspPosition {
    pub line: u32,
    pub character: u32,
}

/// Zero-based half-open LSP range interpreted under [`PositionEncoding`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LspRange {
    pub start: LspPosition,
    pub end: LspPosition,
}
