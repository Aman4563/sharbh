#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Two-slot volatile KV-cache arena for the native pure-Rust GQA decoder.
//!
//! Preallocates per-layer `[1, n_kv_head, capacity, head_dim]` tensors (`F16` on Metal, `F32` on
//! CPU) updated in place via `Tensor::slice_set` to eliminate per-token `Tensor::cat` copies.
//! Provides `O(1)` longest-common-prefix truncation and `Slot 0` / `Slot 1` isolation between
//! `EditPredict` and foreground intents.

use crate::{KvResidencyStats, ModelIntent};
use candle_core::{DType, Device, Tensor};

/// Slot reserved for low-latency `EditPredict` completions (`<= 2K` context).
pub const SLOT_EDIT_PREDICT: usize = 0;

/// Slot reserved for foreground intents (`Quick`, `Standard`, `LocalPrivate`, `Verify`).
pub const SLOT_FOREGROUND: usize = 1;

/// Maximum token capacity for `Slot 0` (`EditPredict`).
pub const SLOT_EDIT_MAX_TOKENS: usize = 2_048;

/// Default foreground token capacity when budget permits.
pub const SLOT_FG_DEFAULT_MAX_TOKENS: usize = 8_192;

/// Hard upper bound for `Slot 1` foreground capacity.
pub const SLOT_FG_MAX_CAP_TOKENS: usize = 14_336;

/// Hard upper bound on transformer layers allowed in a single KV slot.
pub const MAX_KV_LAYERS: usize = 256;

/// Hard safety cap on bytes allocated by a single KV slot (`16 GiB`).
pub const MAX_KV_SLOT_BYTES: u64 = 16 * 1024 * 1024 * 1024;

const INITIAL_SLOT_CAPACITY: usize = 512;
const OVERHEAD_RESERVE_BYTES: u64 = 256 * 1024 * 1024;
const MOE_OVERHEAD_RESERVE_BYTES: u64 = 512 * 1024 * 1024;
const MIN_SLOT_TOKENS: usize = 512;
const KV_QUANT_GROUP_SIZE: usize = 32;
const F16_MAX_FINITE: f32 = 65_504.0;
const F16_Q8_MAX_SCALE: f32 = 515.5;
const F16_Q4_MAX_SCALE: f32 = 8_728.0;

fn kv_quant_groups(head_dim: usize) -> usize {
    if head_dim >= KV_QUANT_GROUP_SIZE && head_dim.is_multiple_of(KV_QUANT_GROUP_SIZE) {
        head_dim / KV_QUANT_GROUP_SIZE
    } else {
        1
    }
}

/// KV-cache element quantization mode for the native GQA arena.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KvQuant {
    /// Native compute dtype (`F16` on Metal, `F32` on CPU).
    #[default]
    Uncompressed,
    /// Symmetric per-32-element-block 8-bit quantization (`U8` shifted by `+128` plus per-block scale).
    Q8_0,
    /// Asymmetric per-32-element-block 4-bit nibble-packed quantization (two 4-bit lanes per `U8` plus per-block scale and min).
    Q4_0,
}

impl KvQuant {
    /// Parses a KV quantization mode string (`q8_0`/`q8` or `q4_0`/`q4`; anything else selects `Uncompressed`).
    pub fn parse_str(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "q8_0" | "q8" => Self::Q8_0,
            "q4_0" | "q4" => Self::Q4_0,
            _ => Self::Uncompressed,
        }
    }
}

/// Selects KV quantization mode from `SRX_LLM_LOCAL_KV_QUANT` (defaults to `Uncompressed`).
pub fn parse_kv_quant_env() -> KvQuant {
    std::env::var("SRX_LLM_LOCAL_KV_QUANT")
        .map(|v| KvQuant::parse_str(&v))
        .unwrap_or(KvQuant::Uncompressed)
}

fn bytes_per_token(
    n_layers: usize,
    n_kv_head: usize,
    head_dim: usize,
    kv_dtype: DType,
    quant: KvQuant,
) -> Option<u64> {
    let n_groups = kv_quant_groups(head_dim) as u64;
    let scale_bytes = kv_dtype.size_in_bytes() as u64;
    let per_vec_bytes: u64 = match quant {
        KvQuant::Uncompressed => (head_dim as u64).checked_mul(scale_bytes)?,
        KvQuant::Q8_0 => (head_dim as u64).checked_add(n_groups.checked_mul(scale_bytes)?)?,
        KvQuant::Q4_0 => ((head_dim / 2) as u64)
            .checked_add(n_groups.checked_mul(2)?.checked_mul(scale_bytes)?)?,
    };
    (2u64)
        .checked_mul(n_layers as u64)?
        .checked_mul(n_kv_head as u64)?
        .checked_mul(per_vec_bytes)
}

fn quantize_q8_0(t: &Tensor, scale_dtype: DType) -> candle_core::Result<(Tensor, Tensor)> {
    let (b, h, s, d) = t.dims4()?;
    let n_groups = kv_quant_groups(d);
    let group_dim = d / n_groups;
    let t_f32 = if t.dtype() == DType::F32 {
        if t.is_contiguous() {
            t.clone()
        } else {
            t.contiguous()?
        }
    } else {
        t.to_dtype(DType::F32)?
    };
    let (t_f32, min_scale, max_scale) = if scale_dtype == DType::F16 {
        (
            t_f32.clamp(-F16_MAX_FINITE, F16_MAX_FINITE)?,
            6.5e-5f32,
            F16_Q8_MAX_SCALE,
        )
    } else {
        (t_f32, 1e-8f32, f32::MAX)
    };
    let t_g = t_f32.reshape((b, h, s, n_groups, group_dim))?;
    let abs_max = t_g.abs()?.max_keepdim(4)?;
    let scale_f32 = abs_max
        .affine(1.0 / 127.0, 0.0)?
        .clamp(min_scale, max_scale)?;
    let q_u8 = t_g
        .broadcast_div(&scale_f32)?
        .round()?
        .clamp(-127.0f32, 127.0f32)?
        .affine(1.0, 128.0)?
        .to_dtype(DType::U8)?
        .reshape((b, h, s, d))?
        .contiguous()?;
    let scale_4d = scale_f32.squeeze(4)?;
    let scale = if scale_dtype == DType::F32 {
        if scale_4d.is_contiguous() {
            scale_4d
        } else {
            scale_4d.contiguous()?
        }
    } else {
        scale_4d.to_dtype(scale_dtype)?.contiguous()?
    };
    Ok((q_u8, scale))
}

fn dequantize_q8_0(q_u8: &Tensor, scale: &Tensor, out_dtype: DType) -> candle_core::Result<Tensor> {
    let (b, h, s, d) = q_u8.dims4()?;
    let n_groups = scale.dim(3)?;
    let centered = q_u8.to_dtype(out_dtype)?.affine(1.0, -128.0)?;
    if n_groups == 1 {
        centered.broadcast_mul(scale)
    } else {
        let group_dim = d / n_groups;
        centered
            .reshape((b, h, s, n_groups, group_dim))?
            .broadcast_mul(&scale.unsqueeze(4)?)?
            .reshape((b, h, s, d))
    }
}

fn quantize_q4_0(t: &Tensor, scale_dtype: DType) -> candle_core::Result<(Tensor, Tensor, Tensor)> {
    let (b, h, s, d) = t.dims4()?;
    if !d.is_multiple_of(2) {
        candle_core::bail!("q4_0 kv requires even head_dim, got {d}");
    }
    let half_d = d / 2;
    let n_groups = kv_quant_groups(d);
    let group_dim = d / n_groups;
    let t_f32 = if t.dtype() == DType::F32 {
        if t.is_contiguous() {
            t.clone()
        } else {
            t.contiguous()?
        }
    } else {
        t.to_dtype(DType::F32)?
    };
    let (t_f32, min_scale, max_scale) = if scale_dtype == DType::F16 {
        (
            t_f32.clamp(-F16_MAX_FINITE, F16_MAX_FINITE)?,
            6.5e-5f32,
            F16_Q4_MAX_SCALE,
        )
    } else {
        (t_f32, 1e-8f32, f32::MAX)
    };
    let t_g = t_f32.reshape((b, h, s, n_groups, group_dim))?;
    let min_f32 = t_g.min_keepdim(4)?;
    let max_f32 = t_g.max_keepdim(4)?;
    let scale_f32 = (max_f32 - &min_f32)?
        .affine(1.0 / 15.0, 0.0)?
        .clamp(min_scale, max_scale)?;
    let q_f32 = t_g
        .broadcast_sub(&min_f32)?
        .broadcast_div(&scale_f32)?
        .round()?
        .clamp(0.0f32, 15.0f32)?;
    let pairs = q_f32.reshape((b, h, s, half_d, 2))?;
    let lo = pairs.narrow(4, 0, 1)?.squeeze(4)?;
    let hi = pairs.narrow(4, 1, 1)?.squeeze(4)?;
    let packed_u8 = (hi.affine(16.0, 0.0)? + lo)?
        .to_dtype(DType::U8)?
        .contiguous()?;
    let scale_4d = scale_f32.squeeze(4)?;
    let min_4d = min_f32.squeeze(4)?;
    let scale = if scale_dtype == DType::F32 {
        if scale_4d.is_contiguous() {
            scale_4d
        } else {
            scale_4d.contiguous()?
        }
    } else {
        scale_4d.to_dtype(scale_dtype)?.contiguous()?
    };
    let min = if scale_dtype == DType::F32 {
        if min_4d.is_contiguous() {
            min_4d
        } else {
            min_4d.contiguous()?
        }
    } else {
        min_4d.to_dtype(scale_dtype)?.contiguous()?
    };
    Ok((packed_u8, scale, min))
}

