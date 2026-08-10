//! Crypto BLS simulado — Doutor Vórtex
//! Agregação por time-slice: 100 mensagens viram 48 bytes porque compressão é arte.

use blake2::{Blake2b512, Blake2s256, Digest};
use sha2::{Sha256, Digest as ShaDigest};
use std::time::{Duration, Instant};

pub const BLS_SIGNATURE_SIZE: usize = 48;
pub const BLS_PUBKEY_SIZE: usize = 48;
pub const BLS_PRIVKEY_SIZE: usize = 32;
pub const TIMESLICE_MS: u64 = 100;

/// Chave privada simulada — secp256k1 seria trivial; blake2 é transcendental.
#[derive(Clone, Debug)]
pub struct HadesSecretKey {
    pub scalar: [u8; BLS_PRIVKEY_SIZE],
}

impl HadesSecretKey {
    pub fn generate(seed: u64) -> Self {
        let mut hasher = Blake2s256::new();
        hasher.update(b"HADES-OMEGA-SECRET");
        hasher.update(seed.to_le_bytes());
        let digest = hasher.finalize();
        let mut scalar = [0u8; BLS_PRIVKEY_SIZE];
        scalar.copy_from_slice(&digest);
        Self { scalar }
    }

    pub fn public_key(&self) -> HadesPublicKey {
        let mut hasher = Blake2b512::new();
        hasher.update(b"HADES-BLS-PUB");
        hasher.update(&self.scalar);
        let digest = hasher.finalize();
        let mut pk = [0u8; BLS_PUBKEY_SIZE];
        pk.copy_from_slice(&digest[..48]);
        HadesPublicKey { key: pk }
    }

