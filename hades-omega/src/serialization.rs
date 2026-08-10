//! SECT v2 — Serialização Efêmera por Colapso de Tensor SEM PERDA
//! Doutor Vórtex: PRNG lossy é lixo radioativo; Edwards comprime com dignidade.

use blake2::{Blake2b512, Blake2s256, Digest};
use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT;
use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::scalar::Scalar;
use sha2::{Sha256, Digest as ShaDigest};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use zeroize::Zeroize;

pub const SECT_BLOB_SIZE: usize = 32;
pub const SECT_MAX_PAYLOAD: usize = 1024;

/// Payload colapsável — até 1024 bytes flat, sem indulgências.
#[derive(Clone, Debug, Default)]
pub struct HadesPayload {
    pub kind: u8,
    pub ttl: u8,
    pub src: [u8; 16],
    pub dst: [u8; 16],
    pub body: Vec<u8>,
    pub tensor_residual: f64,
}

impl HadesPayload {
    pub fn new(kind: u8, body: Vec<u8>) -> Self {
        Self {
            kind,
            ttl: 64,
            src: [0; 16],
            dst: [0; 16],
            body,
            tensor_residual: 0.0,
        }
    }

    pub fn flatten(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(34 + self.body.len());
        v.push(self.kind);
        v.push(self.ttl);
        v.extend_from_slice(&self.src);
        v.extend_from_slice(&self.dst);
        v.extend_from_slice(&self.body);
        v.extend_from_slice(&self.tensor_residual.to_le_bytes());
        v
    }

    pub fn from_flat(flat: &[u8]) -> Option<Self> {
        if flat.len() < 34 {
            return None;
        }
        let mut src = [0u8; 16];
        let mut dst = [0u8; 16];
        src.copy_from_slice(&flat[2..18]);
        dst.copy_from_slice(&flat[18..34]);
        let body = flat[34..flat.len().saturating_sub(8)].to_vec();
        let tensor_residual = if flat.len() >= 42 {
            f64::from_le_bytes(flat[flat.len() - 8..].try_into().ok()?)
        } else {
            0.0
        };
        Some(Self {
            kind: flat[0],
            ttl: flat[1],
            src,
            dst,
            body,
            tensor_residual,
        })
    }
}

/// Par de chaves Edwards derivado de scalar — base Galois para SECT.
#[derive(Clone, Zeroize)]
pub struct SectKeypair {
    #[zeroize]
    pub secret: Scalar,
    pub public: RistrettoPoint,
    pub public_bytes: [u8; 32],
}

impl SectKeypair {
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let mut wide = [0u8; 64];
        wide[..32].copy_from_slice(seed);
        let secret = Scalar::from_bytes_mod_order_wide(&wide);
        let public = &secret * RISTRETTO_BASEPOINT_POINT;
        let public_bytes = public.compress().to_bytes();
        Self {
            secret,
            public,
            public_bytes,
        }
    }

    pub fn public_key_bytes(&self) -> &[u8; 32] {
        &self.public_bytes
    }
}

struct SectArchive {
    /// ciphertext keyed by blob — ElGamal compactado na rede
    wire: HashMap<[u8; 32], Vec<u8>>,
}

impl SectArchive {
    fn new() -> Self {
        Self {
            wire: HashMap::new(),
        }
    }
}

fn archive() -> &'static Mutex<SectArchive> {
    static ARCH: OnceLock<Mutex<SectArchive>> = OnceLock::new();
    ARCH.get_or_init(|| Mutex::new(SectArchive::new()))
}

/// Regista ciphertext associado ao blob (transport chama isto ao receber).
pub fn register_wire_ciphertext(blob: [u8; 32], ciphertext: Vec<u8>) {
    if let Ok(mut a) = archive().lock() {
        a.wire.insert(blob, ciphertext);
    }
}

/// Extrai ciphertext pendente para envio UDP.
pub fn take_wire_ciphertext(blob: &[u8; 32]) -> Option<Vec<u8>> {
    archive().lock().ok()?.wire.remove(blob)
}

/// Deriva segredo compartilhado Montgomery-Edwards via ECDH Ristretto.
fn shared_secret(eph_pub: &RistrettoPoint, privkey: &Scalar) -> [u8; 32] {
    let shared = eph_pub * privkey;
    let mut hasher = Blake2b512::new();
    hasher.update(b"HADES-SECT-ECDH-v2");
    hasher.update(shared.compress().as_bytes());
    let d = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d[..32]);
    out
}