fn dequantize_q4_0(
    packed_u8: &Tensor,
    scale: &Tensor,
    min: &Tensor,
    out_dtype: DType,
) -> candle_core::Result<Tensor> {
    let (b, h, s, half_d) = packed_u8.dims4()?;
    let d = half_d * 2;
    let n_groups = scale.dim(3)?;
    let group_dim = d / n_groups;
    let p_f32 = packed_u8.to_dtype(DType::F32)?;
    let hi = (p_f32.clone() / 16.0)?.floor()?;
    let lo = (p_f32 - (&hi * 16.0)?)?;
    let pairs = Tensor::cat(&[&lo.unsqueeze(4)?, &hi.unsqueeze(4)?], 4)?;
    let q_g = pairs.reshape((b, h, s, n_groups, group_dim))?;
    let scale_f32 = if scale.dtype() == DType::F32 {
        scale.unsqueeze(4)?
    } else {
        scale.to_dtype(DType::F32)?.unsqueeze(4)?
    };
    let min_f32 = if min.dtype() == DType::F32 {
        min.unsqueeze(4)?
    } else {
        min.to_dtype(DType::F32)?.unsqueeze(4)?
    };
    let deq_f32 = q_g
        .broadcast_mul(&scale_f32)?
        .broadcast_add(&min_f32)?
        .reshape((b, h, s, d))?;
    if out_dtype == DType::F32 {
        Ok(deq_f32)
    } else {
        deq_f32
            .clamp(-F16_MAX_FINITE, F16_MAX_FINITE)?
            .to_dtype(out_dtype)
    }
}

/// Computes a memory-bounded `Slot 1` maximum token count from model geometry and host budget.
pub fn compute_slot1_max_tokens(
    n_layers: usize,
    n_kv_head: usize,
    head_dim: usize,
    kv_dtype: DType,
    weight_bytes: u64,
    budget_bytes: u64,
    model_context_length: usize,
) -> usize {
    compute_slot1_max_tokens_with_quant(
        n_layers,
        n_kv_head,
        head_dim,
        kv_dtype,
        KvQuant::Uncompressed,
        weight_bytes,
        budget_bytes,
        model_context_length,
    )
}

/// Computes a memory-bounded `Slot 1` maximum token count accounting for [`KvQuant`].
#[allow(clippy::too_many_arguments)]
pub fn compute_slot1_max_tokens_with_quant(
    n_layers: usize,
    n_kv_head: usize,
    head_dim: usize,
    kv_dtype: DType,
    quant: KvQuant,
    weight_bytes: u64,
    budget_bytes: u64,
    model_context_length: usize,
) -> usize {
    compute_slot1_max_tokens_for_model(
        n_layers,
        n_kv_head,
        head_dim,
        kv_dtype,
        quant,
        weight_bytes,
        budget_bytes,
        model_context_length,
        false,
    )
}

/// Computes a memory-bounded `Slot 1` maximum token count for dense (`256 MiB`) or MoE (`512 MiB`) models.
#[allow(clippy::too_many_arguments)]
pub fn compute_slot1_max_tokens_for_model(
    n_layers: usize,
    n_kv_head: usize,
    head_dim: usize,
    kv_dtype: DType,
    quant: KvQuant,
    weight_bytes: u64,
    budget_bytes: u64,
    model_context_length: usize,
    is_moe: bool,
) -> usize {
    let model_ctx = model_context_length.max(1);
    let hard_cap = model_ctx.min(SLOT_FG_MAX_CAP_TOKENS);
    let min_tokens = MIN_SLOT_TOKENS.min(hard_cap);

    let Some(bytes_per_tok) = bytes_per_token(n_layers, n_kv_head, head_dim, kv_dtype, quant)
    else {
        return SLOT_FG_DEFAULT_MAX_TOKENS.min(hard_cap);
    };
    if bytes_per_tok == 0 {
        return SLOT_FG_DEFAULT_MAX_TOKENS.min(hard_cap);
    }

    let overhead = if is_moe {
        MOE_OVERHEAD_RESERVE_BYTES
    } else {
        OVERHEAD_RESERVE_BYTES
    };
    let slot0_tokens = SLOT_EDIT_MAX_TOKENS.min(model_ctx) as u64;
    let slot0_bytes = slot0_tokens.saturating_mul(bytes_per_tok);
    let reserved = weight_bytes
        .saturating_add(overhead)
        .saturating_add(slot0_bytes);
    let remaining = budget_bytes.saturating_sub(reserved);
    let fit_tokens = usize::try_from(remaining / bytes_per_tok).unwrap_or(hard_cap);
    fit_tokens.clamp(min_tokens, hard_cap)
}

fn layer_bytes_per_token(
    n_kv_head: usize,
    head_dim: usize,
    kv_dtype: DType,
    quant: KvQuant,
) -> Option<u64> {
    bytes_per_token(1, n_kv_head, head_dim, kv_dtype, quant)
}

fn swa_ring_cap(window: usize, min_window_span: usize, max_tokens: usize) -> usize {
    window
        .saturating_add(crate::fit::SWA_RING_SLACK_TOKENS)
        .max(min_window_span)
        .min(max_tokens)
        .max(1)
}

fn write_ring_tensor(
    buf: &Tensor,
    cap: usize,
    logical_offset: usize,
    src: &Tensor,
) -> candle_core::Result<()> {
    let seq_len = src.dim(2)?;
    if seq_len == 0 {
        return Ok(());
    }
    if cap == 0 || seq_len > cap {
        candle_core::bail!("ring write len {seq_len} exceeds layer capacity {cap}");
    }
    let src_c = if src.is_contiguous() {
        src.clone()
    } else {
        src.contiguous()?
    };
    let start = logical_offset % cap;
    let first = (cap - start).min(seq_len);
    if first == seq_len {
        buf.slice_set(&src_c, 2, start)
    } else {
        let head = src_c.narrow(2, 0, first)?.contiguous()?;
        let tail = src_c.narrow(2, first, seq_len - first)?.contiguous()?;
        buf.slice_set(&head, 2, start)?;
        buf.slice_set(&tail, 2, 0)
    }
}

fn read_ring_tensor(
    buf: &Tensor,
    cap: usize,
    logical_start: usize,
    len: usize,
) -> candle_core::Result<Tensor> {
    if len == 0 || cap == 0 || len > cap {
        candle_core::bail!("ring read len {len} invalid for layer capacity {cap}");
    }
    let start = logical_start % cap;
    let first = (cap - start).min(len);
    if first == len {
        buf.narrow(2, start, len)
    } else {
        let head = buf.narrow(2, start, first)?;
        let tail = buf.narrow(2, 0, len - first)?;
        Tensor::cat(&[&head, &tail], 2)
    }
}

/// Computes a memory-bounded `Slot 1` maximum token count with per-layer SWA ring caps.
#[allow(clippy::too_many_arguments)]
pub fn compute_slot1_max_tokens_for_windows(
    layer_windows: &[Option<usize>],
    n_kv_head: usize,
    head_dim: usize,
    kv_dtype: DType,
    quant: KvQuant,
    weight_bytes: u64,
    budget_bytes: u64,
    model_context_length: usize,
    is_moe: bool,
) -> usize {
    if layer_windows.iter().all(|w| w.is_none_or(|val| val == 0)) {
        return compute_slot1_max_tokens_for_model(
            layer_windows.len(),
            n_kv_head,
            head_dim,
            kv_dtype,
            quant,
            weight_bytes,
            budget_bytes,
            model_context_length,
            is_moe,
        );
    }

    let model_ctx = model_context_length.max(1);
    let hard_cap = model_ctx.min(SLOT_FG_MAX_CAP_TOKENS);
    let min_tokens = MIN_SLOT_TOKENS.min(hard_cap);

    let Some(per_layer_bpt) = layer_bytes_per_token(n_kv_head, head_dim, kv_dtype, quant) else {
        return SLOT_FG_DEFAULT_MAX_TOKENS.min(hard_cap);
    };
    if per_layer_bpt == 0 {
        return SLOT_FG_DEFAULT_MAX_TOKENS.min(hard_cap);
    }

    let overhead = if is_moe {
        MOE_OVERHEAD_RESERVE_BYTES
    } else {
        OVERHEAD_RESERVE_BYTES
    };
    let slot0_max = SLOT_EDIT_MAX_TOKENS.min(model_ctx);
    let mut slot0_bytes = 0u64;
    let mut slot1_swa_bytes = 0u64;
    let mut global_layers = 0u64;
    for &win in layer_windows {
        match win.filter(|&w| w > 0) {
            Some(w) => {
                let s0_cap = swa_ring_cap(w, w, slot0_max) as u64;
                let s1_cap = swa_ring_cap(w, w, hard_cap) as u64;
                slot0_bytes = slot0_bytes.saturating_add(s0_cap.saturating_mul(per_layer_bpt));
                slot1_swa_bytes =
                    slot1_swa_bytes.saturating_add(s1_cap.saturating_mul(per_layer_bpt));
            }
            None => {
                slot0_bytes =
                    slot0_bytes.saturating_add((slot0_max as u64).saturating_mul(per_layer_bpt));
                global_layers = global_layers.saturating_add(1);
            }
        }
    }

    let fixed = weight_bytes
        .saturating_add(overhead)
        .saturating_add(slot0_bytes)
        .saturating_add(slot1_swa_bytes);
    if global_layers == 0 {
        if fixed <= budget_bytes {
            return hard_cap;
        }
        let all_bpt = (layer_windows.len() as u64).saturating_mul(per_layer_bpt);
        if all_bpt == 0 {
            return hard_cap;
        }
        let rem = budget_bytes.saturating_sub(
            weight_bytes
                .saturating_add(overhead)
                .saturating_add(slot0_bytes),
        );
        return usize::try_from(rem / all_bpt)
            .unwrap_or(hard_cap)
            .clamp(min_tokens, hard_cap);
    }

    let remaining = budget_bytes.saturating_sub(fixed);
    let global_bpt = global_layers.saturating_mul(per_layer_bpt);
    let fit_tokens = usize::try_from(remaining / global_bpt).unwrap_or(hard_cap);
    fit_tokens.clamp(min_tokens, hard_cap)
}

#[derive(Debug)]
enum LayerKv {
    Uncompressed {
        k: Tensor,
        v: Tensor,
    },
    PackedQuant {
        kv: Tensor,
        scale: Tensor,
        min: Option<Tensor>,
    },
}

/// One preallocated, volatile per-layer KV-cache slot paired with its committed token prefix.
#[derive(Debug)]
pub struct KvSlot {
    n_layers: usize,
    n_kv_head: usize,
    head_dim: usize,
    max_tokens: usize,
    capacity: usize,
    valid_len: usize,
    max_written_end: usize,
    dtype: DType,
    quant: KvQuant,
    device: Device,
    layer_windows: Vec<Option<usize>>,
    layer_caps: Vec<usize>,
    layers: Vec<LayerKv>,
    tokens: Vec<u32>,
}

