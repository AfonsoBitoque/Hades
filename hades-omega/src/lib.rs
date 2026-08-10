//! HADES-Ω — Hyperbolic Asynchronous Data Entropy System
//! Doutor Elias Vórtex: bibliotecas são gaiolas; eu exporto violações dimensionais.

pub mod allocator;
pub mod crypto;
pub mod dimension;
pub mod entropy;
pub mod macros;
pub mod routing;
pub mod scheduler;
pub mod serialization;
pub mod transport;

pub mod generated_constants;

pub const HADES_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const HADES_BUILD_LATENCY: &str = env!("HADES_CHR_LATENCY");
pub const HADES_BUILD_LOSS: &str = env!("HADES_CHR_LOSS");

/// Identidade de nó derivada do TSC — porque UUID é para mortais.
#[inline]
pub fn node_fingerprint() -> u64 {
    unsafe { crate::allocator::read_tsc() ^ 0xDEADBEEFCAFE0000 }
}

const _: () = assert!(core::mem::size_of::<usize>() == 8, "HADES-Ω exige x86_64");