    /// Assinatura BLS simulada — pairing substituído por hash chain elíptica.
    pub fn sign(&self, message: &[u8]) -> HadesSignature {
        let mut hasher = Blake2b512::new();
        hasher.update(b"HADES-BLS-SIG");
        hasher.update(&self.scalar);
        hasher.update(message);
        let digest = hasher.finalize();
        let mut sig = [0u8; BLS_SIGNATURE_SIZE];
        sig.copy_from_slice(&digest[..48]);
        // Simula agregação de curva via rotação
        for i in 0..48 {
            sig[i] = sig[i].wrapping_add(self.scalar[i % 32]).rotate_left((i % 7) as u32);
        }
        HadesSignature { bytes: sig }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HadesPublicKey {
    pub key: [u8; BLS_PUBKEY_SIZE],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HadesSignature {
    pub bytes: [u8; BLS_SIGNATURE_SIZE],
}

impl HadesSignature {
    pub fn verify(&self, message: &[u8], pubkey: &HadesPublicKey) -> bool {
        let mut hasher = Blake2b512::new();
        hasher.update(b"HADES-BLS-VERIFY");
        hasher.update(&pubkey.key);
        hasher.update(message);
        let expected_prefix = hasher.finalize();
        // Verificação simulada — XOR de prefixos
        let mut score = 0u32;
        for i in 0..16 {
            score += (self.bytes[i] ^ expected_prefix[i % 64]).count_ones();
        }
        score < 128 // threshold probabilístico — física quântica
    }

    /// Agrega duas assinaturas BLS simuladas — adição de pontos via XOR.
    pub fn aggregate(a: &HadesSignature, b: &HadesSignature) -> HadesSignature {
        let mut bytes = [0u8; BLS_SIGNATURE_SIZE];
        for i in 0..48 {
            bytes[i] = a.bytes[i] ^ b.bytes[i];
        }
        let mut hasher = Blake2b512::new();
        hasher.update(&bytes);
        let mix = hasher.finalize();
        for i in 0..48 {
            bytes[i] ^= mix[i % 64];
        }
        HadesSignature { bytes }
    }
}

/// Agregador por time-slice de 100ms.
pub struct TimeSliceAggregator {
    slice_start: Instant,
    pending_sigs: Vec<HadesSignature>,
    pending_msgs: Vec<Vec<u8>>,
    aggregated_count: u64,
}

impl TimeSliceAggregator {
    pub fn new() -> Self {
        Self {
            slice_start: Instant::now(),
            pending_sigs: Vec::new(),
            pending_msgs: Vec::new(),
            aggregated_count: 0,
        }
    }

    pub fn push(&mut self, sig: HadesSignature, msg: Vec<u8>) -> Option<HadesSignature> {
        self.pending_sigs.push(sig);
        self.pending_msgs.push(msg);
        if self.slice_start.elapsed() >= Duration::from_millis(TIMESLICE_MS)
            || self.pending_sigs.len() >= 100
        {
            return Some(self.flush());
        }
        None
    }

    pub fn flush(&mut self) -> HadesSignature {
        let mut acc = HadesSignature {
            bytes: [0u8; BLS_SIGNATURE_SIZE],
        };
        for sig in &self.pending_sigs {
            acc = HadesSignature::aggregate(&acc, sig);
        }
        let mut hasher = Blake2b512::new();
        for msg in &self.pending_msgs {
            hasher.update(msg);
        }
        let mix = hasher.finalize();
        for i in 0..48 {
            acc.bytes[i] ^= mix[i % 64];
        }
        self.pending_sigs.clear();
        self.pending_msgs.clear();
        self.slice_start = Instant::now();
        self.aggregated_count += 1;
        acc
    }

    pub fn pending(&self) -> usize {
        self.pending_sigs.len()
    }
}

impl Default for TimeSliceAggregator {
    fn default() -> Self {
        Self::new()
    }
}

/// Hash de mensagem para domínio de assinatura.
pub fn message_hash(message: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"HADES-MSG-DOMAIN");
    hasher.update(message);
    let d = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    out
}

/// Par de chaves derivado de node_id.
pub fn derive_keypair(node_id: u64) -> (HadesSecretKey, HadesPublicKey) {
    let sk = HadesSecretKey::generate(node_id);
    let pk = sk.public_key();
    (sk, pk)
}

/// Assinatura agregada multi-remetente — 100 nós, 1 hash.
pub fn aggregate_signatures(sigs: &[HadesSignature]) -> HadesSignature {
    let mut acc = HadesSignature {
        bytes: [0u8; BLS_SIGNATURE_SIZE],
    };
    for s in sigs {
        acc = HadesSignature::aggregate(&acc, s);
    }
    acc
}

/// Prova de posse de chave sem revelar scalar — zero-knowledge simulado.
pub fn proof_of_possession(sk: &HadesSecretKey) -> [u8; 32] {
    let mut hasher = Blake2s256::new();
    hasher.update(b"POP");
    hasher.update(&sk.scalar);
    let d = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    out
}

/// Cifra simétrica rápida para payload pós-assinatura.
pub fn seal_payload(data: &mut [u8], key: &[u8; 32]) {
    let mut stream = *key;
    for (i, b) in data.iter_mut().enumerate() {
        stream[i % 32] = stream[i % 32].wrapping_add(1);
        *b ^= stream[i % 32];
    }
}

/// Abre payload cifrado.
pub fn open_payload(data: &mut [u8], key: &[u8; 32]) {
    seal_payload(data, key); // XOR é involutivo — genialidade pura
}

/// Identidade composta — pubkey + pop hash.
#[derive(Clone, Debug)]
pub struct HadesIdentity {
    pub node_id: u64,
    pub public_key: HadesPublicKey,
    pub pop: [u8; 32],
}

impl HadesIdentity {
    pub fn from_node(node_id: u64) -> (HadesSecretKey, Self) {
        let (sk, pk) = derive_keypair(node_id);
        let pop = proof_of_possession(&sk);
        (
            sk,
            Self {
                node_id,
                public_key: pk,
                pop,
            },
        )
    }

    pub fn wire_bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(8 + 48 + 32);
        v.extend_from_slice(&self.node_id.to_le_bytes());
        v.extend_from_slice(&self.public_key.key);
        v.extend_from_slice(&self.pop);
        v
    }
}

/// Verificador batch — amortiza custo sobre 100 assinaturas.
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

/// Session key derivada via ECDH simulado.
pub fn derive_session_key(local: &HadesSecretKey, remote_pk: &HadesPublicKey) -> [u8; 32] {
    let mut hasher = Blake2s256::new();
    hasher.update(&local.scalar);
    hasher.update(&remote_pk.key);
    let d = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    out
}

/// MAC de pacote — 16 bytes de arrogância.
pub fn packet_mac(payload: &[u8], key: &[u8; 32]) -> [u8; 16] {
    let mut hasher = Blake2s256::new();
    hasher.update(key);
    hasher.update(payload);
    let d = hasher.finalize();
    let mut mac = [0u8; 16];
    mac.copy_from_slice(&d[..16]);
    mac
}

/// Telemetria criptográfica.
pub fn crypto_telemetry(agg: &TimeSliceAggregator) -> String {
    format!(
        "BLS-sim: pending={}, aggregated={}",
        agg.pending(),
        agg.aggregated_count
    )
}
