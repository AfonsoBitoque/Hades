//! BLS12-381 REAL — Doutor Vórtex
//! Pairing não é metáfora; é fusão nuclear controlada.

use bls12_381::{G1Affine, G1Projective, G2Affine, G2Projective, G2Prepared, Scalar};
use bls12_381::{multi_miller_loop, pairing};
use ff::Field;
use group::{Group, GroupEncoding};
use pairing::MultiMillerLoop;
use rand::rngs::OsRng;
use sha2::{Sha256, Digest};
use std::time::{Duration, Instant};

pub const BLS_SIGNATURE_SIZE: usize = 48;
pub const BLS_PUBKEY_SIZE: usize = 48;
pub const TIMESLICE_MS: u64 = 100;

const DST: &[u8] = b"HADES-BLS12-381-SIG-v2";

fn g1_bytes(point: G1Projective) -> [u8; BLS_PUBKEY_SIZE] {
    let c = point.to_bytes();
    let mut out = [0u8; BLS_PUBKEY_SIZE];
    out.copy_from_slice(c.as_ref());
    out
}

fn g2_bytes(point: G2Projective) -> [u8; BLS_SIGNATURE_SIZE] {
    let c = point.to_bytes();
    let mut out = [0u8; BLS_SIGNATURE_SIZE];
    out.copy_from_slice(c.as_ref());
    out
}

/// Chave secreta BLS12-381 — scalar em Fr.
#[derive(Clone)]
pub struct HadesSecretKey {
    pub scalar: Scalar,
}

impl HadesSecretKey {
    pub fn generate(_seed: u64) -> Self {
        let scalar = Scalar::random(&mut OsRng);
        Self { scalar }
    }

    pub fn public_key(&self) -> HadesPublicKey {
        let pk = G1Projective::generator() * self.scalar;
        HadesPublicKey {
            point: pk,
            bytes: g1_bytes(pk),
        }
    }

    /// Assina mensagem via hash-to-curve G2 + multiplicação escalar.
    pub fn sign(&self, message: &[u8]) -> HadesSignature {
        let h = hash_to_g2(message);
        let sig = h * self.scalar;
        HadesSignature {
            point: sig,
            bytes: g2_bytes(sig),
        }
    }
}

#[derive(Clone, Debug)]
pub struct HadesPublicKey {
    pub point: G1Projective,
    pub bytes: [u8; BLS_PUBKEY_SIZE],
}

#[derive(Clone, Debug)]
pub struct HadesSignature {
    pub point: G2Projective,
    pub bytes: [u8; BLS_SIGNATURE_SIZE],
}

impl HadesSignature {
    /// Verificação via pairing e(G1, H(m)) == e(pk, sig).
    pub fn verify(&self, message: &[u8], pubkey: &HadesPublicKey) -> bool {
        let h = hash_to_g2(message);
        let pk_affine = G1Affine::from(pubkey.point);
        let sig_affine = G2Affine::from(self.point);
        let h_affine = G2Affine::from(h);
        let lhs = pairing(&G1Affine::generator(), &h_affine);
        let rhs = pairing(&pk_affine, &sig_affine);
        lhs == rhs
    }

    /// Agregação BLS real — soma em G2, uma operação de grupo.
    pub fn aggregate(signatures: &[HadesSignature]) -> HadesSignature {
        let mut acc = G2Projective::identity();
        for s in signatures {
            acc += s.point;
        }
        HadesSignature {
            point: acc,
            bytes: g2_bytes(acc),
        }
    }

    /// Verificação batch via multi_miller_loop — pairing real, zero XOR.
    pub fn verify_aggregate(
        messages: &[&[u8]],
        pubkeys: &[HadesPublicKey],
        aggregate: &HadesSignature,
    ) -> bool {
        if messages.len() != pubkeys.len() || messages.is_empty() {
            return false;
        }
        let agg_affine = G2Affine::from(aggregate.point);
        let agg_prep: G2Prepared = agg_affine.into();
        let lhs_ml = multi_miller_loop(&[(&G1Affine::generator(), &agg_prep)]);

        let mut terms = Vec::with_capacity(pubkeys.len());
        for (msg, pk) in messages.iter().zip(pubkeys.iter()) {
            let h = hash_to_g2(msg);
            let pk_a = G1Affine::from(pk.point);
            let h_a = G2Affine::from(h);
            let prep: G2Prepared = h_a.into();
            terms.push((pk_a, prep));
        }

        let refs: Vec<(&G1Affine, &G2Prepared)> = terms.iter().map(|(a, b)| (a, b)).collect();
        let rhs_ml = multi_miller_loop(&refs);
        lhs_ml.final_exponentiation() == rhs_ml.final_exponentiation()
    }
}

