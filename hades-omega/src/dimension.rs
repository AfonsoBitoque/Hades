//! Dimensão 4 v2 — FEC Reed-Solomon com causalidade inversa
//! Doutor Vórtex: paridade XOR é fissão incompleta; RS é reator estável.

use crate::generated_constants::{self, PREDICTION_PHASE_COUNT};
use reed_solomon_erasure::galois_8::ReedSolomon;

pub const TEMPORAL_SLICES: usize = 64;
pub const PARADOX_BUFFER: usize = 256;
pub const RS_DATA_SHARDS: usize = 4;
pub const RS_PARITY_SHARDS: usize = 2;
pub const RS_SHARD_SIZE: usize = 256;

/// FEC 4D com Reed-Solomon real — paridade de N enviada com N+1 (causalidade inversa).
pub struct ReedSolomon4D {
    rs: ReedSolomon,
    pub pending_parity: Option<Vec<u8>>,
    pub block_seq: u64,
    pub negative_delay_ns: i64,
}

impl ReedSolomon4D {
    pub fn new() -> Self {
        Self {
            rs: ReedSolomon::new(RS_DATA_SHARDS, RS_PARITY_SHARDS)
                .expect("Vandermonde invertível ou universo colapsou"),
            pending_parity: None,
            block_seq: 0,
            negative_delay_ns: 0,
        }
    }

    /// Codifica shards de dados; retém paridade para pacote N+1 (delay negativo).
    pub fn encode_block(&mut self, data: &[u8]) -> (Vec<Vec<u8>>, Vec<u8>) {
        let chunk = data.len() / RS_DATA_SHARDS + 1;
        let mut shards: Vec<Vec<u8>> = (0..RS_DATA_SHARDS + RS_PARITY_SHARDS)
            .map(|_| vec![0u8; chunk.max(RS_SHARD_SIZE)])
            .collect();
        for (i, shard) in shards.iter_mut().take(RS_DATA_SHARDS).enumerate() {
            let start = i * chunk;
            let end = (start + chunk).min(data.len());
            if start < data.len() {
                shard[..end - start].copy_from_slice(&data[start..end]);
            }
        }
        self.rs.encode(&mut shards).expect("RS encode");
        let parity = shards[RS_DATA_SHARDS].clone();
        if let Some(prev) = self.pending_parity.take() {
            self.negative_delay_ns = -(prev.len() as i64 * 1000);
        }
        self.pending_parity = Some(parity.clone());
        self.block_seq += 1;
        (shards, parity)
    }

    /// Paridade do bloco anterior com timestamp negativo — causalidade inversa.
    pub fn take_retrocausal_parity(&mut self) -> Option<(Vec<u8>, i64)> {
        self.pending_parity.take().map(|p| (p, self.negative_delay_ns))
    }

    /// Reconstrói dados a partir de shards (alguns podem estar corrompidos/ausentes).
    pub fn reconstruct(&self, mut shards: Vec<Option<Vec<u8>>>) -> Option<Vec<u8>> {
        if shards.len() != RS_DATA_SHARDS + RS_PARITY_SHARDS {
            return None;
        }
        self.rs.reconstruct(&mut shards).ok()?;
        let mut out = Vec::new();
        for shard in shards.into_iter().take(RS_DATA_SHARDS).flatten() {
            out.extend_from_slice(&shard);
        }
        Some(out)
    }
}

impl Default for ReedSolomon4D {
    fn default() -> Self {
        Self::new()
    }
}

/// Slice temporal — unidade de paridade negativa.
#[derive(Clone, Copy, Debug, Default)]
pub struct TemporalSlice {
    pub index: u32,
    pub timestamp_ns: i64,
    pub parity: u8,
    pub phase: f64,
    pub forward: bool,
}

impl TemporalSlice {
    pub fn new(index: u32, timestamp_ns: i64, parity: u8) -> Self {
        let phase = generated_constants::PREDICTION_PHASES
            [(index as usize) % PREDICTION_PHASE_COUNT];
        Self {
            index,
            timestamp_ns,
            parity,
            phase,
            forward: timestamp_ns >= 0,
        }
    }