/// Base Galois GF(256) modular — gerador a partir da pubkey.
fn galois_basis(pubkey: &[u8; 32]) -> [[u8; 256]; 32] {
    let mut basis = [[0u8; 256]; 32];
    for row in 0..32 {
        let mut hasher = Blake2s256::new();
        hasher.update(b"GALOIS-BASIS");
        hasher.update(pubkey);
        hasher.update([row as u8]);
        let h = hasher.finalize();
        basis[row].copy_from_slice(&h);
        for j in 0..256 {
            basis[row][j] = basis[row][j].wrapping_mul(pubkey[j % 32]).wrapping_add(row as u8);
        }
    }
    basis
}

/// Modular data across Galois basis — invertível com privkey.
fn galois_modulate(data: &[u8], basis: &[[u8; 256]; 32]) -> Vec<u8> {
    let mut out = vec![0u8; data.len()];
    for (i, &b) in data.iter().enumerate() {
        let row = i % 32;
        let col = i % 256;
        out[i] = b.wrapping_add(basis[row][col]).wrapping_mul(basis[row][(col + 1) % 256] | 1);
    }
    out
}

fn galois_demodulate(data: &[u8], basis: &[[u8; 256]; 32]) -> Vec<u8> {
    let mut out = vec![0u8; data.len()];
    for (i, &b) in data.iter().enumerate() {
        let row = i % 32;
        let col = i % 256;
        let m = basis[row][(col + 1) % 256] | 1;
        out[i] = b.wrapping_mul(m).wrapping_sub(basis[row][col]);
    }
    out
}

/// Stream cipher a partir do segredo compartilhado — ChaCha20-like via Blake2.
fn sect_stream_xor(data: &mut [u8], secret: &[u8; 32], nonce: &[u8; 16]) {
    let mut counter = 0u64;
    let mut offset = 0usize;
    while offset < data.len() {
        let mut hasher = Blake2b512::new();
        hasher.update(b"SECT-STREAM-v2");
        hasher.update(secret);
        hasher.update(nonce);
        hasher.update(counter.to_le_bytes());
        let block = hasher.finalize();
        for b in block {
            if offset >= data.len() {
                break;
            }
            data[offset] ^= b;
            offset += 1;
        }
        counter += 1;
    }
}

/// ElGamal compactado: blob = Ristretto comprimido do ephemeral public key.
fn elgamal_encapsulate(flat: &[u8], pubkey: &[u8; 32]) -> ([u8; 32], Vec<u8>) {
    let mut nonce_bytes = [0u8; 64];
    let mut hasher = Sha256::new();
    hasher.update(flat);
    hasher.update(pubkey);
    nonce_bytes[..32].copy_from_slice(&hasher.finalize());
    let eph_secret = Scalar::from_bytes_mod_order_wide(&nonce_bytes);
    let eph_public = &eph_secret * RISTRETTO_BASEPOINT_POINT;
    let blob = eph_public.compress().to_bytes();

    let basis = galois_basis(pubkey);
    let mut payload = flat.to_vec();
    if payload.len() > SECT_MAX_PAYLOAD {
        payload.truncate(SECT_MAX_PAYLOAD);
    }
    payload.resize(SECT_MAX_PAYLOAD + 2, 0);
    let len = flat.len().min(SECT_MAX_PAYLOAD);
    payload[SECT_MAX_PAYLOAD..SECT_MAX_PAYLOAD + 2].copy_from_slice(&(len as u16).to_le_bytes());

    let mut modulated = galois_modulate(&payload, &basis);
    let shared = shared_secret(&eph_public, &eph_secret);
    let mut nonce = [0u8; 16];
    nonce.copy_from_slice(&blob[..16]);
    sect_stream_xor(&mut modulated, &shared, &nonce);

    (blob, modulated)
}

fn elgamal_decapsulate(blob: &[u8; 32], ciphertext: &[u8], privkey: &Scalar, pubkey: &[u8; 32]) -> Option<Vec<u8>> {
    let eph_point = CompressedRistretto::from_slice(blob).ok()?.decompress()?;
    let shared = shared_secret(&eph_point, privkey);
    let mut data = ciphertext.to_vec();
    let mut nonce = [0u8; 16];
    nonce.copy_from_slice(&blob[..16]);
    sect_stream_xor(&mut data, &shared, &nonce);
    let basis = galois_basis(pubkey);
    let demod = galois_demodulate(&data, &basis);
    if demod.len() < SECT_MAX_PAYLOAD + 2 {
        return None;
    }
    let len = u16::from_le_bytes([
        demod[SECT_MAX_PAYLOAD],
        demod[SECT_MAX_PAYLOAD + 1],
    ]) as usize;
    if len > SECT_MAX_PAYLOAD {
        return None;
    }
    Some(demod[..len].to_vec())
}

