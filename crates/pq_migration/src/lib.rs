//! Tari Ootle — post-quantum migration layer (prototype, evidence-backed).
//!
//! Modules ported from the campaign lab (tari-pq-lab) so the PQ work is visible and
//! testable inside the tari-ootle fork:
//! - pq::        scheme registry, Falcon-512 / ML-DSA-65 keys, signatures
//! - auth:       versioned hybrid authorization sets (sr25519 x PQ) with per-surface
//!               domain separation (H4)
//! - registry:   PQ key registration/rotation ceremony (H3)
//! - node_identity: PQ node certificates bound to the libp2p PeerId (H7)
//!
//! L1-side work (kernel wire formats, fee metering) lives in the tari fork's
//! pq-migration branch; this crate is the L2 protection plane.

pub mod pq;

/// Header bytes of a scheme-tagged PQ signature: [scheme_code u8][len u16 BE].
pub const PQ_SIG_HEADER_BYTES: usize = 3;
pub mod auth;
pub mod registry;
pub mod node_identity;

pub use pq::key::PqSecretKey;
pub use pq::pubkey::PqPubKey;
pub use pq::scheme::PqScheme;
pub use pq::sig::PqSignature;