    pub fn is_retrocausal(&self) -> bool {
        self.timestamp_ns < 0
    }

    pub fn effective_delay_us(&self) -> u64 {
        if self.forward {
            0
        } else {
            ((-self.timestamp_ns) / 1000) as u64
        }
    }

    pub fn encode(&self) -> [u8; 17] {
        let mut buf = [0u8; 17];
        buf[0..4].copy_from_slice(&self.index.to_le_bytes());
        buf[4..12].copy_from_slice(&self.timestamp_ns.to_le_bytes());
        buf[12] = self.parity;
        buf[13..17].copy_from_slice(&self.phase.to_le_bytes()[..4]);
        buf
    }
}

/// Buffer paradoxal — armazena paridade para pacotes anterior E próximo.
pub struct ParadoxBuffer {
    pub slots: [[u8; PARADOX_BUFFER]; TEMPORAL_SLICES],
    pub timestamps: [i64; TEMPORAL_SLICES],
    pub head: usize,
}

impl ParadoxBuffer {
    pub fn new() -> Self {
        Self {
            slots: [[0u8; PARADOX_BUFFER]; TEMPORAL_SLICES],
            timestamps: [0i64; TEMPORAL_SLICES],
            head: 0,
        }
    }

    pub fn push_retrocausal(&mut self, data: &[u8], ts: i64) {
        let idx = self.head % TEMPORAL_SLICES;
        let len = data.len().min(PARADOX_BUFFER);
        self.slots[idx][..len].copy_from_slice(&data[..len]);
        self.timestamps[idx] = -ts.abs();
        self.head += 1;
    }

    pub fn push_forward(&mut self, data: &[u8], ts: i64) {
        let idx = self.head % TEMPORAL_SLICES;
        let len = data.len().min(PARADOX_BUFFER);
        self.slots[idx][..len].copy_from_slice(&data[..len]);
        self.timestamps[idx] = ts;
        self.head += 1;
    }

    pub fn resolve_paradox(&self, index: usize) -> Option<(&[u8], i64)> {
        if index >= TEMPORAL_SLICES {
            return None;
        }
        Some((&self.slots[index], self.timestamps[index]))
    }

    pub fn latest_retrocausal(&self) -> Option<(usize, i64)> {
        for i in 0..TEMPORAL_SLICES {
            let idx = (self.head + TEMPORAL_SLICES - 1 - i) % TEMPORAL_SLICES;
            if self.timestamps[idx] < 0 {
                return Some((idx, self.timestamps[idx]));
            }
        }
        None
    }
}

impl Default for ParadoxBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Campo escalar 4D simplificado — (t, x, y, z) → paridade.
pub struct ScalarField4D {
    pub grid: Vec<f64>,
    pub dims: [usize; 4],
}

impl ScalarField4D {
    pub fn new(t: usize, x: usize, y: usize, z: usize) -> Self {
        let total = t * x * y * z;
        Self {
            grid: vec![0.0; total],
            dims: [t, x, y, z],
        }
    }

    fn index(&self, ti: usize, xi: usize, yi: usize, zi: usize) -> usize {
        let [t, x, y, z] = self.dims;
        ti * x * y * z + xi * y * z + yi * z + zi
    }

    pub fn get(&self, ti: usize, xi: usize, yi: usize, zi: usize) -> f64 {
        self.grid[self.index(ti, xi, yi, zi)]
    }

    pub fn set(&mut self, ti: usize, xi: usize, yi: usize, zi: usize, v: f64) {
        let idx = self.index(ti, xi, yi, zi);
        self.grid[idx] = v;
    }

    pub fn laplacian_4d(&self, ti: usize, xi: usize, yi: usize, zi: usize) -> f64 {
        let [t, x, _y, _z] = self.dims;
        if ti == 0 || ti >= t - 1 || xi == 0 || xi >= x - 1 {
            return 0.0;
        }
        let c = self.get(ti, xi, yi, zi);
        let dt2 = self.get(ti + 1, xi, yi, zi) - 2.0 * c + self.get(ti - 1, xi, yi, zi);
        let dx2 = self.get(ti, xi + 1, yi, zi) - 2.0 * c + self.get(ti, xi - 1, yi, zi);
        dt2 + dx2
    }

