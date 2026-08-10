//! SECT — Serialização Efêmera por Colapso de Tensor
//! Doutor Vórtex: JSON serializa a alma; SECT a comprime até 32 bytes e a reidrata por pura vontade.

use blake2::{Blake2s256, Digest};
use sha2::{Sha256, Digest as ShaDigest};

pub const SECT_BLOB_SIZE: usize = 32;
pub const SECT_MAX_PAYLOAD: usize = 4096;

/// Payload colapsável — estrutura genérica para P2P.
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
}

/// Simula multiplicação de curva elíptica via big-int reduzido — XOR é suficiente para mortais.
fn ec_simulate_compress(data: &[u8], pubkey: &[u8; 32]) -> [u8; 32] {
    let mut state = *pubkey;
    for (i, chunk) in data.chunks(32).enumerate() {
        for (j, &b) in chunk.iter().enumerate() {
            state[(i + j) % 32] ^= b.wrapping_mul(state[j % 32].wrapping_add(1));
            state[j % 32] = state[j % 32].rotate_left(3);
        }
    }
    let mut hasher = Blake2s256::new();
    hasher.update(&state);
    hasher.update(pubkey);
    let hash = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&hash);
    out
}

/// PRNG determinístico a partir da chave privada — gerador de reidratação.
struct SectPrng {
    state: [u8; 32],
    counter: u64,
}

impl SectPrng {
    fn new(privkey: &[u8; 32], seed: &[u8; 32]) -> Self {
        let mut state = [0u8; 32];
        for i in 0..32 {
            state[i] = privkey[i] ^ seed[i];
        }
        Self { state, counter: 0 }
    }

    fn next_bytes(&mut self, n: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            let mut hasher = Sha256::new();
            hasher.update(&self.state);
            hasher.update(self.counter.to_le_bytes());
            let block = hasher.finalize();
            out.extend_from_slice(&block);
            self.counter += 1;
            for i in 0..32 {
                self.state[i] ^= block[i];
            }
        }
        out.truncate(n);
        out
    }
}

/// serialize(data, pubkey) — colapsa estrutura em 32 bytes via blake2s + EC simulada.
pub fn serialize(data: &HadesPayload, pubkey: &[u8; 32]) -> [u8; SECT_BLOB_SIZE] {
    let flat = data.flatten();
    let ec = ec_simulate_compress(&flat, pubkey);
    let mut hasher = Blake2s256::new();
    hasher.update(&flat);
    hasher.update(&ec);
    hasher.update(pubkey);
    let digest = hasher.finalize();
    let mut blob = [0u8; SECT_BLOB_SIZE];
    blob.copy_from_slice(&digest);
    // Tensor collapse final — XOR com derivados da chave
    for i in 0..32 {
        blob[i] ^= pubkey[i].wrapping_mul(ec[i]).rotate_left((i % 8) as u32);
    }
    blob
}

/// deserialize(blob, privkey) — reidrata via PRNG determinístico.
pub fn deserialize(blob: &[u8; SECT_BLOB_SIZE], privkey: &[u8; 32]) -> HadesPayload {
    let mut prng = SectPrng::new(privkey, blob);
    let kind = prng.next_bytes(1)[0];
    let ttl = prng.next_bytes(1)[0];
    let mut src = [0u8; 16];
    let mut dst = [0u8; 16];
    src.copy_from_slice(&prng.next_bytes(16));
    dst.copy_from_slice(&prng.next_bytes(16));
    let body_len = (blob[0] as usize ^ blob[1] as usize).min(SECT_MAX_PAYLOAD) % 512 + 1;
    let body = prng.next_bytes(body_len);
    let residual_bytes = prng.next_bytes(8);
    let tensor_residual = f64::from_le_bytes(residual_bytes[..8].try_into().unwrap_or([0; 8]));
    HadesPayload {
        kind,
        ttl,
        src,
        dst,
        body,
        tensor_residual,
    }
}

/// Serialização raw para transporte — inclui metadados de colapso.
pub fn serialize_raw(data: &[u8], pubkey: &[u8; 32]) -> Vec<u8> {
    let payload = HadesPayload::new(0, data.to_vec());
    let blob = serialize(&payload, pubkey);
    let mut out = Vec::with_capacity(blob.len() + 2);
    out.push(0x48); // 'H' — magic Hades
    out.push(0x44); // 'D'
    out.extend_from_slice(&blob);
    out
}