impl KvSlot {
    /// Creates an empty uncompressed slot with lazy buffer allocation capped at `max_tokens`.
    pub fn new(
        n_layers: usize,
        n_kv_head: usize,
        head_dim: usize,
        max_tokens: usize,
        dtype: DType,
        device: Device,
    ) -> Self {
        Self::new_with_quant(
            n_layers,
            n_kv_head,
            head_dim,
            max_tokens,
            dtype,
            KvQuant::Uncompressed,
            device,
        )
    }

    /// Creates an empty slot with lazy buffer allocation and explicit [`KvQuant`].
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_quant(
        n_layers: usize,
        n_kv_head: usize,
        head_dim: usize,
        max_tokens: usize,
        dtype: DType,
        quant: KvQuant,
        device: Device,
    ) -> Self {
        Self::new_with_quant_and_windows(
            n_layers,
            n_kv_head,
            head_dim,
            max_tokens,
            dtype,
            quant,
            vec![None; n_layers],
            device,
        )
    }

    /// Creates an empty slot with lazy per-layer ring-buffered sliding-window allocation.
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_quant_and_windows(
        n_layers: usize,
        n_kv_head: usize,
        head_dim: usize,
        max_tokens: usize,
        dtype: DType,
        quant: KvQuant,
        layer_windows: Vec<Option<usize>>,
        device: Device,
    ) -> Self {
        let quant = if quant == KvQuant::Q4_0 && !head_dim.is_multiple_of(2) {
            KvQuant::Q8_0
        } else {
            quant
        };
        let mut normalized = layer_windows
            .into_iter()
            .map(|w| w.filter(|&v| v > 0))
            .collect::<Vec<_>>();
        if normalized.len() != n_layers {
            normalized.resize(n_layers, None);
        }
        Self {
            n_layers,
            n_kv_head,
            head_dim,
            max_tokens: max_tokens.max(1),
            capacity: 0,
            valid_len: 0,
            max_written_end: 0,
            dtype,
            quant,
            device,
            layer_windows: normalized,
            layer_caps: vec![0; n_layers],
            layers: Vec::new(),
            tokens: Vec::new(),
        }
    }

    /// Ensures backing layer buffers can hold at least `needed_len` tokens.
    pub fn ensure_capacity(&mut self, needed_len: usize) -> candle_core::Result<()> {
        self.ensure_capacity_for_step(needed_len, 1)
    }

    /// Ensures backing layer buffers fit `needed_len` with per-layer SWA ring bounds for `seq_len`.
    pub fn ensure_capacity_for_step(
        &mut self,
        needed_len: usize,
        seq_len: usize,
    ) -> candle_core::Result<()> {
        if self.n_layers == 0 || self.n_layers > MAX_KV_LAYERS {
            candle_core::bail!(
                "kv n_layers {} out of bounds (1..={MAX_KV_LAYERS})",
                self.n_layers
            );
        }
        if self.n_kv_head == 0 || self.head_dim == 0 {
            candle_core::bail!(
                "kv geometry must be positive (n_kv_head={}, head_dim={})",
                self.n_kv_head,
                self.head_dim
            );
        }
        if needed_len > self.max_tokens {
            candle_core::bail!(
                "kv length {needed_len} exceeds slot max {}",
                self.max_tokens
            );
        }
        if needed_len == 0 {
            return Ok(());
        }

        let init_target = INITIAL_SLOT_CAPACITY.min(self.max_tokens);
        let step_len = seq_len.max(1);
        let mut target_caps = Vec::with_capacity(self.n_layers);
        for layer_idx in 0..self.n_layers {
            let old_cap = self.layer_caps.get(layer_idx).copied().unwrap_or(0);
            let win = self.layer_windows.get(layer_idx).copied().flatten();
            let (ceil, req) = match win {
                Some(w) => {
                    let min_span = w.saturating_sub(1).saturating_add(step_len);
                    let ring_ceil = swa_ring_cap(w, min_span, self.max_tokens);
                    let needed = needed_len.min(ring_ceil).max(min_span.min(self.max_tokens));
                    (ring_ceil, needed)
                }
                None => (self.max_tokens, needed_len),
            };
            let new_cap = if old_cap >= req && !self.layers.is_empty() {
                old_cap
            } else {
                let target = req.max(init_target.min(ceil));
                target
                    .checked_next_power_of_two()
                    .unwrap_or(ceil)
                    .min(ceil)
                    .max(req)
            };
            target_caps.push(new_cap);
        }

        if !self.layers.is_empty() && target_caps == self.layer_caps {
            return Ok(());
        }

        let per_layer_bpt =
            layer_bytes_per_token(self.n_kv_head, self.head_dim, self.dtype, self.quant)
                .ok_or_else(|| candle_core::Error::Msg("kv allocation size overflow".to_owned()))?;
        let total_bytes = target_caps
            .iter()
            .try_fold(0u64, |acc, &cap| {
                per_layer_bpt
                    .checked_mul(cap as u64)
                    .and_then(|b| acc.checked_add(b))
            })
            .ok_or_else(|| candle_core::Error::Msg("kv allocation size overflow".to_owned()))?;
        if total_bytes > MAX_KV_SLOT_BYTES {
            candle_core::bail!(
                "kv allocation {total_bytes} bytes exceeds safety cap {MAX_KV_SLOT_BYTES}"
            );
        }

        let n_groups = kv_quant_groups(self.head_dim);
        let old_layers = std::mem::take(&mut self.layers);
        let mut old_iter = old_layers.into_iter();
        let mut next_layers = Vec::with_capacity(self.n_layers);
        for (layer_idx, &new_cap) in target_caps.iter().enumerate() {
            let old_cap = self.layer_caps.get(layer_idx).copied().unwrap_or(0);
            let existing = old_iter.next();
            if new_cap == old_cap
                && let Some(layer) = existing
            {
                next_layers.push(layer);
                continue;
            }
            let copy_start = self
                .max_written_end
                .saturating_sub(old_cap)
                .min(self.valid_len);
            let copy_len = if old_cap > 0 {
                self.valid_len.saturating_sub(copy_start)
            } else {
                0
            };
            let next_layer = match self.quant {
                KvQuant::Uncompressed => {
                    let k = Tensor::zeros(
                        (1, self.n_kv_head, new_cap, self.head_dim),
                        self.dtype,
                        &self.device,
                    )?;
                    let v = Tensor::zeros(
                        (1, self.n_kv_head, new_cap, self.head_dim),
                        self.dtype,
                        &self.device,
                    )?;
                    if copy_len > 0
                        && let Some(LayerKv::Uncompressed {
                            k: old_k_buf,
                            v: old_v_buf,
                        }) = existing
                    {
                        let old_k = read_ring_tensor(&old_k_buf, old_cap, copy_start, copy_len)?
                            .contiguous()?;
                        let old_v = read_ring_tensor(&old_v_buf, old_cap, copy_start, copy_len)?
                            .contiguous()?;
                        write_ring_tensor(&k, new_cap, copy_start, &old_k)?;
                        write_ring_tensor(&v, new_cap, copy_start, &old_v)?;
                    }
                    LayerKv::Uncompressed { k, v }
                }
                KvQuant::Q8_0 => {
                    let kv = Tensor::zeros(
                        (2, self.n_kv_head, new_cap, self.head_dim),
                        DType::U8,
                        &self.device,
                    )?;
                    let scale = Tensor::zeros(
                        (2, self.n_kv_head, new_cap, n_groups),
                        self.dtype,
                        &self.device,
                    )?;
                    if copy_len > 0
                        && let Some(LayerKv::PackedQuant {
                            kv: old_kv_buf,
                            scale: old_scale_buf,
                            ..
                        }) = existing
                    {
                        let old_kv = read_ring_tensor(&old_kv_buf, old_cap, copy_start, copy_len)?
                            .contiguous()?;
                        let old_scale =
                            read_ring_tensor(&old_scale_buf, old_cap, copy_start, copy_len)?
                                .contiguous()?;
                        write_ring_tensor(&kv, new_cap, copy_start, &old_kv)?;
                        write_ring_tensor(&scale, new_cap, copy_start, &old_scale)?;
                    }
                    LayerKv::PackedQuant {
                        kv,
                        scale,
                        min: None,
                    }
                }
                KvQuant::Q4_0 => {
                    let kv = Tensor::zeros(
                        (2, self.n_kv_head, new_cap, self.head_dim / 2),
                        DType::U8,
                        &self.device,
                    )?;
                    let scale = Tensor::zeros(
                        (2, self.n_kv_head, new_cap, n_groups),
                        self.dtype,
                        &self.device,
                    )?;
                    let min = Tensor::zeros(
                        (2, self.n_kv_head, new_cap, n_groups),
                        self.dtype,
                        &self.device,
                    )?;
                    if copy_len > 0
                        && let Some(LayerKv::PackedQuant {
                            kv: old_kv_buf,
                            scale: old_scale_buf,
                            min: Some(old_min_buf),
                        }) = existing
                    {
                        let old_kv = read_ring_tensor(&old_kv_buf, old_cap, copy_start, copy_len)?
                            .contiguous()?;
                        let old_scale =
                            read_ring_tensor(&old_scale_buf, old_cap, copy_start, copy_len)?
                                .contiguous()?;
                        let old_min =
                            read_ring_tensor(&old_min_buf, old_cap, copy_start, copy_len)?
                                .contiguous()?;
                        write_ring_tensor(&kv, new_cap, copy_start, &old_kv)?;
                        write_ring_tensor(&scale, new_cap, copy_start, &old_scale)?;
                        write_ring_tensor(&min, new_cap, copy_start, &old_min)?;
                    }
                    LayerKv::PackedQuant {
                        kv,
                        scale,
                        min: Some(min),
                    }
                }
            };
            next_layers.push(next_layer);
        }
        self.layers = next_layers;
        self.layer_caps = target_caps;
        self.capacity = self.layer_caps.iter().copied().max().unwrap_or(0);
        Ok(())
    }

    /// Writes `k` and `v` at `offset` in place and returns views covering `[0..offset + seq_len]`.
    pub fn append_layer(
        &mut self,
        layer_idx: usize,
        k: &Tensor,
        v: &Tensor,
        offset: usize,
    ) -> candle_core::Result<(Tensor, Tensor)> {
        self.append_layer_window(layer_idx, k, v, offset, 0)
    }