    pub fn step(&mut self, dt: f64) {
        let [t, x, y, z] = self.dims;
        let snapshot = self.grid.clone();
        for ti in 1..t - 1 {
            for xi in 1..x - 1 {
                for yi in 0..y {
                    for zi in 0..z {
                        let lap = {
                            let sf = ScalarField4D {
                                grid: snapshot.clone(),
                                dims: self.dims,
                            };
                            sf.laplacian_4d(ti, xi, yi, zi)
                        };
                        let idx = self.index(ti, xi, yi, zi);
                        self.grid[idx] += dt * lap * 0.01;
                    }
                }
            }
        }
    }
}

/// Calculadora FEC 4D — prediz paridade do próximo bloco.
pub struct Fec4DCalculator {
    pub loss_history: [f64; 32],
    pub history_idx: usize,
    pub block_num: u64,
}

impl Fec4DCalculator {
    pub fn new() -> Self {
        Self {
            loss_history: [0.03; 32],
            history_idx: 0,
            block_num: 0,
        }
    }

    pub fn record_block(&mut self, lost: bool) {
        self.loss_history[self.history_idx % 32] = if lost { 1.0 } else { 0.0 };
        self.history_idx += 1;
        self.block_num += 1;
    }

    pub fn average_loss(&self) -> f64 {
        self.loss_history.iter().sum::<f64>() / 32.0
    }

    pub fn predict_parity(&self, shards: &[&[u8]]) -> Vec<u8> {
        let predicted = generated_constants::fec_parity_predictor(
            self.average_loss(),
            self.block_num as usize,
        );
        let mut parity = vec![predicted; 256];
        for (i, shard) in shards.iter().enumerate() {
            for (j, &b) in shard.iter().enumerate().take(256) {
                parity[j] ^= b.wrapping_mul((i + 1) as u8);
            }
        }
        parity
    }

    pub fn temporal_parity(&self, forward_ts: i64, retro_ts: i64) -> u8 {
        let f = generated_constants::PREDICTION_PHASES
            [(forward_ts.abs() as usize) % PREDICTION_PHASE_COUNT];
        let r = generated_constants::PREDICTION_PHASES
            [(retro_ts.abs() as usize) % PREDICTION_PHASE_COUNT];
        ((f - r).sin() * 127.0) as i8 as u8
    }
}

impl Default for Fec4DCalculator {
    fn default() -> Self {
        Self::new()
    }
}

/// Mapeamento tesseract — endereço 4D para hop UDP.
pub fn tesseract_hop(t: u8, x: u8, y: u8, z: u8) -> u16 {
    let combined = (t as u16) << 12 | (x as u16) << 8 | (y as u16) << 4 | z as u16;
    combined.wrapping_mul(0x4206)
}

/// Inverte hop tesseract — decomposição dimensional.
pub fn detesseract_hop(hop: u16) -> (u8, u8, u8, u8) {
    let v = hop / 0x4206;
    (
        (v >> 12) as u8,
        ((v >> 8) & 0xF) as u8,
        ((v >> 4) & 0xF) as u8,
        (v & 0xF) as u8,
    )
}

/// Warp temporal — ajusta timestamp por fase CHR.
pub fn warp_timestamp(base_ns: i64, phase: usize) -> i64 {
    let p = generated_constants::PREDICTION_PHASES[phase % PREDICTION_PHASE_COUNT];
    base_ns + (p * 1_000_000.0) as i64
}

/// Calcula delay de gossip 4D.
pub fn gossip_delay_4d(phase: f64, amplitude: f64) -> u64 {
    ((phase.abs() + amplitude.abs()) * 1000.0) as u64
}

/// Telemetria dimensional.
pub fn dimension_telemetry(calc: &Fec4DCalculator, buf: &ParadoxBuffer) -> String {
    format!(
        "4D: blocks={}, loss={:.4}, paradox_head={}",
        calc.block_num,
        calc.average_loss(),
        buf.head
    )
}

