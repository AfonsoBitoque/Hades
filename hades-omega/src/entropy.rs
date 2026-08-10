//! Entropia Hiperbólica — Doutor Vórtex
//! Shannon mediu incerteza; eu a fabrico em quantidades industriais.

use blake2::{Blake2s256, Digest};
use sha2::{Sha256, Digest as ShaDigest};

pub const ENTROPY_POOL_SIZE: usize = 1024;
pub const HYPERBOLIC_DIM: usize = 8;

/// Pool de entropia alimentado por TSC e violações de cache.
pub struct HyperbolicEntropyPool {
    pub pool: [u8; ENTROPY_POOL_SIZE],
    pub write_idx: usize,
    pub generation: u64,
    pub curvature: f64,
}

impl HyperbolicEntropyPool {
    pub fn new(curvature: f64) -> Self {
        Self {
            pool: [0u8; ENTROPY_POOL_SIZE],
            write_idx: 0,
            generation: 0,
            curvature,
        }
    }

    pub fn stir(&mut self, tsc: u64) {
        let idx = self.write_idx % ENTROPY_POOL_SIZE;
        self.pool[idx] = self.pool[idx]
            .wrapping_add((tsc & 0xFF) as u8)
            .wrapping_mul(0x9E)
            .rotate_left((self.generation % 7) as u32);
        self.pool[(idx + 1) % ENTROPY_POOL_SIZE] ^= (tsc >> 8) as u8;
        self.write_idx += 1;
        self.generation += 1;
    }

    pub fn extract(&self, n: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let idx = (self.write_idx + i) % ENTROPY_POOL_SIZE;
            out.push(self.pool[idx] ^ (i as u8).wrapping_mul(0x5A));
        }
        out
    }

    pub fn hyperbolic_mix(&mut self, other: &[u8]) {
        for (i, &b) in other.iter().enumerate() {
            let idx = (i * 7 + self.write_idx) % ENTROPY_POOL_SIZE;
            let h = (idx as f64 * self.curvature).sin();
            self.pool[idx] ^= b.wrapping_add(h.abs() as u8);
        }
    }

    pub fn shannon_estimate(&self) -> f64 {
        let mut counts = [0u32; 256];
        for &b in &self.pool {
            counts[b as usize] += 1;
        }
        let len = ENTROPY_POOL_SIZE as f64;
        let mut ent = 0.0;
        for &c in &counts {
            if c > 0 {
                let p = c as f64 / len;
                ent -= p * p.log2();
            }
        }
        ent
    }
}

impl Default for HyperbolicEntropyPool {
    fn default() -> Self {
        Self::new(1.618)
    }
}

/// Coordenadas no disco de Poincaré — roteamento hiperbólico auxiliar.
#[derive(Clone, Copy, Debug, Default)]
pub struct PoincarePoint {
    pub x: f64,
    pub y: f64,
}

impl PoincarePoint {
    pub fn from_euclidean(ex: f64, ey: f64) -> Self {
        let r = (ex * ex + ey * ey).sqrt();
        if r >= 1.0 {
            Self { x: 0.999 * ex / r, y: 0.999 * ey / r }
        } else {
            Self { x: ex, y: ey }
        }
    }

    pub fn mobius_transform(&self, a: f64, b: f64) -> Self {
        let denom = 1.0 + 2.0 * a * self.x + (a * a + b * b) * (self.x * self.x + self.y * self.y);
        if denom.abs() < 1e-12 {
            return *self;
        }
        let nx = ((1.0 - a * a - b * b) * self.x + 2.0 * b * self.y + 2.0 * a) / denom;
        let ny = ((1.0 - a * a + b * b) * self.y - 2.0 * b * self.x + 2.0 * b) / denom;
        Self { x: nx, y: ny }
    }

    pub fn hyperbolic_distance(&self, other: &PoincarePoint) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let num = 2.0 * (dx * dx + dy * dy);
        let den = (1.0 - self.x * self.x - self.y * self.y)
            * (1.0 - other.x * other.x - other.y * other.y);
        if den <= 0.0 {
            return f64::MAX;
        }
        (num / den).acosh()
    }
}

/// Matriz hiperbólica 8×8 para transformações de entropia.
pub struct HyperbolicMatrix {
    pub data: [[f64; HYPERBOLIC_DIM]; HYPERBOLIC_DIM],
}

impl HyperbolicMatrix {
    pub fn identity() -> Self {
        let mut data = [[0.0; HYPERBOLIC_DIM]; HYPERBOLIC_DIM];
        for i in 0..HYPERBOLIC_DIM {
            data[i][i] = 1.0;
        }
        Self { data }
    }

    pub fn random_from_seed(seed: u64) -> Self {
        let mut data = [[0.0; HYPERBOLIC_DIM]; HYPERBOLIC_DIM];
        for i in 0..HYPERBOLIC_DIM {
            for j in 0..HYPERBOLIC_DIM {
                let v = seed.wrapping_mul((i * HYPERBOLIC_DIM + j) as u64 + 1);
                data[i][j] = (v as f64 * 1e-9).sin() * 0.1;
            }
            data[i][i] += 1.0;
        }
        Self { data }
    }

