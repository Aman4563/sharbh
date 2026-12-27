//! Zero-`ort` embedding trait seam and offline deterministic embedder (`ADR-0034`).
//!
//! Keeps `srx-index` (`L2`) and `srx-drive` (`L3`) decoupled from `srx-onnx` (`L4`).

use sha2::{Digest, Sha256};
use thiserror::Error;

/// Dimension of `BAAI/bge-small-en-v1.5` embeddings.
pub const BGE_SMALL_DIM: usize = 384;

/// Maximum UTF-8 byte size accepted by [`OfflineEmbedder::embed_text`].
pub const MAX_EMBED_INPUT_BYTES: usize = 256 * 1024;

const DEFAULT_EMBED_MODEL_ID: &str = "BAAI/bge-small-en-v1.5";
const DEFAULT_EMBED_MODEL_LICENSE: &str = "MIT";

/// Errors emitted by embedding providers attached to `srx-index`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EmbedError {
    #[error("model weights are absent for {model_id}")]
    WeightsMissing { model_id: &'static str },
    #[error("embedding input size {bytes} exceeds maximum of {max_bytes} bytes")]
    InputTooLarge { bytes: usize, max_bytes: usize },
    #[error("embedding provider failed: {0}")]
    Provider(String),
}

/// First-party embedding trait isolating `srx-index` from `srx-onnx` and `ort`.
pub trait EmbeddingProvider: Send + Sync {
    fn model_id(&self) -> &'static str;
    fn model_license(&self) -> &'static str;
    fn embedding_dim(&self) -> usize;
    fn is_available(&self) -> bool;
    fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbedError>;
}

/// Offline mode selector for [`OfflineEmbedder`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfflineEmbedderMode {
    /// Returns [`EmbedError::WeightsMissing`] so `srx-index` degrades to FTS5.
    Unavailable,
    /// Computes deterministic 384-dim L2-normalized feature-hashed vectors offline.
    DeterministicHash384,
}

/// Pure-Rust offline embedding adapter implementing [`EmbeddingProvider`].
#[derive(Debug, Clone, Copy)]
pub struct OfflineEmbedder {
    mode: OfflineEmbedderMode,
}

impl OfflineEmbedder {
    /// Creates an embedder with the given offline mode.
    pub const fn new(mode: OfflineEmbedderMode) -> Self {
        Self { mode }
    }

    /// Creates an unavailable embedder that triggers FTS5-only degradation.
    pub const fn unavailable() -> Self {
        Self::new(OfflineEmbedderMode::Unavailable)
    }

    /// Creates a deterministic pure-Rust 384-dim embedder for offline hybrid RRF tests.
    pub const fn deterministic_hash384() -> Self {
        Self::new(OfflineEmbedderMode::DeterministicHash384)
    }
}

impl EmbeddingProvider for OfflineEmbedder {
    fn model_id(&self) -> &'static str {
        DEFAULT_EMBED_MODEL_ID
    }

    fn model_license(&self) -> &'static str {
        DEFAULT_EMBED_MODEL_LICENSE
    }

    fn embedding_dim(&self) -> usize {
        BGE_SMALL_DIM
    }

    fn is_available(&self) -> bool {
        matches!(self.mode, OfflineEmbedderMode::DeterministicHash384)
    }

    fn embed_text(&self, text: &str) -> Result<Vec<f32>, EmbedError> {
        match self.mode {
            OfflineEmbedderMode::Unavailable => Err(EmbedError::WeightsMissing {
                model_id: self.model_id(),
            }),
            OfflineEmbedderMode::DeterministicHash384 => {
                if text.len() > MAX_EMBED_INPUT_BYTES {
                    return Err(EmbedError::InputTooLarge {
                        bytes: text.len(),
                        max_bytes: MAX_EMBED_INPUT_BYTES,
                    });
                }
                Ok(hash_embed_384(text))
            }
        }
    }
}

fn compute_sha256(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn hash_embed_384(text: &str) -> Vec<f32> {
    let mut vec = vec![0.0_f32; BGE_SMALL_DIM];
    let mut token_count = 0usize;
    for raw in text.split(|c: char| !c.is_alphanumeric() && c != '_') {
        let token = raw.to_ascii_lowercase();
        if token.is_empty() {
            continue;
        }
        token_count += 1;
        let h = compute_sha256(token.as_bytes());
        let bucket = u16::from_le_bytes([h[0], h[1]]) as usize % BGE_SMALL_DIM;
        let sign = if h[2] & 1 == 0 { 1.0_f32 } else { -1.0_f32 };
        vec[bucket] += sign;
    }
    if token_count == 0 {
        vec[0] = 1.0_f32;
        return vec;
    }
    let norm_sq: f64 = vec.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
    let norm = norm_sq.sqrt();
    if norm.is_finite() && norm > f64::from(f32::MIN_POSITIVE) {
        for v in &mut vec {
            *v = (f64::from(*v) / norm) as f32;
        }
    } else {
        vec[0] = 1.0_f32;
    }
    vec
}