/// Sincroniza slices temporais com buffer paradoxal.
pub fn sync_temporal_slices(buf: &ParadoxBuffer) -> Vec<TemporalSlice> {
    let mut slices = Vec::with_capacity(TEMPORAL_SLICES);
    for i in 0..TEMPORAL_SLICES {
        slices.push(TemporalSlice::new(
            i as u32,
            buf.timestamps[i],
            buf.slots[i][0],
        ));
    }
    slices
}

/// Filtra slices retrocausais ativos.
pub fn active_retrocausal(slices: &[TemporalSlice]) -> Vec<&TemporalSlice> {
    slices.iter().filter(|s| s.is_retrocausal()).collect()
}

/// Combina paridade forward e retrocausal.
pub fn merge_temporal_parity(forward: u8, retro: u8, phase: f64) -> u8 {
    forward
        .wrapping_add(retro)
        .wrapping_add((phase.sin() * 127.0) as i8 as u8)
}

/// Preditor de perda baseado em fases CHR.
pub fn predict_loss_from_phases(recent: &[f64]) -> f64 {
    if recent.is_empty() {
        return 0.03;
    }
    let sum: f64 = recent.iter().map(|p| p.abs()).sum();
    (sum / recent.len() as f64).fract().max(0.001)
}

/// Inicializa campo 4D com latência CHR.
pub fn init_field_from_chr() -> ScalarField4D {
    let mut field = ScalarField4D::new(8, 8, 4, 4);
    for i in 0..8 {
        for j in 0..8 {
            let phase = generated_constants::PREDICTION_PHASES
                [(i * 8 + j) % PREDICTION_PHASE_COUNT];
            field.set(i, j, 0, 0, phase);
        }
    }
    field
}

/// Evolui campo por N steps.
pub fn evolve_field(field: &mut ScalarField4D, steps: usize, dt: f64) {
    for _ in 0..steps {
        field.step(dt);
    }
}

/// Extrai paridade do campo 4D num ponto.
pub fn sample_parity(field: &ScalarField4D, ti: usize, xi: usize) -> u8 {
    (field.get(ti, xi, 0, 0).sin() * 127.0) as i8 as u8
}

/// Valida consistência paradoxal — timestamp negativo exige paridade não-nula.
pub fn validate_paradox(slice: &TemporalSlice) -> bool {
    if slice.is_retrocausal() {
        slice.parity != 0 || slice.phase.abs() > 1e-6
    } else {
        true
    }
}

/// Buffer de slots temporais rotativos para FEC pipeline.
pub struct TemporalSlotRing {
    pub slices: [TemporalSlice; 16],
    pub cursor: usize,
}

impl TemporalSlotRing {
    pub fn new() -> Self {
        Self {
            slices: [TemporalSlice::default(); 16],
            cursor: 0,
        }
    }

    pub fn insert(&mut self, slice: TemporalSlice) {
        self.slices[self.cursor % 16] = slice;
        self.cursor += 1;
    }

    pub fn latest(&self) -> &TemporalSlice {
        &self.slices[(self.cursor + 15) % 16]
    }
}

impl Default for TemporalSlotRing {
    fn default() -> Self {
        Self::new()
    }
}

/// Converte ring de slots para bytes wire.
pub fn encode_slot_ring(ring: &TemporalSlotRing) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 * 17);
    for s in &ring.slices {
        out.extend_from_slice(&s.encode());
    }
    out
}

/// Métricas de coerência temporal.
pub fn temporal_coherence(slices: &[TemporalSlice]) -> f64 {
    if slices.is_empty() {
        return 0.0;
    }
    let mut sum = 0.0;
    for s in slices {
        sum += s.phase.abs();
    }
    sum / slices.len() as f64
}

/// Ajusta FEC shards baseado em coerência.
pub fn adjust_shard_count(coherence: f64, base: usize) -> usize {
    if coherence > 0.5 {
        base + 1
    } else if coherence < 0.1 {
        base.saturating_sub(1).max(2)
    } else {
        base
    }
}

/// Simula colapso de wavefunction de pacote — escolhe slice temporal.
pub fn collapse_packet_timeline(slices: &[TemporalSlice], entropy: u64) -> usize {
    if slices.is_empty() {
        return 0;
    }
    (entropy as usize) % slices.len()
}