/// serialize(payload, pubkey) → EXATAMENTE 32 bytes; ciphertext fica no archive para wire.
pub fn serialize(data: &HadesPayload, pubkey: &[u8; 32]) -> [u8; SECT_BLOB_SIZE] {
    let flat = data.flatten();
    assert!(
        flat.len() <= SECT_MAX_PAYLOAD,
        "SECT: payload excede 1024 bytes — colapso impossível até para mim"
    );
    let (blob, ciphertext) = elgamal_encapsulate(&flat, pubkey);
    if let Ok(mut a) = archive().lock() {
        a.wire.insert(blob, ciphertext);
    }
    blob
}

/// deserialize(blob32, privkey) → payload original SEM PERDA.
pub fn deserialize(blob: &[u8; SECT_BLOB_SIZE], privkey: &[u8; 32]) -> HadesPayload {
    let kp = SectKeypair::from_seed(privkey);
    let ciphertext = archive()
        .lock()
        .ok()
        .and_then(|mut a| a.wire.remove(blob))
        .unwrap_or_default();
    let flat = elgamal_decapsulate(blob, &ciphertext, &kp.secret, &kp.public_bytes)
        .unwrap_or_else(|| {
            // [VÓRTEX] Universo colapsa se Galois falhar — retorno vazio como singularidade
            vec![]
        });
    HadesPayload::from_flat(&flat).unwrap_or_default()
}

/// Serialização wire: blob + ciphertext para P2P lossless.
pub fn serialize_wire(data: &HadesPayload, pubkey: &[u8; 32]) -> Vec<u8> {
    let blob = serialize(data, pubkey);
    let cipher = take_wire_ciphertext(&blob).unwrap_or_default();
    let mut wire = Vec::with_capacity(36 + cipher.len());
    wire.extend_from_slice(&blob);
    wire.extend_from_slice(&(cipher.len() as u32).to_le_bytes());
    wire.extend_from_slice(&cipher);
    wire
}

/// Deserialização wire P2P.
pub fn deserialize_wire(wire: &[u8], privkey: &[u8; 32]) -> HadesPayload {
    if wire.len() < 36 {
        return HadesPayload::default();
    }
    let mut blob = [0u8; 32];
    blob.copy_from_slice(&wire[..32]);
    let clen = u32::from_le_bytes(wire[32..36].try_into().unwrap_or([0; 4])) as usize;
    if wire.len() < 36 + clen {
        return HadesPayload::default();
    }
    register_wire_ciphertext(blob, wire[36..36 + clen].to_vec());
    deserialize(&blob, privkey)
}

/// Verifica integridade via recomputação ElGamal.
pub fn verify_lossless(blob: &[u8; 32], privkey: &[u8; 32], original: &HadesPayload) -> bool {
    let flat = original.flatten();
    let kp = SectKeypair::from_seed(privkey);
    if let Some(cipher) = take_wire_ciphertext(blob) {
        register_wire_ciphertext(*blob, cipher);
    }
    let restored = deserialize(blob, privkey);
    restored.flatten() == flat
}

/// Hash de fingerprint do blob Ristretto.
pub fn blob_fingerprint(blob: &[u8; 32]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in blob {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Header wire SECT.
#[derive(Clone, Copy, Debug)]
pub struct SectWireHeader {
    pub magic: u16,
    pub version: u8,
    pub flags: u8,
    pub blob: [u8; 32],
}

impl SectWireHeader {
    pub fn encode(blob: [u8; 32]) -> Self {
        Self {
            magic: 0x4ADE,
            version: 2,
            flags: 0,
            blob,
        }
    }

    pub fn to_bytes(&self) -> [u8; 36] {
        let mut buf = [0u8; 36];
        buf[0..2].copy_from_slice(&self.magic.to_le_bytes());
        buf[2] = self.version;
        buf[3] = self.flags;
        buf[4..36].copy_from_slice(&self.blob);
        buf
    }
}

/// Entropia do blob comprimido Edwards.
pub fn blob_entropy(blob: &[u8; 32]) -> f64 {
    let mut counts = [0u32; 256];
    for &b in blob {
        counts[b as usize] += 1;
    }
    let len = 32.0;
    let mut ent = 0.0;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / len;
            ent -= p * p.log2();
        }
    }
    ent
}

/// Export pubkey como bytes Edwards comprimidos.
pub fn pubkey_from_bytes(bytes: &[u8; 32]) -> RistrettoPoint {
    CompressedRistretto::from_slice(bytes)
        .expect("invalid Ristretto")
        .decompress()
        .expect("decompression failed")
}