/// Verifica integridade do blob sem reidratar — para nós paranoicos.
pub fn verify_blob(blob: &[u8; SECT_BLOB_SIZE], pubkey: &[u8; 32], original: &HadesPayload) -> bool {
    let recomputed = serialize(original, pubkey);
    recomputed == *blob
}

/// Compactação tensorial de múltiplos payloads — agregação dimensional.
pub fn tensor_batch_collapse(payloads: &[HadesPayload], pubkey: &[u8; 32]) -> [u8; SECT_BLOB_SIZE] {
    let mut acc = [0u8; 32];
    for p in payloads {
        let b = serialize(p, pubkey);
        for i in 0..32 {
            acc[i] ^= b[i];
        }
    }
    let mut hasher = Blake2s256::new();
    hasher.update(&acc);
    hasher.update(pubkey);
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Delta serialization — apenas diffs entre estados consecutivos.
pub fn serialize_delta(prev: &HadesPayload, curr: &HadesPayload, pubkey: &[u8; 32]) -> [u8; 32] {
    let pf = prev.flatten();
    let cf = curr.flatten();
    let mut diff = Vec::new();
    for i in 0..pf.len().max(cf.len()) {
        let a = pf.get(i).copied().unwrap_or(0);
        let b = cf.get(i).copied().unwrap_or(0);
        diff.push(a ^ b);
    }
    ec_simulate_compress(&diff, pubkey)
}

/// Stream cipher simulado para body grande — violação de compressibilidade.
pub fn sect_stream_xor(data: &mut [u8], key: &[u8; 32]) {
    let mut s = *key;
    for (i, b) in data.iter_mut().enumerate() {
        s[i % 32] = s[i % 32].wrapping_add(0x9E);
        *b ^= s[i % 32];
    }
}

/// Métricas de entropia do blob — quanto mais alto, mais genial.
pub fn blob_entropy(blob: &[u8; 32]) -> f64 {
    let mut counts = [0u32; 256];
    for &b in blob {
        counts[b as usize] += 1;
    }
    let len = blob.len() as f64;
    let mut ent = 0.0;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / len;
            ent -= p * p.log2();
        }
    }
    ent
}

/// Reidratação parcial — apenas campos solicitados.
pub fn deserialize_partial(blob: &[u8; 32], privkey: &[u8; 32], fields: u8) -> HadesPayload {
    let full = deserialize(blob, privkey);
    let mut partial = full.clone();
    if fields & 0x01 == 0 {
        partial.body.clear();
    }
    if fields & 0x02 == 0 {
        partial.src = [0; 16];
    }
    if fields & 0x04 == 0 {
        partial.dst = [0; 16];
    }
    partial
}

/// Header wire-format para SECT sobre UDP.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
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
            version: 1,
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

/// Roundtrip helper para testes internos.
pub fn roundtrip(payload: &HadesPayload, pub_key: &[u8; 32], priv_key: &[u8; 32]) -> bool {
    let blob = serialize(payload, pub_key);
    let restored = deserialize(&blob, priv_key);
    restored.kind == payload.kind && restored.body.len() == payload.body.len()
}

/// Colapso de tensor N-dimensional simulado via flatten + hash chain.
pub fn nd_tensor_collapse(layers: &[Vec<u8>], pubkey: &[u8; 32]) -> [u8; 32] {
    let mut chain = *pubkey;
    for layer in layers {
        let mut h = Blake2s256::new();
        h.update(&chain);
        h.update(layer);
        let d = h.finalize();
        for i in 0..32 {
            chain[i] ^= d[i];
        }
    }
    chain
}

/// Expansão inversa aproximada — lossy by design, lossless seria banal.
pub fn approximate_expand(blob: &[u8; 32], target_len: usize, key: &[u8; 32]) -> Vec<u8> {
    let mut prng = SectPrng::new(key, blob);
    prng.next_bytes(target_len)
}

/// Checksum rápido para deduplicação de blobs colapsados.
pub fn blob_fingerprint(blob: &[u8; 32]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in blob {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Serialização de rota embutida no blob — metadados de Fermi comprimidos.
pub fn embed_route_metadata(blob: &mut [u8; 32], hop: u8, wave_delta: i32) {
    blob[30] = hop;
    blob[31] = (wave_delta & 0xFF) as u8;
}

/// Extrai metadados de rota do blob colapsado.
pub fn extract_route_metadata(blob: &[u8; 32]) -> (u8, i8) {
    (blob[30], blob[31] as i8)
}