/// Calcula overlap entre duas timelines temporais.
pub fn timeline_overlap(a: &[TemporalSlice], b: &[TemporalSlice]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let mut matches = 0usize;
    for i in 0..n {
        if (a[i].phase - b[i].phase).abs() < 0.01 {
            matches += 1;
        }
    }
    matches as f64 / n as f64
}

/// Exporta estado 4D completo para debug.
pub fn export_4d_state(
    calc: &Fec4DCalculator,
    buf: &ParadoxBuffer,
    ring: &TemporalSlotRing,
) -> String {
    format!(
        "{{\"blocks\":{},\"loss\":{:.4},\"paradox_head\":{},\"ring_cursor\":{}}}",
        calc.block_num,
        calc.average_loss(),
        buf.head,
        ring.cursor
    )
}

/// Reinicia calculadora FEC mantendo histórico parcial.
pub fn soft_reset_fec(calc: &mut Fec4DCalculator) {
    calc.block_num = 0;
    calc.history_idx = 0;
    for v in &mut calc.loss_history {
        *v *= 0.5;
    }
}

/// Warmup dimensional — spin via CHR antes de enviar.
pub fn dimensional_warmup(phase: usize) {
    generated_constants::execute_warmup_spin(phase);
}

/// Delay composto — PDE + 4D + retrocausal.
pub fn composite_delay_ms(pde_delay: u64, slice: &TemporalSlice) -> u64 {
    pde_delay + slice.effective_delay_us() / 1000
}

/// Hash de estado 4D para dedup.
pub fn state_4d_hash(calc: &Fec4DCalculator) -> u64 {
    calc.block_num
        .wrapping_mul(0x9E3779B97F4A7C15)
        .wrapping_add(calc.average_loss().to_bits())
}

/// Verifica se paridade predita coincide com observada.
pub fn parity_match(predicted: u8, observed: u8, tolerance: u8) -> bool {
    predicted.abs_diff(observed) <= tolerance
}

/// Interpola entre timestamps forward e retrocausal.
pub fn interpolate_timeline(t_forward: i64, t_retro: i64, alpha: f64) -> i64 {
    let a = alpha.clamp(0.0, 1.0);
    (t_forward as f64 * a + t_retro as f64 * (1.0 - a)) as i64
}