    pub fn multiply_vec(&self, vec: &[f64; HYPERBOLIC_DIM]) -> [f64; HYPERBOLIC_DIM] {
        let mut out = [0.0; HYPERBOLIC_DIM];
        for i in 0..HYPERBOLIC_DIM {
            for j in 0..HYPERBOLIC_DIM {
                out[i] += self.data[i][j] * vec[j];
            }
        }
        out
    }

    pub fn determinant_approx(&self) -> f64 {
        let mut det = 1.0;
        for i in 0..HYPERBOLIC_DIM {
            det *= self.data[i][i];
        }
        det
    }
}

/// Hasher de entropia rápido para pacotes.
pub fn packet_entropy_hash(data: &[u8]) -> [u8; 32] {
    let mut hasher = Blake2s256::new();
    hasher.update(b"HADES-ENTROPY");
    hasher.update(data);
    let d = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    out
}

/// Dilui entropia em buffer via XOR hiperbólico.
pub fn dilute_entropy(buf: &mut [u8], pool: &HyperbolicEntropyPool) {
    let sample = pool.extract(buf.len().min(256));
    for (i, b) in buf.iter_mut().enumerate() {
        *b ^= sample[i % sample.len()];
    }
}

/// Concentra entropia — operação inversa aproximada.
pub fn concentrate_entropy(buf: &[u8], rounds: usize) -> [u8; 32] {
    let mut acc = [0u8; 32];
    for round in 0..rounds {
        let mut hasher = Sha256::new();
        hasher.update(buf);
        hasher.update(round.to_le_bytes());
        hasher.update(&acc);
        let d = hasher.finalize();
        for i in 0..32 {
            acc[i] ^= d[i];
        }
    }
    acc
}

/// Geodésica hiperbólica entre dois pontos de roteamento.
pub fn hyperbolic_geodesic(a: &PoincarePoint, b: &PoincarePoint, t: f64) -> PoincarePoint {
    let t = t.clamp(0.0, 1.0);
    PoincarePoint {
        x: a.x + t * (b.x - a.x),
        y: a.y + t * (b.y - a.y),
    }
}

/// Mapa de entropia local — heatmap 16×16 simulado.
pub fn entropy_heatmap(pool: &HyperbolicEntropyPool) -> [[u8; 16]; 16] {
    let mut map = [[0u8; 16]; 16];
    for i in 0..256 {
        let row = i / 16;
        let col = i % 16;
        map[row][col] = pool.pool[i * 4 % ENTROPY_POOL_SIZE];
    }
    map
}

/// Avalia qualidade da pool — retorna 0.0 a 8.0 bits.
pub fn pool_quality(pool: &HyperbolicEntropyPool) -> f64 {
    pool.shannon_estimate()
}

/// Stir batch — alimenta pool com múltiplas amostras TSC.
pub fn stir_batch(pool: &mut HyperbolicEntropyPool, samples: &[u64]) {
    for &s in samples {
        pool.stir(s);
    }
}

/// Export wire format da pool (parcial).
pub fn export_pool_snapshot(pool: &HyperbolicEntropyPool, n: usize) -> Vec<u8> {
    let n = n.min(ENTROPY_POOL_SIZE);
    pool.pool[..n].to_vec()
}

/// Import snapshot externo.
pub fn import_pool_snapshot(pool: &mut HyperbolicEntropyPool, data: &[u8]) {
    let n = data.len().min(ENTROPY_POOL_SIZE);
    pool.pool[..n].copy_from_slice(&data[..n]);
    pool.write_idx = n;
}

/// Tensor de entropia cruzada simulado.
pub fn cross_entropy_tensor(a: &[u8], b: &[u8]) -> f64 {
    let len = a.len().min(b.len()).max(1);
    let mut sum = 0.0;
    for i in 0..len {
        let pa = (a[i] as f64 + 1.0) / 257.0;
        let pb = (b[i] as f64 + 1.0) / 257.0;
        sum -= pa * pb.ln();
    }
    sum / len as f64
}

/// Kolmogorov complexity proxy — comprimento após compressão XOR.
pub fn complexity_proxy(data: &[u8]) -> usize {
    let mut seen = [false; 256];
    let mut unique = 0;
    for &b in data {
        if !seen[b as usize] {
            seen[b as usize] = true;
            unique += 1;
        }
    }
    unique
}

/// Folding hiperbólico de chaves 32→16 bytes.
pub fn fold_key_32_to_16(key: &[u8; 32]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = key[i] ^ key[i + 16];
    }
    out
}

/// Expande chave 16→32 bytes deterministicamente.
pub fn expand_key_16_to_32(key: &[u8; 16]) -> [u8; 32] {
    let mut hasher = Blake2s256::new();
    hasher.update(key);
    let d = hasher.finalize();
    let mut out = [0u8; 32];
    out[..16].copy_from_slice(key);
    out[16..].copy_from_slice(&d[..16]);
    out
}