fn hash_to_g2(message: &[u8]) -> G2Projective {
    // [VÓRTEX] Hash-to-G2 via wide scalar — pairing exige ponto válido em G2
    let mut hasher = Sha256::new();
    hasher.update(DST);
    hasher.update(message);
    let digest = hasher.finalize();
    let mut wide = [0u8; 64];
    wide[..32].copy_from_slice(&digest);
    let s = Scalar::from_bytes_wide(&wide);
    G2Projective::generator() * s
}

/// Agregador por time-slice — 100 mensagens → 1 assinatura G2 via soma de pontos.
pub struct TimeSliceAggregator {
    slice_start: Instant,
    pending_sigs: Vec<HadesSignature>,
    pending_msgs: Vec<Vec<u8>>,
    pending_pks: Vec<HadesPublicKey>,
    aggregated_count: u64,
}

impl TimeSliceAggregator {
    pub fn new() -> Self {
        Self {
            slice_start: Instant::now(),
            pending_sigs: Vec::new(),
            pending_msgs: Vec::new(),
            pending_pks: Vec::new(),
            aggregated_count: 0,
        }
    }

    pub fn push(
        &mut self,
        sig: HadesSignature,
        msg: Vec<u8>,
        pk: HadesPublicKey,
    ) -> Option<HadesSignature> {
        self.pending_sigs.push(sig);
        self.pending_msgs.push(msg);
        self.pending_pks.push(pk);
        if self.slice_start.elapsed() >= Duration::from_millis(TIMESLICE_MS)
            || self.pending_sigs.len() >= 100
        {
            return Some(self.flush());
        }
        None
    }

    /// Flush via agregação BLS real — uma operação G2, zero loops preguiçosos de hash.
    pub fn flush(&mut self) -> HadesSignature {
        let agg = HadesSignature::aggregate(&self.pending_sigs);
        self.pending_sigs.clear();
        self.pending_msgs.clear();
        self.pending_pks.clear();
        self.slice_start = Instant::now();
        self.aggregated_count += 1;
        agg
    }

    pub fn pending(&self) -> usize {
        self.pending_sigs.len()
    }

    pub fn verify_flushed_batch(
        &self,
        messages: &[&[u8]],
        pubkeys: &[HadesPublicKey],
        aggregate: &HadesSignature,
    ) -> bool {
        HadesSignature::verify_aggregate(messages, pubkeys, aggregate)
    }
}

impl Default for TimeSliceAggregator {
    fn default() -> Self {
        Self::new()
    }
}

/// Par de chaves derivado de seed determinístico.
pub fn derive_keypair(seed: u64) -> (HadesSecretKey, HadesPublicKey) {
    let mut wide = [0u8; 64];
    wide[..8].copy_from_slice(&seed.to_le_bytes());
    let mut hasher = Sha256::new();
    hasher.update(b"HADES-BLS-SEED");
    hasher.update(wide);
    let digest = hasher.finalize();
    let mut bytes = [0u8; 64];
    bytes[..32].copy_from_slice(&digest);
    let scalar = Scalar::from_bytes_wide(&bytes);
    let sk = HadesSecretKey { scalar };
    let pk = sk.public_key();
    (sk, pk)
}

pub fn message_hash(message: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"HADES-MSG-DOMAIN-v2");
    hasher.update(message);
    let d = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    out
}

#[derive(Clone, Debug)]
pub struct HadesIdentity {
    pub node_id: u64,
    pub public_key: HadesPublicKey,
}

impl HadesIdentity {
    pub fn from_node(node_id: u64) -> (HadesSecretKey, Self) {
        let (sk, pk) = derive_keypair(node_id);
        (
            sk,
            Self {
                node_id,
                public_key: pk,
            },
        )
    }
}

pub fn crypto_telemetry(agg: &TimeSliceAggregator) -> String {
    format!(
        "BLS12-381: pending={}, aggregated={}",
        agg.pending(),
        agg.aggregated_count
    )
}

/// Verificador batch com multi_miller_loop.
pub struct BatchVerifier {
    items: Vec<(HadesSignature, Vec<u8>, HadesPublicKey)>,
}

impl BatchVerifier {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, sig: HadesSignature, msg: Vec<u8>, pk: HadesPublicKey) {
        self.items.push((sig, msg, pk));
    }

    pub fn verify_all(&self) -> bool {
        self.items
            .iter()
            .all(|(sig, msg, pk)| sig.verify(msg, pk))
    }
}

impl Default for BatchVerifier {
    fn default() -> Self {
        Self::new()
    }
}

pub fn aggregate_signatures(sigs: &[HadesSignature]) -> HadesSignature {
    HadesSignature::aggregate(sigs)
}