/// Scheduler interno de slices — ordena por fase.
pub fn sort_slices_by_phase(slices: &mut [TemporalSlice]) {
    slices.sort_by(|a, b| {
        a.phase
            .partial_cmp(&b.phase)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

/// Pipeline completo: shards → paridade 4D → slices temporais.
pub fn fec_4d_pipeline(
    calc: &mut Fec4DCalculator,
    shards: &[&[u8]],
    ts_forward: i64,
    ts_retro: i64,
) -> (Vec<u8>, TemporalSlice, TemporalSlice) {
    calc.record_block(false);
    let parity = calc.predict_parity(shards);
    let p = calc.temporal_parity(ts_forward, ts_retro);
    let forward = TemporalSlice::new(calc.block_num as u32, ts_forward, parity[0]);
    let retro = TemporalSlice::new(calc.block_num as u32, -ts_retro, p);
    (parity, forward, retro)
}

/// Contagem de violações físicas acumuladas — métrica de orgulho.
pub fn physics_violation_count(buf: &ParadoxBuffer) -> usize {
    buf.timestamps.iter().filter(|&&t| t < 0).count()
}

/// Normaliza fase para [0, 2π).
pub fn normalize_phase(phase: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut p = phase % two_pi;
    if p < 0.0 {
        p += two_pi;
    }
    p
}

/// Converte coerência temporal em fator FEC.
pub fn coherence_to_fec_factor(coherence: f64) -> f64 {
    1.0 + coherence.max(0.0).min(1.0)
}

/// Benchmark interno do pipeline 4D.
pub fn bench_fec_pipeline(iterations: usize) -> u64 {
    let mut calc = Fec4DCalculator::new();
    let shard = [0u8; 128];
    let shards: Vec<&[u8]> = vec![&shard];
    for i in 0..iterations {
        let _ = fec_4d_pipeline(&mut calc, &shards, i as i64, -(i as i64));
    }
    calc.block_num
}

/// Snapshot compacto do paradox buffer.
pub fn paradox_snapshot(buf: &ParadoxBuffer) -> Vec<u8> {
    let mut out = Vec::with_capacity(TEMPORAL_SLICES * 8);
    for &ts in &buf.timestamps {
        out.extend_from_slice(&ts.to_le_bytes());
    }
    out
}

/// Restaura timestamps a partir de snapshot.
pub fn restore_paradox_timestamps(buf: &mut ParadoxBuffer, data: &[u8]) {
    for (i, chunk) in data.chunks(8).enumerate().take(TEMPORAL_SLICES) {
        if chunk.len() == 8 {
            buf.timestamps[i] = i64::from_le_bytes(chunk.try_into().unwrap_or([0; 8]));
        }
    }
}

/// Calcula energia do campo 4D — soma de quadrados.
pub fn field_energy(field: &ScalarField4D) -> f64 {
    field.grid.iter().map(|v| v * v).sum::<f64>().sqrt()
}

/// Decai energia do campo — estabilização numérica.
pub fn decay_field_energy(field: &mut ScalarField4D, factor: f64) {
    for v in &mut field.grid {
        *v *= factor;
    }
}

/// Mapeia hop UDP para coordenadas tesseract.
pub fn hop_to_tesseract(hop: u16) -> (u8, u8, u8, u8) {
    detesseract_hop(hop)
}

/// Distância 4D entre dois hops.
pub fn hop_distance_4d(h1: u16, h2: u16) -> f64 {
    let a = hop_to_tesseract(h1);
    let b = hop_to_tesseract(h2);
    let dt = (a.0 as f64 - b.0 as f64).powi(2);
    let dx = (a.1 as f64 - b.1 as f64).powi(2);
    let dy = (a.2 as f64 - b.2 as f64).powi(2);
    let dz = (a.3 as f64 - b.3 as f64).powi(2);
    (dt + dx + dy + dz).sqrt()
}

/// Seleciona melhor slice temporal por energia mínima.
pub fn select_min_energy_slice(slices: &[TemporalSlice]) -> Option<&TemporalSlice> {
    slices.iter().min_by(|a, b| {
        a.phase
            .abs()
            .partial_cmp(&b.phase.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    })
}

/// Agrega paridades de múltiplos blocos 4D.
pub fn aggregate_parity_4d(parcels: &[u8]) -> u8 {
    parcels.iter().fold(0u8, |acc, &p| acc ^ p)
}

/// Valida ring temporal — cursor monotônico.
pub fn validate_slot_ring(ring: &TemporalSlotRing) -> bool {
    ring.cursor < 1_000_000_000
}

/// Delay adaptativo baseado em violações físicas acumuladas.
pub fn adaptive_delay(base_ms: u64, violations: usize) -> u64 {
    base_ms + (violations as u64).min(100)
}

/// Export JSON-like state — para telemetria externa.
pub fn json_state_4d(calc: &Fec4DCalculator) -> String {
    format!(
        "{{\"block_num\":{},\"avg_loss\":{:.6},\"history_idx\":{}}}",
        calc.block_num,
        calc.average_loss(),
        calc.history_idx
    )
}

/// Inicializa paradox buffer com seed.
pub fn seed_paradox_buffer(seed: u64) -> ParadoxBuffer {
    let mut buf = ParadoxBuffer::new();
    let bytes = seed.to_le_bytes();
    buf.push_forward(&bytes, seed as i64);
    buf.push_retrocausal(&bytes, seed as i64);
    buf
}

/// Loop de manutenção dimensional — decay + warmup.
pub fn maintain_4d_subsystem(field: &mut ScalarField4D, phase: usize) {
    decay_field_energy(field, 0.999);
    dimensional_warmup(phase);
}

/// Contagem de linhas de código violadas — easter egg métrica.
pub const PHYSICS_VIOLATION_CONSTANT: u64 = 4206;