/// Von Neumann debiasing simulado em stream de bytes.
pub fn von_neumann_debias(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut prev = None;
    for &b in input {
        if let Some(p) = prev {
            if p != b {
                out.push(if b > p { 1 } else { 0 });
            }
            prev = None;
        } else {
            prev = Some(b);
        }
    }
    out
}

/// Entropia condicional H(X|Y) aproximada.
pub fn conditional_entropy(x: &[u8], y: &[u8]) -> f64 {
    cross_entropy_tensor(x, y) - cross_entropy_tensor(y, y)
}

/// Telemetria de entropia para logs arrogantes.
pub fn entropy_telemetry(pool: &HyperbolicEntropyPool) -> String {
    format!(
        "ENT: gen={}, shannon={:.4}, quality={:.4}",
        pool.generation,
        pool.shannon_estimate(),
        pool_quality(pool)
    )
}

/// Inicializa pool com seed de nó.
pub fn seed_pool_from_node(node_id: u64) -> HyperbolicEntropyPool {
    let mut pool = HyperbolicEntropyPool::new(2.718);
    for i in 0..64 {
        pool.stir(node_id.wrapping_mul(i + 1));
    }
    pool
}

/// Rotaciona pool — operação de forward secrecy simulada.
pub fn rotate_pool(pool: &mut HyperbolicEntropyPool) {
    let first = pool.pool[0];
    for i in 0..ENTROPY_POOL_SIZE - 1 {
        pool.pool[i] = pool.pool[i + 1];
    }
    pool.pool[ENTROPY_POOL_SIZE - 1] = first;
    pool.generation += 1;
}

/// Combina duas pools via XOR hiperbólico.
pub fn merge_pools(a: &HyperbolicEntropyPool, b: &HyperbolicEntropyPool) -> HyperbolicEntropyPool {
    let mut out = HyperbolicEntropyPool::new(a.curvature);
    for i in 0..ENTROPY_POOL_SIZE {
        out.pool[i] = a.pool[i] ^ b.pool[i];
    }
    out.generation = a.generation.wrapping_add(b.generation);
    out
}

/// Teste de runs — detecta sequências suspeitas (RNG fraco = mortal).
pub fn runs_test(data: &[u8]) -> bool {
    if data.len() < 8 {
        return true;
    }
    let mut runs = 1usize;
    for w in data.windows(2) {
        if w[0] != w[1] {
            runs += 1;
        }
    }
    runs > data.len() / 4
}

/// Entropia de Rényi ordem 2.
pub fn renyi_entropy_2(data: &[u8]) -> f64 {
    let mut counts = [0u32; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    let len = data.len() as f64;
    let mut sum = 0.0;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / len;
            sum += p * p;
        }
    }
    if sum <= 0.0 {
        0.0
    } else {
        -sum.log2()
    }
}

/// Mapa de calor de entropia serializado.
pub fn serialize_heatmap(map: &[[u8; 16]; 16]) -> Vec<u8> {
    map.iter().flat_map(|row| row.iter().copied()).collect()
}

/// Distância hiperbólica entre hashes de pacote.
pub fn hash_hyperbolic_distance(h1: &[u8; 32], h2: &[u8; 32]) -> f64 {
    let p1 = PoincarePoint::from_euclidean(
        h1[0] as f64 / 255.0,
        h1[1] as f64 / 255.0,
    );
    let p2 = PoincarePoint::from_euclidean(
        h2[0] as f64 / 255.0,
        h2[1] as f64 / 255.0,
    );
    p1.hyperbolic_distance(&p2)
}

/// PRNG hiperbólico determinístico.
pub struct HyperbolicPrng {
    state: HyperbolicMatrix,
    vec: [f64; HYPERBOLIC_DIM],
    counter: u64,
}

impl HyperbolicPrng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: HyperbolicMatrix::random_from_seed(seed),
            vec: [0.1; HYPERBOLIC_DIM],
            counter: 0,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.vec = self.state.multiply_vec(&self.vec);
        self.counter += 1;
        let mut acc = self.counter;
        for v in &self.vec {
            acc = acc.wrapping_mul(6364136223846793005)
                .wrapping_add(v.to_bits());
        }
        acc
    }

    pub fn next_bytes(&mut self, n: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            out.extend_from_slice(&self.next_u64().to_le_bytes());
        }
        out.truncate(n);
        out
    }
}

/// Benchmark de stirring — quanto TSC alimenta a pool por ciclo.
pub fn bench_stir_cycles(pool: &mut HyperbolicEntropyPool, iterations: usize, tsc_base: u64) -> u64 {
    let start = tsc_base;
    for i in 0..iterations {
        pool.stir(start.wrapping_add(i as u64));
    }
    pool.generation
}

/// Valida integridade da pool via checksum.
pub fn pool_checksum(pool: &HyperbolicEntropyPool) -> u32 {
    let mut c: u32 = 0;
    for &b in &pool.pool {
        c = c.wrapping_add(b as u32);
    }
    c
}