    /// Writes `k` and `v` at `offset` and returns views over `[view_start..offset + seq_len]`.
    ///
    /// Narrows quantized buffers before dequantizing so out-of-window prefix tokens are skipped.
    pub fn append_layer_window(
        &mut self,
        layer_idx: usize,
        k: &Tensor,
        v: &Tensor,
        offset: usize,
        view_start: usize,
    ) -> candle_core::Result<(Tensor, Tensor)> {
        if k.dtype() != self.dtype || v.dtype() != self.dtype {
            candle_core::bail!(
                "kv dtype mismatch: expected {:?}, got k={:?} v={:?}",
                self.dtype,
                k.dtype(),
                v.dtype()
            );
        }
        let (kb, kh, k_seq, kd) = k.dims4()?;
        let (vb, vh, v_seq, vd) = v.dims4()?;
        if kb != 1
            || vb != 1
            || kh != self.n_kv_head
            || vh != self.n_kv_head
            || kd != self.head_dim
            || vd != self.head_dim
            || k_seq == 0
            || k_seq != v_seq
        {
            candle_core::bail!(
                "kv tensor shape mismatch: expected (1, {}, >0, {}), got k=({kb}, {kh}, {k_seq}, {kd}) v=({vb}, {vh}, {v_seq}, {vd})",
                self.n_kv_head,
                self.head_dim
            );
        }
        let end = offset
            .checked_add(k_seq)
            .ok_or_else(|| candle_core::Error::Msg("kv offset overflow".to_owned()))?;
        if end > self.max_tokens {
            candle_core::bail!("kv write end {end} exceeds slot max {}", self.max_tokens);
        }
        if view_start > end {
            candle_core::bail!("kv view_start {view_start} exceeds write end {end}");
        }
        let layer_cap = self.layer_caps.get(layer_idx).copied().unwrap_or(0);
        let is_swa = self
            .layer_windows
            .get(layer_idx)
            .copied()
            .flatten()
            .is_some();
        let view_len = end - view_start;
        if view_len > layer_cap || k_seq > layer_cap {
            candle_core::bail!(
                "kv layer {layer_idx} window len {view_len} or write len {k_seq} exceeds capacity {layer_cap}"
            );
        }
        if !is_swa && end > layer_cap {
            candle_core::bail!("kv write end {end} exceeds allocated capacity {layer_cap}");
        }
        let Some(layer) = self.layers.get(layer_idx) else {
            candle_core::bail!("kv layer index {layer_idx} out of range");
        };
        let out = match (self.quant, layer) {
            (KvQuant::Uncompressed, LayerKv::Uncompressed { k: k_buf, v: v_buf }) => {
                write_ring_tensor(k_buf, layer_cap, offset, k)?;
                write_ring_tensor(v_buf, layer_cap, offset, v)?;
                let k_view = read_ring_tensor(k_buf, layer_cap, view_start, view_len)?;
                let v_view = read_ring_tensor(v_buf, layer_cap, view_start, view_len)?;
                Ok((k_view, v_view))
            }
            (KvQuant::Q8_0, LayerKv::PackedQuant { kv, scale, .. }) => {
                let kv_in = Tensor::cat(&[k, v], 0)?;
                let (q_kv, s_kv) = quantize_q8_0(&kv_in, self.dtype)?;
                write_ring_tensor(kv, layer_cap, offset, &q_kv)?;
                write_ring_tensor(scale, layer_cap, offset, &s_kv)?;
                let kv_q_view = read_ring_tensor(kv, layer_cap, view_start, view_len)?;
                let kv_s_view = read_ring_tensor(scale, layer_cap, view_start, view_len)?;
                let kv_deq = dequantize_q8_0(&kv_q_view, &kv_s_view, self.dtype)?;
                Ok((kv_deq.narrow(0, 0, 1)?, kv_deq.narrow(0, 1, 1)?))
            }
            (
                KvQuant::Q4_0,
                LayerKv::PackedQuant {
                    kv,
                    scale,
                    min: Some(min_buf),
                },
            ) => {
                let kv_in = Tensor::cat(&[k, v], 0)?;
                let (q_kv, s_kv, m_kv) = quantize_q4_0(&kv_in, self.dtype)?;
                write_ring_tensor(kv, layer_cap, offset, &q_kv)?;
                write_ring_tensor(scale, layer_cap, offset, &s_kv)?;
                write_ring_tensor(min_buf, layer_cap, offset, &m_kv)?;
                let kv_q_view = read_ring_tensor(kv, layer_cap, view_start, view_len)?;
                let kv_s_view = read_ring_tensor(scale, layer_cap, view_start, view_len)?;
                let kv_m_view = read_ring_tensor(min_buf, layer_cap, view_start, view_len)?;
                let kv_deq = dequantize_q4_0(&kv_q_view, &kv_s_view, &kv_m_view, self.dtype)?;
                Ok((kv_deq.narrow(0, 0, 1)?, kv_deq.narrow(0, 1, 1)?))
            }
            _ => candle_core::bail!(
                "kv layer {layer_idx} storage variant mismatch for quant {:?}",
                self.quant
            ),
        };
        if out.is_ok() {
            self.max_written_end = self.max_written_end.max(end);
        }
        out
    }

    /// Atomically updates the committed logical token prefix after all layers finish forward.
    pub fn commit_tokens(&mut self, new_tokens: &[u32], expected_offset: usize) {
        let keep = expected_offset.min(self.tokens.len()).min(self.max_tokens);
        self.tokens.truncate(keep);
        let avail = self.max_tokens.saturating_sub(keep);
        self.tokens
            .extend_from_slice(&new_tokens[..new_tokens.len().min(avail)]);
        self.valid_len = self.tokens.len();
        if self.valid_len == 0 {
            self.max_written_end = 0;
        } else {
            self.max_written_end = self.max_written_end.max(self.valid_len);
        }
    }

    /// Advances committed KV length for intermediate pipeline stages without token IDs.
    pub fn commit_hidden_positions(&mut self, seq_len: usize, expected_offset: usize) {
        let keep = expected_offset.min(self.valid_len).min(self.max_tokens);
        self.tokens.truncate(keep.min(self.tokens.len()));
        self.valid_len = keep.saturating_add(seq_len).min(self.max_tokens);
        if self.valid_len == 0 {
            self.max_written_end = 0;
        } else {
            self.max_written_end = self.max_written_end.max(self.valid_len);
        }
    }

    /// Returns the length of the leading token prefix matching `prompt_ids`.
    pub fn longest_common_prefix(&self, prompt_ids: &[u32]) -> usize {
        self.tokens
            .iter()
            .zip(prompt_ids.iter())
            .take_while(|(a, b)| a == b)
            .count()
    }

    /// Returns `true` when every SWA ring buffer still holds the window required to resume at `target_len`.
    pub fn can_rewind_to(&self, target_len: usize) -> bool {
        if target_len == 0 {
            return true;
        }
        if target_len > self.valid_len {
            return false;
        }
        for (idx, win) in self.layer_windows.iter().enumerate() {
            let Some(w) = *win else {
                continue;
            };
            let cap = self.layer_caps.get(idx).copied().unwrap_or(0);
            if cap == 0 {
                continue;
            }
            let oldest_retained = self.max_written_end.saturating_sub(cap);
            let earliest_needed = target_len.saturating_sub(w.saturating_sub(1));
            if oldest_retained > earliest_needed {
                return false;
            }
        }
        true
    }

    /// Rewinds the logical prefix length in `O(1)`, resetting to `0` if ring cells were overwritten.
    pub fn truncate(&mut self, new_len: usize) {
        let clamped = new_len.min(self.valid_len);
        if clamped == 0 || !self.can_rewind_to(clamped) {
            self.valid_len = 0;
            self.tokens.clear();
            self.max_written_end = 0;
        } else {
            self.valid_len = clamped;
            self.tokens.truncate(clamped);
        }
    }

    /// Rewinds the logical prefix length and returns the actual reusable prefix length (`0` on reset).
    pub fn truncate_for_reuse(&mut self, new_len: usize) -> usize {
        self.truncate(new_len);
        self.valid_len
    }

    /// Releases all backing KV buffers and clears the committed token prefix.
    pub fn clear(&mut self) {
        self.layers.clear();
        self.layer_caps.fill(0);
        self.capacity = 0;
        self.valid_len = 0;
        self.max_written_end = 0;
        self.tokens.clear();
    }

    /// Returns total allocated tensor bytes across all layers in this slot.
    pub fn allocated_bytes(&self) -> u64 {
        if self.layers.is_empty() {
            return 0;
        }
        let Some(per_layer_bpt) =
            layer_bytes_per_token(self.n_kv_head, self.head_dim, self.dtype, self.quant)
        else {
            return 0;
        };
        self.layer_caps.iter().fold(0u64, |acc, &cap| {
            acc.saturating_add(per_layer_bpt.saturating_mul(cap as u64))
        })
    }

    /// Returns the allocated physical ring/linear capacity for `layer_idx`.
    pub fn layer_capacity(&self, layer_idx: usize) -> usize {
        self.layer_caps.get(layer_idx).copied().unwrap_or(0)
    }

    /// Returns the committed valid token count.
    pub fn valid_len(&self) -> usize {
        self.valid_len
    }

    /// Returns the configured hard maximum token capacity.
    pub fn max_tokens(&self) -> usize {
        self.max_tokens
    }

    /// Returns the element storage dtype (`F16` on Metal, `F32` on CPU).
    pub fn dtype(&self) -> DType {
        self.dtype
    }

    /// Returns the configured layer count.
    pub fn n_layers(&self) -> usize {
        self.n_layers
    }

    /// Returns the configured KV head count.
    pub fn n_kv_head(&self) -> usize {
        self.n_kv_head
    }

    /// Returns the configured per-head dimension.
    pub fn head_dim(&self) -> usize {
        self.head_dim
    }

    /// Returns the configured quantization mode.
    pub fn quant(&self) -> KvQuant {
        self.quant
    }

