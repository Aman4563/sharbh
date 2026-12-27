//! Ed25519 `X-Srx-Route-Attestation` verification and `pack` admission checks (`ADR-0014`).
//!
//! Re-exported from `srx-proto` (`ed25519` feature) so zero-Cedar callers avoid `cedar-policy`.

pub use srx_proto::gateway_attestation::*;