    /// Returns the telemetry label for this slot's KV element dtype.
    pub fn quant_label(&self) -> &'static str {
        match self.quant {
            KvQuant::Q8_0 => return "Q8_0",
            KvQuant::Q4_0 => return "Q4_0",
            KvQuant::Uncompressed => {}
        }
        match self.dtype {
            DType::F16 => "F16",
            DType::BF16 => "BF16",
            _ => "F32",
        }
    }
}

/// Two-slot KV-cache arena isolating `EditPredict` (`Slot 0`) from foreground intents (`Slot 1`).
#[derive(Debug)]
pub struct KvArena {
    slots: [KvSlot; 2],
    last_active_slot: usize,
}

impl KvArena {
    /// Creates a new uncompressed two-slot KV arena sized for `slot0_max_tokens` and `slot1_max_tokens`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        n_layers: usize,
        n_kv_head: usize,
        head_dim: usize,
        slot0_max_tokens: usize,
        slot1_max_tokens: usize,
        dtype: DType,
        device: Device,
    ) -> Self {
        Self::new_with_quant(
            n_layers,
            n_kv_head,
            head_dim,
            slot0_max_tokens,
            slot1_max_tokens,
            dtype,
            KvQuant::Uncompressed,
            device,
        )
    }

    /// Creates a new two-slot KV arena with explicit [`KvQuant`].
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_quant(
        n_layers: usize,
        n_kv_head: usize,
        head_dim: usize,
        slot0_max_tokens: usize,
        slot1_max_tokens: usize,
        dtype: DType,
        quant: KvQuant,
        device: Device,
    ) -> Self {
        Self::new_with_quant_and_windows(
            n_layers,
            n_kv_head,
            head_dim,
            slot0_max_tokens,
            slot1_max_tokens,
            dtype,
            quant,
            vec![None; n_layers],
            device,
        )
    }

    /// Creates a new two-slot KV arena with per-layer ring-buffered sliding-window allocation.
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_quant_and_windows(
        n_layers: usize,
        n_kv_head: usize,
        head_dim: usize,
        slot0_max_tokens: usize,
        slot1_max_tokens: usize,
        dtype: DType,
        quant: KvQuant,
        layer_windows: Vec<Option<usize>>,
        device: Device,
    ) -> Self {
        let slot0 = KvSlot::new_with_quant_and_windows(
            n_layers,
            n_kv_head,
            head_dim,
            slot0_max_tokens,
            dtype,
            quant,
            layer_windows.clone(),
            device.clone(),
        );
        let slot1 = KvSlot::new_with_quant_and_windows(
            n_layers,
            n_kv_head,
            head_dim,
            slot1_max_tokens,
            dtype,
            quant,
            layer_windows,
            device,
        );
        Self {
            slots: [slot0, slot1],
            last_active_slot: SLOT_FOREGROUND,
        }
    }

    /// Maps an inference intent to its dedicated KV slot.
    pub const fn slot_for_intent(intent: ModelIntent) -> usize {
        match intent {
            ModelIntent::EditPredict => SLOT_EDIT_PREDICT,
            _ => SLOT_FOREGROUND,
        }
    }

    /// Creates an isolated lazy ephemeral slot matching this arena's geometry, dtype, quant, and SWA windows.
    pub fn new_ephemeral_slot(&self, max_tokens: usize) -> KvSlot {
        let proto = &self.slots[SLOT_FOREGROUND];
        KvSlot::new_with_quant_and_windows(
            proto.n_layers,
            proto.n_kv_head,
            proto.head_dim,
            max_tokens,
            proto.dtype,
            proto.quant,
            proto.layer_windows.clone(),
            proto.device.clone(),
        )
    }

    /// Returns a mutable reference to `slot_id` and records it as the last active slot.
    pub fn slot_mut(&mut self, slot_id: usize) -> &mut KvSlot {
        let clamped = if slot_id == SLOT_EDIT_PREDICT {
            SLOT_EDIT_PREDICT
        } else {
            SLOT_FOREGROUND
        };
        self.last_active_slot = clamped;
        &mut self.slots[clamped]
    }

    /// Clears one slot and releases its backing buffers.
    pub fn clear_slot(&mut self, slot_id: usize) {
        let clamped = if slot_id == SLOT_EDIT_PREDICT {
            SLOT_EDIT_PREDICT
        } else {
            SLOT_FOREGROUND
        };
        self.slots[clamped].clear();
    }

    /// Clears both slots and releases all backing KV buffers.
    pub fn clear_all(&mut self) {
        self.slots[0].clear();
        self.slots[1].clear();
    }

    /// Returns aggregate KV residency telemetry across both slots.
    pub fn stats(&self) -> KvResidencyStats {
        let bytes = self.slots[0]
            .allocated_bytes()
            .saturating_add(self.slots[1].allocated_bytes());
        KvResidencyStats {
            kv_cache_bytes: bytes,
            kv_quant: self.slots[self.last_active_slot].quant_label().to_owned(),
            slot_id: self.last_active_slot as u8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        KvArena, KvSlot, SLOT_EDIT_MAX_TOKENS, SLOT_EDIT_PREDICT, SLOT_FG_MAX_CAP_TOKENS,
        SLOT_FOREGROUND, compute_slot1_max_tokens,
    };
    use crate::ModelIntent;
    use candle_core::{DType, Device, Tensor};

    #[test]
    fn compute_slot1_bounds_qwen3_4b_under_active_build_budget() {
        // Qwen3-4B: 36 layers, 8 kv heads, 128 head_dim, F16 = 147,456 bytes/token.
        // Under 4.5 GiB active-build cap with 2.4 GiB weights, Slot 1 must stay bounded.
        let budget = (4_500u64) * 1024 * 1024;
        let weights = (2_450u64) * 1024 * 1024;
        let slot1 = compute_slot1_max_tokens(36, 8, 128, DType::F16, weights, budget, 32_768);
        assert!(slot1 < SLOT_FG_MAX_CAP_TOKENS, "got {slot1}");
        let total_kv_bytes = (SLOT_EDIT_MAX_TOKENS + slot1) as u64 * (2 * 36 * 8 * 128 * 2);
        assert!(
            weights + total_kv_bytes + 256 * 1024 * 1024 <= budget,
            "exceeded budget: weights={weights} kv={total_kv_bytes} budget={budget}"
        );

        // Qwen2.5-3B: 36 layers, 2 kv heads, 128 head_dim, F16 = 36,864 bytes/token.
        let qwen2_slot1 =
            compute_slot1_max_tokens(36, 2, 128, DType::F16, 2_000 * 1024 * 1024, budget, 32_768);
        assert_eq!(qwen2_slot1, SLOT_FG_MAX_CAP_TOKENS);
    }

    #[test]
    fn kv_slot_growth_lcp_truncate_and_clear() {
        let dev = Device::Cpu;
        let mut slot = KvSlot::new(1, 2, 4, 1_024, DType::F32, dev.clone());
        assert_eq!(slot.allocated_bytes(), 0);

        assert!(slot.ensure_capacity(3).is_ok());
        let initial_bytes = slot.allocated_bytes();
        assert!(initial_bytes > 0);

        let k1 = Tensor::ones((1, 2, 3, 4), DType::F32, &dev).unwrap_or_else(|e| panic!("k1: {e}"));
        let v1 = Tensor::ones((1, 2, 3, 4), DType::F32, &dev).unwrap_or_else(|e| panic!("v1: {e}"));
        let (kv, vv) = slot
            .append_layer(0, &k1, &v1, 0)
            .unwrap_or_else(|e| panic!("append: {e}"));
        assert_eq!(kv.dims(), &[1, 2, 3, 4]);
        assert_eq!(vv.dims(), &[1, 2, 3, 4]);
        slot.commit_tokens(&[10, 20, 30], 0);
        assert_eq!(slot.valid_len(), 3);
        assert_eq!(slot.longest_common_prefix(&[10, 20, 99]), 2);

        // Geometric growth preserves previously committed prefix tokens.
        assert!(slot.ensure_capacity(600).is_ok());
        assert!(slot.allocated_bytes() > initial_bytes);
        assert_eq!(slot.longest_common_prefix(&[10, 20, 30, 40]), 3);

        // O(1) truncate rewinds logical length without freeing buffers.
        let bytes_before_trunc = slot.allocated_bytes();
        slot.truncate(2);
        assert_eq!(slot.valid_len(), 2);
        assert_eq!(slot.allocated_bytes(), bytes_before_trunc);
        assert_eq!(slot.longest_common_prefix(&[10, 20, 30]), 2);

        // Over-limit request fails cleanly.
        assert!(slot.ensure_capacity(1_025).is_err());

        // Clear releases all tensor allocations.
        slot.clear();
        assert_eq!(slot.valid_len(), 0);
        assert_eq!(slot.allocated_bytes(), 0);
    }

    #[test]
    fn kv_arena_isolates_edit_predict_and_foreground_slots() {
        let mut arena = KvArena::new(1, 1, 4, 256, 512, DType::F32, Device::Cpu);
        assert_eq!(
            KvArena::slot_for_intent(ModelIntent::EditPredict),
            SLOT_EDIT_PREDICT
        );
        assert_eq!(
            KvArena::slot_for_intent(ModelIntent::Quick),
            SLOT_FOREGROUND
        );

        let fg = arena.slot_mut(SLOT_FOREGROUND);
        assert!(fg.ensure_capacity(4).is_ok());
        fg.commit_tokens(&[1, 2, 3, 4], 0);

        let edit = arena.slot_mut(SLOT_EDIT_PREDICT);
        assert!(edit.ensure_capacity(2).is_ok());
        edit.commit_tokens(&[9, 8], 0);

        // Foreground slot remains intact after EditPredict runs in Slot 0.
        assert_eq!(arena.slot_mut(SLOT_FOREGROUND).valid_len(), 4);
        assert_eq!(arena.slot_mut(SLOT_EDIT_PREDICT).valid_len(), 2);
        assert!(arena.stats().kv_cache_bytes > 0);

        arena.clear_all();
        assert_eq!(arena.stats().kv_cache_bytes, 0);
    }

    #[test]
    fn compute_slot1_moe_reserves_512_mib_overhead() {
        let budget = (4_500u64) * 1024 * 1024;
        let weights = (2_450u64) * 1024 * 1024;
        let dense = super::compute_slot1_max_tokens_for_model(
            36,
            8,
            128,
            DType::F16,
            super::KvQuant::Uncompressed,
            weights,
            budget,
            32_768,
            false,
        );
        let moe = super::compute_slot1_max_tokens_for_model(
            36,
            8,
            128,
            DType::F16,
            super::KvQuant::Uncompressed,
            weights,
            budget,
            32_768,
            true,
        );
        let bytes_per_tok =
            super::bytes_per_token(36, 8, 128, DType::F16, super::KvQuant::Uncompressed)
                .unwrap_or_else(|| panic!("bytes_per_token overflow"));
        let expected_delta = ((super::MOE_OVERHEAD_RESERVE_BYTES - super::OVERHEAD_RESERVE_BYTES)
            / bytes_per_tok) as usize;
        assert!(moe < dense, "expected moe ({moe}) < dense ({dense})");
        assert!(
            dense - moe >= expected_delta && dense - moe <= expected_delta + 1,
            "expected delta in [{expected_delta}, {}], got {}",
            expected_delta + 1,
            dense - moe
        );
    }

    #[test]
    fn compute_slot1_q8_0_nearly_doubles_qwen3_4b_context_budget() {
        let budget = (4_500u64) * 1024 * 1024;
        let weights = (2_450u64) * 1024 * 1024;
        let uncompressed =
            compute_slot1_max_tokens(36, 8, 128, DType::F16, weights, budget, 32_768);
        let q8 = super::compute_slot1_max_tokens_with_quant(
            36,
            8,
            128,
            DType::F16,
            super::KvQuant::Q8_0,
            weights,
            budget,
            32_768,
        );
        assert!(uncompressed < SLOT_FG_MAX_CAP_TOKENS);
        assert_eq!(q8, SLOT_FG_MAX_CAP_TOKENS);
        let f32_unc = super::bytes_per_token(36, 8, 128, DType::F32, super::KvQuant::Uncompressed)
            .unwrap_or_else(|| panic!("f32_unc overflow"));
        let f32_q8 = super::bytes_per_token(36, 8, 128, DType::F32, super::KvQuant::Q8_0)
            .unwrap_or_else(|| panic!("f32_q8 overflow"));
        assert!(f32_q8 * 3 < f32_unc);

        let tight_budget = (3_200u64) * 1024 * 1024;
        let t_unc = compute_slot1_max_tokens(36, 8, 128, DType::F16, weights, tight_budget, 32_768);
        let t_q8 = super::compute_slot1_max_tokens_with_quant(
            36,
            8,
            128,
            DType::F16,
            super::KvQuant::Q8_0,
            weights,
            tight_budget,
            32_768,
        );
        let t_q4 = super::compute_slot1_max_tokens_with_quant(
            36,
            8,
            128,
            DType::F16,
            super::KvQuant::Q4_0,
            weights,
            tight_budget,
            32_768,
        );
        assert!(
            t_q4 > t_q8 && t_q8 > t_unc,
            "expected q4 ({t_q4}) > q8 ({t_q8}) > unc ({t_unc})"
        );
    }

    #[test]
    fn kv_slot_q8_0_roundtrip_growth_truncate_and_ephemeral() {
        #[cfg(feature = "local-infer-metal")]
        let (dev, dtype, tol) = (
            Device::new_metal(0).unwrap_or(Device::Cpu),
            DType::F16,
            0.03f32,
        );
        #[cfg(not(feature = "local-infer-metal"))]
        let (dev, dtype, tol) = (Device::Cpu, DType::F32, 0.025f32);

        let mut unc_slot = KvSlot::new(1, 2, 4, 1_024, dtype, dev.clone());
        let mut q8_slot =
            KvSlot::new_with_quant(1, 2, 4, 1_024, dtype, super::KvQuant::Q8_0, dev.clone());
        assert_eq!(q8_slot.quant_label(), "Q8_0");
        assert!(unc_slot.ensure_capacity(2).is_ok());
        assert!(q8_slot.ensure_capacity(2).is_ok());
        if dtype == DType::F32 {
            assert!(q8_slot.allocated_bytes() * 2 <= unc_slot.allocated_bytes());
        } else {
            assert!(q8_slot.allocated_bytes() < unc_slot.allocated_bytes());
        }

        // Token 0 is all zeros (must stay exact 0.0); token 1 spans [-2.0, 2.0].
        let vals: Vec<f32> = vec![
            0.0, 0.0, 0.0, 0.0, -2.0, -0.5, 0.75, 2.0, 0.0, 0.0, 0.0, 0.0, 1.25, -1.5, 0.1, -0.9,
        ];
        let k_in = Tensor::from_vec(vals.clone(), (1, 2, 2, 4), &dev)
            .unwrap_or_else(|e| panic!("k_in: {e}"))
            .to_dtype(dtype)
            .unwrap_or_else(|e| panic!("k_in cast: {e}"));
        let v_in = k_in.clone();

        let (k_out, _) = q8_slot
            .append_layer(0, &k_in, &v_in, 0)
            .unwrap_or_else(|e| panic!("q8 append: {e}"));
        q8_slot.commit_tokens(&[11, 22], 0);
        let got: Vec<f32> = k_out
            .to_dtype(DType::F32)
            .unwrap_or_else(|e| panic!("k_out f32: {e}"))
            .flatten_all()
            .unwrap_or_else(|e| panic!("k_out flat: {e}"))
            .to_vec1()
            .unwrap_or_else(|e| panic!("k_out vec: {e}"));
        for (idx, (a, b)) in vals.iter().zip(got.iter()).enumerate() {
            if *a == 0.0 {
                assert_eq!(*b, 0.0, "zero element {idx} drifted to {b}");
            } else {
                assert!((a - b).abs() < tol, "idx {idx}: {a} vs {b} (tol {tol})");
            }
        }

        // Geometric growth must preserve quantized values and scales.
        assert!(q8_slot.ensure_capacity(600).is_ok());
        let extra =
            Tensor::ones((1, 2, 1, 4), dtype, &dev).unwrap_or_else(|e| panic!("extra: {e}"));
        let (k_after, _) = q8_slot
            .append_layer(0, &extra, &extra, 2)
            .unwrap_or_else(|e| panic!("q8 append after grow: {e}"));
        let got_after: Vec<f32> = k_after
            .narrow(2, 0, 2)
            .unwrap_or_else(|e| panic!("narrow: {e}"))
            .to_dtype(DType::F32)
            .unwrap_or_else(|e| panic!("f32: {e}"))
            .flatten_all()
            .unwrap_or_else(|e| panic!("flat: {e}"))
            .to_vec1()
            .unwrap_or_else(|e| panic!("vec: {e}"));
        for (idx, (a, b)) in vals.iter().zip(got_after.iter()).enumerate() {
            assert!((a - b).abs() < tol, "post-grow idx {idx}: {a} vs {b}");
        }

        // O(1) truncate keeps allocated capacity intact.
        let bytes_before = q8_slot.allocated_bytes();
        q8_slot.truncate(1);
        assert_eq!(q8_slot.valid_len(), 1);
        assert_eq!(q8_slot.allocated_bytes(), bytes_before);

        // Ephemeral slot preserves Q8_0 mode.
        let arena = KvArena::new_with_quant(1, 2, 4, 128, 256, dtype, super::KvQuant::Q8_0, dev);
        let eph = arena.new_ephemeral_slot(64);
        assert_eq!(eph.quant(), super::KvQuant::Q8_0);
        assert_eq!(eph.quant_label(), "Q8_0");
    }

    #[test]
    fn kv_slot_q4_0_roundtrip_growth_truncate_and_ephemeral() {
        #[cfg(feature = "local-infer-metal")]
        let (dev, dtype, tol) = (
            Device::new_metal(0).unwrap_or(Device::Cpu),
            DType::F16,
            0.20f32,
        );
        #[cfg(not(feature = "local-infer-metal"))]
        let (dev, dtype, tol) = (Device::Cpu, DType::F32, 0.20f32);

        let mut unc_slot = KvSlot::new(1, 2, 32, 1_024, dtype, dev.clone());
        let mut q8_slot =
            KvSlot::new_with_quant(1, 2, 32, 1_024, dtype, super::KvQuant::Q8_0, dev.clone());
        let mut q4_slot =
            KvSlot::new_with_quant(1, 2, 32, 1_024, dtype, super::KvQuant::Q4_0, dev.clone());
        assert_eq!(q4_slot.quant_label(), "Q4_0");
        assert!(unc_slot.ensure_capacity(2).is_ok());
        assert!(q8_slot.ensure_capacity(2).is_ok());
        assert!(q4_slot.ensure_capacity(2).is_ok());
        assert!(
            q4_slot.allocated_bytes() < q8_slot.allocated_bytes()
                && q8_slot.allocated_bytes() < unc_slot.allocated_bytes(),
            "expected q4 ({}) < q8 ({}) < unc ({})",
            q4_slot.allocated_bytes(),
            q8_slot.allocated_bytes(),
            unc_slot.allocated_bytes()
        );

        let f16_unc = super::bytes_per_token(36, 8, 128, DType::F16, super::KvQuant::Uncompressed)
            .unwrap_or_else(|| panic!("f16_unc overflow"));
        let f16_q4 = super::bytes_per_token(36, 8, 128, DType::F16, super::KvQuant::Q4_0)
            .unwrap_or_else(|| panic!("f16_q4 overflow"));
        assert!(f16_q4 * 3 < f16_unc);

        let f32_unc = super::bytes_per_token(36, 8, 128, DType::F32, super::KvQuant::Uncompressed)
            .unwrap_or_else(|| panic!("f32_unc overflow"));
        let f32_q4 = super::bytes_per_token(36, 8, 128, DType::F32, super::KvQuant::Q4_0)
            .unwrap_or_else(|| panic!("f32_q4 overflow"));
        assert!(f32_q4 * 5 < f32_unc);

        // Odd head_dim falls back cleanly to Q8_0 without panicking.
        let odd_slot =
            KvSlot::new_with_quant(1, 2, 5, 128, dtype, super::KvQuant::Q4_0, dev.clone());
        assert_eq!(odd_slot.quant(), super::KvQuant::Q8_0);
        assert_eq!(odd_slot.quant_label(), "Q8_0");

        let mut q4_rt =
            KvSlot::new_with_quant(1, 2, 4, 1_024, dtype, super::KvQuant::Q4_0, dev.clone());
        assert!(q4_rt.ensure_capacity(2).is_ok());
        let vals: Vec<f32> = vec![
            0.0, 0.0, 0.0, 0.0, -1.5, -0.5, 0.75, 1.5, 0.0, 0.0, 0.0, 0.0, 1.25, -1.0, 0.25, -0.75,
        ];
        let k_in = Tensor::from_vec(vals.clone(), (1, 2, 2, 4), &dev)
            .unwrap_or_else(|e| panic!("k_in: {e}"))
            .to_dtype(dtype)
            .unwrap_or_else(|e| panic!("k_in cast: {e}"));
        let v_in = k_in.clone();

        let (k_out, _) = q4_rt
            .append_layer(0, &k_in, &v_in, 0)
            .unwrap_or_else(|e| panic!("q4 append: {e}"));
        q4_rt.commit_tokens(&[11, 22], 0);
        let got: Vec<f32> = k_out
            .to_dtype(DType::F32)
            .unwrap_or_else(|e| panic!("k_out f32: {e}"))
            .flatten_all()
            .unwrap_or_else(|e| panic!("k_out flat: {e}"))
            .to_vec1()
            .unwrap_or_else(|e| panic!("k_out vec: {e}"));
        for (idx, (a, b)) in vals.iter().zip(got.iter()).enumerate() {
            if *a == 0.0 {
                assert_eq!(*b, 0.0, "zero element {idx} drifted to {b}");
            } else {
                assert!((a - b).abs() <= tol, "idx {idx}: {a} vs {b} (tol {tol})");
            }
        }

        // Geometric growth must preserve packed nibble values, scales, and mins.
        assert!(q4_rt.ensure_capacity(600).is_ok());
        let extra =
            Tensor::ones((1, 2, 1, 4), dtype, &dev).unwrap_or_else(|e| panic!("extra: {e}"));
        let (k_after, _) = q4_rt
            .append_layer(0, &extra, &extra, 2)
            .unwrap_or_else(|e| panic!("q4 append after grow: {e}"));
        let got_after: Vec<f32> = k_after
            .narrow(2, 0, 2)
            .unwrap_or_else(|e| panic!("narrow: {e}"))
            .to_dtype(DType::F32)
            .unwrap_or_else(|e| panic!("f32: {e}"))
            .flatten_all()
            .unwrap_or_else(|e| panic!("flat: {e}"))
            .to_vec1()
            .unwrap_or_else(|e| panic!("vec: {e}"));
        for (idx, (a, b)) in vals.iter().zip(got_after.iter()).enumerate() {
            assert!((a - b).abs() <= tol, "post-grow idx {idx}: {a} vs {b}");
        }

        // O(1) truncate keeps allocated capacity intact.
        let bytes_before = q4_rt.allocated_bytes();
        q4_rt.truncate(1);
        assert_eq!(q4_rt.valid_len(), 1);
        assert_eq!(q4_rt.allocated_bytes(), bytes_before);

        // Ephemeral slot preserves Q4_0 mode.
        let arena = KvArena::new_with_quant(1, 2, 4, 128, 256, dtype, super::KvQuant::Q4_0, dev);
        let eph = arena.new_ephemeral_slot(64);
        assert_eq!(eph.quant(), super::KvQuant::Q4_0);
        assert_eq!(eph.quant_label(), "Q4_0");
    }

    #[test]
    fn kv_slot_subblock_32_isolates_outliers_and_prevents_f16_overflow() {
        #[cfg(feature = "local-infer-metal")]
        let (dev, dtype) = (Device::new_metal(0).unwrap_or(Device::Cpu), DType::F16);
        #[cfg(not(feature = "local-infer-metal"))]
        let (dev, dtype) = (Device::Cpu, DType::F32);

        let head_dim = 128usize;
        let n_kv_head = 2usize;
        let mut vals = vec![0.0f32; n_kv_head * head_dim];
        for h in 0..n_kv_head {
            let base = h * head_dim;
            vals[base] = super::F16_MAX_FINITE;
            vals[base + 1] = -super::F16_MAX_FINITE;
            for d in 2..32 {
                vals[base + d] = ((d as f32) - 16.0) * 0.1;
            }
            for d in 32..head_dim {
                vals[base + d] = (((d % 17) as f32) - 8.0) * 0.0625;
            }
        }
        let k_in = Tensor::from_vec(vals.clone(), (1, n_kv_head, 1, head_dim), &dev)
            .unwrap_or_else(|e| panic!("k_in: {e}"))
            .to_dtype(dtype)
            .unwrap_or_else(|e| panic!("k_in cast: {e}"));
        let v_in = k_in.clone();

        for (quant, group_tol) in [
            (super::KvQuant::Q8_0, 0.05f32),
            (super::KvQuant::Q4_0, 0.15f32),
        ] {
            let mut slot =
                KvSlot::new_with_quant(1, n_kv_head, head_dim, 512, dtype, quant, dev.clone());
            assert!(slot.ensure_capacity(1).is_ok());
            let (k_out, _) = slot
                .append_layer(0, &k_in, &v_in, 0)
                .unwrap_or_else(|e| panic!("{quant:?} append: {e}"));
            let got: Vec<f32> = k_out
                .to_dtype(DType::F32)
                .unwrap_or_else(|e| panic!("{quant:?} f32: {e}"))
                .flatten_all()
                .unwrap_or_else(|e| panic!("{quant:?} flat: {e}"))
                .to_vec1()
                .unwrap_or_else(|e| panic!("{quant:?} vec: {e}"));
            for (idx, (&want, &actual)) in vals.iter().zip(got.iter()).enumerate() {
                assert!(
                    actual.is_finite(),
                    "{quant:?} produced non-finite value {actual} at idx {idx}"
                );
                let col = idx % head_dim;
                if col >= 32 {
                    assert!(
                        (want - actual).abs() <= group_tol,
                        "{quant:?} outlier leaked into idx {idx} (col {col}): {want} vs {actual} (tol {group_tol})"
                    );
                }
            }
        }
    }

    #[test]
    fn append_layer_window_narrows_before_dequant_for_all_quants() {
        let dev = Device::Cpu;
        let dtype = DType::F32;
        for quant in [
            super::KvQuant::Uncompressed,
            super::KvQuant::Q8_0,
            super::KvQuant::Q4_0,
        ] {
            let mut slot = KvSlot::new_with_quant(1, 2, 4, 64, dtype, quant, dev.clone());
            slot.ensure_capacity(5)
                .unwrap_or_else(|e| panic!("ensure_capacity {quant:?}: {e}"));
            let vals: Vec<f32> = (0..40).map(|i| (i as f32 - 19.5) * 0.125).collect();
            let k_all =
                Tensor::from_vec(vals, (1, 2, 5, 4), &dev).unwrap_or_else(|e| panic!("k_all: {e}"));
            let v_all = (&k_all * -0.5).unwrap_or_else(|e| panic!("v_all: {e}"));

            let (k_full, v_full) = slot
                .append_layer(0, &k_all, &v_all, 0)
                .unwrap_or_else(|e| panic!("append full {quant:?}: {e}"));
            let k_ref = k_full
                .narrow(2, 2, 3)
                .and_then(|t| t.contiguous()?.flatten_all()?.to_vec1::<f32>())
                .unwrap_or_else(|e| panic!("k_ref {quant:?}: {e}"));
            let v_ref = v_full
                .narrow(2, 2, 3)
                .and_then(|t| t.contiguous()?.flatten_all()?.to_vec1::<f32>())
                .unwrap_or_else(|e| panic!("v_ref {quant:?}: {e}"));

            let k_tail = k_all
                .narrow(2, 4, 1)
                .unwrap_or_else(|e| panic!("k_tail: {e}"));
            let v_tail = v_all
                .narrow(2, 4, 1)
                .unwrap_or_else(|e| panic!("v_tail: {e}"));
            let (k_win, v_win) = slot
                .append_layer_window(0, &k_tail, &v_tail, 4, 2)
                .unwrap_or_else(|e| panic!("append win {quant:?}: {e}"));
            assert_eq!(k_win.dims4().ok(), Some((1, 2, 3, 4)));
            assert_eq!(v_win.dims4().ok(), Some((1, 2, 3, 4)));

            let k_got = k_win
                .contiguous()
                .and_then(|t| t.flatten_all()?.to_vec1::<f32>())
                .unwrap_or_else(|e| panic!("k_got {quant:?}: {e}"));
            let v_got = v_win
                .contiguous()
                .and_then(|t| t.flatten_all()?.to_vec1::<f32>())
                .unwrap_or_else(|e| panic!("v_got {quant:?}: {e}"));
            for (idx, (a, b)) in k_ref.iter().zip(k_got.iter()).enumerate() {
                assert_eq!(*a, *b, "{quant:?} k idx {idx}: {a} vs {b}");
            }
            for (idx, (a, b)) in v_ref.iter().zip(v_got.iter()).enumerate() {
                assert_eq!(*a, *b, "{quant:?} v idx {idx}: {a} vs {b}");
            }
            assert!(slot.append_layer_window(0, &k_tail, &v_tail, 4, 6).is_err());
        }
    }

    #[test]
    fn kv_slot_packed_q8_and_q4_preserve_distinct_k_v_across_growth_and_sliding_window() {
        #[cfg(feature = "local-infer-metal")]
        let (dev, dtype) = (Device::new_metal(0).unwrap_or(Device::Cpu), DType::F16);
        #[cfg(not(feature = "local-infer-metal"))]
        let (dev, dtype) = (Device::Cpu, DType::F32);

        let n_kv_head = 2usize;
        let head_dim = 64usize;
        let seq_init = 6usize;
        let mut k_data = Vec::with_capacity(n_kv_head * seq_init * head_dim);
        let mut v_data = Vec::with_capacity(n_kv_head * seq_init * head_dim);
        for h in 0..n_kv_head {
            for s in 0..seq_init {
                for d in 0..head_dim {
                    let kv_base = (h * 7 + s * 3 + (d % 13)) as f32;
                    k_data.push(1.0 + kv_base * 0.05);
                    v_data.push(-2.0 - kv_base * 0.04);
                }
            }
        }
        let k_all = Tensor::from_vec(k_data.clone(), (1, n_kv_head, seq_init, head_dim), &dev)
            .unwrap_or_else(|e| panic!("k_all: {e}"))
            .to_dtype(dtype)
            .unwrap_or_else(|e| panic!("k_all cast: {e}"));
        let v_all = Tensor::from_vec(v_data.clone(), (1, n_kv_head, seq_init, head_dim), &dev)
            .unwrap_or_else(|e| panic!("v_all: {e}"))
            .to_dtype(dtype)
            .unwrap_or_else(|e| panic!("v_all cast: {e}"));

        for (quant, tol) in [
            (super::KvQuant::Q8_0, 0.05f32),
            (super::KvQuant::Q4_0, 0.25f32),
        ] {
            let mut slot =
                KvSlot::new_with_quant(1, n_kv_head, head_dim, 1_024, dtype, quant, dev.clone());
            slot.ensure_capacity(seq_init)
                .unwrap_or_else(|e| panic!("ensure init {quant:?}: {e}"));
            let _ = slot
                .append_layer(0, &k_all, &v_all, 0)
                .unwrap_or_else(|e| panic!("append init {quant:?}: {e}"));
            slot.commit_tokens(&[1, 2, 3, 4, 5, 6], 0);

            // Force geometric growth 512 -> 1024 and verify distinct K vs V remain intact under sliding window.
            slot.ensure_capacity(600)
                .unwrap_or_else(|e| panic!("ensure grow {quant:?}: {e}"));
            let k_tail = Tensor::full(3.5f32, (1, n_kv_head, 1, head_dim), &dev)
                .unwrap_or_else(|e| panic!("k_tail: {e}"))
                .to_dtype(dtype)
                .unwrap_or_else(|e| panic!("k_tail cast: {e}"));
            let v_tail = Tensor::full(-4.5f32, (1, n_kv_head, 1, head_dim), &dev)
                .unwrap_or_else(|e| panic!("v_tail: {e}"))
                .to_dtype(dtype)
                .unwrap_or_else(|e| panic!("v_tail cast: {e}"));
            let (k_win, v_win) = slot
                .append_layer_window(0, &k_tail, &v_tail, seq_init, 2)
                .unwrap_or_else(|e| panic!("append win {quant:?}: {e}"));
            assert_eq!(k_win.dims4().ok(), Some((1, n_kv_head, 5, head_dim)));
            assert_eq!(v_win.dims4().ok(), Some((1, n_kv_head, 5, head_dim)));
            assert!(k_win.is_contiguous());
            assert!(v_win.is_contiguous());

            let k_got = k_win
                .to_dtype(DType::F32)
                .and_then(|t| t.flatten_all()?.to_vec1::<f32>())
                .unwrap_or_else(|e| panic!("k_got {quant:?}: {e}"));
            let v_got = v_win
                .to_dtype(DType::F32)
                .and_then(|t| t.flatten_all()?.to_vec1::<f32>())
                .unwrap_or_else(|e| panic!("v_got {quant:?}: {e}"));
            for h in 0..n_kv_head {
                for s_off in 0..4usize {
                    let s = 2 + s_off;
                    for d in 0..head_dim {
                        let got_idx = (h * 5 + s_off) * head_dim + d;
                        let ref_idx = (h * seq_init + s) * head_dim + d;
                        assert!(
                            (k_got[got_idx] - k_data[ref_idx]).abs() <= tol,
                            "{quant:?} K mismatch h={h} s={s} d={d}: {} vs {}",
                            k_got[got_idx],
                            k_data[ref_idx]
                        );
                        assert!(
                            (v_got[got_idx] - v_data[ref_idx]).abs() <= tol,
                            "{quant:?} V mismatch h={h} s={s} d={d}: {} vs {}",
                            v_got[got_idx],
                            v_data[ref_idx]
                        );
                    }
                }
                let tail_base = (h * 5 + 4) * head_dim;
                for d in 0..head_dim {
                    assert!((k_got[tail_base + d] - 3.5).abs() <= tol);
                    assert!((v_got[tail_base + d] + 4.5).abs() <= tol);
                }
            }
        }
    }

    #[test]
    fn compute_slot1_hybrid_swa_unlocks_larger_context_than_global() {
        let budget = (4_500u64) * 1024 * 1024;
        let weights = (2_400u64) * 1024 * 1024;
        let hybrid_windows: Vec<Option<usize>> = (0..34usize)
            .map(|l| (!(l + 1).is_multiple_of(6)).then_some(1_024))
            .collect();
        let all_global: Vec<Option<usize>> = vec![None; 34];

        let global_ctx = super::compute_slot1_max_tokens_for_windows(
            &all_global,
            4,
            256,
            DType::F16,
            super::KvQuant::Uncompressed,
            weights,
            budget,
            32_768,
            false,
        );
        let hybrid_ctx = super::compute_slot1_max_tokens_for_windows(
            &hybrid_windows,
            4,
            256,
            DType::F16,
            super::KvQuant::Uncompressed,
            weights,
            budget,
            32_768,
            false,
        );
        assert!(
            hybrid_ctx > global_ctx,
            "expected hybrid SWA ctx ({hybrid_ctx}) > global ctx ({global_ctx})"
        );
    }

    #[test]
    fn kv_slot_swa_ring_wraparound_matches_linear_across_uncompressed_q8_q4_and_guards_rewind() {
        #[cfg(feature = "local-infer-metal")]
        let (dev, dtype) = (Device::new_metal(0).unwrap_or(Device::Cpu), DType::F16);
        #[cfg(not(feature = "local-infer-metal"))]
        let (dev, dtype) = (Device::Cpu, DType::F32);

        let n_kv_head = 1usize;
        let head_dim = 32usize;
        let window = 4usize;
        let total_tokens = 180usize;

        for (quant, tol) in [
            (super::KvQuant::Uncompressed, 1e-4f32),
            (super::KvQuant::Q8_0, 0.05f32),
            (super::KvQuant::Q4_0, 0.25f32),
        ] {
            let mut ring = KvSlot::new_with_quant_and_windows(
                2,
                n_kv_head,
                head_dim,
                1_024,
                dtype,
                quant,
                vec![Some(window), None],
                dev.clone(),
            );
            let mut linear =
                KvSlot::new_with_quant(2, n_kv_head, head_dim, 1_024, dtype, quant, dev.clone());

            for pos in 0..total_tokens {
                let kv_len = pos + 1;
                let view_start = pos.saturating_sub(window - 1);
                ring.ensure_capacity_for_step(kv_len, 1)
                    .unwrap_or_else(|e| panic!("ring ensure {quant:?} {pos}: {e}"));
                linear
                    .ensure_capacity(kv_len)
                    .unwrap_or_else(|e| panic!("linear ensure {quant:?} {pos}: {e}"));

                let k_vals: Vec<f32> = (0..head_dim)
                    .map(|d| ((pos * 13 + d * 7) as f32 * 0.03).sin() * 2.0)
                    .collect();
                let v_vals: Vec<f32> = (0..head_dim)
                    .map(|d| ((pos * 11 + d * 5) as f32 * 0.04).cos() * 2.0)
                    .collect();
                let k = Tensor::from_vec(k_vals, (1, n_kv_head, 1, head_dim), &dev)
                    .and_then(|t| t.to_dtype(dtype))
                    .unwrap_or_else(|e| panic!("k {pos}: {e}"));
                let v = Tensor::from_vec(v_vals, (1, n_kv_head, 1, head_dim), &dev)
                    .and_then(|t| t.to_dtype(dtype))
                    .unwrap_or_else(|e| panic!("v {pos}: {e}"));

                let (rk0, rv0) = ring
                    .append_layer_window(0, &k, &v, pos, view_start)
                    .unwrap_or_else(|e| panic!("ring append l0 {quant:?} {pos}: {e}"));
                let (lk0, lv0) = linear
                    .append_layer_window(0, &k, &v, pos, view_start)
                    .unwrap_or_else(|e| panic!("linear append l0 {quant:?} {pos}: {e}"));
                let _ = ring
                    .append_layer_window(1, &k, &v, pos, 0)
                    .unwrap_or_else(|e| panic!("ring append l1 {quant:?} {pos}: {e}"));
                let _ = linear
                    .append_layer_window(1, &k, &v, pos, 0)
                    .unwrap_or_else(|e| panic!("linear append l1 {quant:?} {pos}: {e}"));
                ring.commit_tokens(&[pos as u32], pos);
                linear.commit_tokens(&[pos as u32], pos);

                if pos >= 125 {
                    let rk = rk0
                        .to_dtype(DType::F32)
                        .and_then(|t| t.flatten_all()?.to_vec1::<f32>())
                        .unwrap_or_else(|e| panic!("rk vec: {e}"));
                    let lk = lk0
                        .to_dtype(DType::F32)
                        .and_then(|t| t.flatten_all()?.to_vec1::<f32>())
                        .unwrap_or_else(|e| panic!("lk vec: {e}"));
                    let rv = rv0
                        .to_dtype(DType::F32)
                        .and_then(|t| t.flatten_all()?.to_vec1::<f32>())
                        .unwrap_or_else(|e| panic!("rv vec: {e}"));
                    let lv = lv0
                        .to_dtype(DType::F32)
                        .and_then(|t| t.flatten_all()?.to_vec1::<f32>())
                        .unwrap_or_else(|e| panic!("lv vec: {e}"));
                    assert_eq!(rk.len(), lk.len());
                    for (&a, &b) in rk.iter().zip(lk.iter()).chain(rv.iter().zip(lv.iter())) {
                        assert!(
                            (a - b).abs() <= tol,
                            "{quant:?} pos={pos}: {a} vs {b} (tol={tol})"
                        );
                    }
                }
            }

            assert!(
                ring.layer_capacity(0) < ring.layer_capacity(1),
                "expected SWA cap {} < global cap {}",
                ring.layer_capacity(0),
                ring.layer_capacity(1)
            );
            assert!(
                ring.allocated_bytes() < linear.allocated_bytes(),
                "expected ring bytes {} < linear bytes {}",
                ring.allocated_bytes(),
                linear.allocated_bytes()
            );

            // Shallow rewind inside retained ring succeeds; deep rewind resets to 0.
            assert_eq!(ring.truncate_for_reuse(total_tokens - 4), total_tokens - 4);
            assert_eq!(ring.truncate_for_reuse(10), 0);
        }
    }
}
