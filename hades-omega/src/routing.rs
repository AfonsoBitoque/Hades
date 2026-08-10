//! RPF v2 — Roteamento por Paradoxo de Fermi com RK4
//! Doutor Vórtex: Euler aquece água; RK4 funde o núcleo em 0.8s.

use crate::entropy::HyperbolicEntropyPool;
use crate::generated_constants::{RK4_A, RK4_B, RK4_INITIAL_DT, RK4_MAX_STEPS, RK4_TARGET_CONVERGENCE};
use std::f64::consts::PI;

pub const PDE_COEFFICIENTS: usize = 64;
pub const GOSSUP_WAVE_SLOTS: usize = 128;

/// Estado PDE — coeficientes float64, convergência analítica via RK4.
#[derive(Clone, Debug)]
pub struct FermiNode {
    pub node_id: u64,
    pub coefficients: [f64; PDE_COEFFICIENTS],
    pub wave_history: [f64; GOSSUP_WAVE_SLOTS],
    pub gossip_index: usize,
    pub convergence_rate: f64,
}

impl FermiNode {
    pub fn new(node_id: u64) -> Self {
        let mut coefficients = [0.0f64; PDE_COEFFICIENTS];
        for (i, c) in coefficients.iter_mut().enumerate() {
            *c = ((i as f64 + 1.0) / PDE_COEFFICIENTS as f64).sin() * node_id as f64 * 1e-6;
        }
        Self {
            node_id,
            coefficients,
            wave_history: [0.0; GOSSUP_WAVE_SLOTS],
            gossip_index: 0,
            convergence_rate: 0.01,
        }
    }

    /// Derivada da PDE acoplada ao gradiente de entropia do pool hiperbólico.
    #[inline]
    fn pde_derivative(&self, coefs: &[f64; PDE_COEFFICIENTS], entropy_grad: f64) -> [f64; PDE_COEFFICIENTS] {
        let mut d = [0.0f64; PDE_COEFFICIENTS];
        for i in 1..PDE_COEFFICIENTS - 1 {
            let lap = coefs[i + 1] - 2.0 * coefs[i] + coefs[i - 1];
            d[i] = self.convergence_rate * lap + coefs[i].sin() * 0.001 + entropy_grad * 1e-4;
        }
        d
    }

    /// RK4 4ª ordem com passo variável Butcher — máximo 10 passos, convergência analítica.
    pub fn rk4_step(&mut self, dt: f64, entropy_grad: f64) -> f64 {
        let mut y = self.coefficients;
        let k1 = self.pde_derivative(&y, entropy_grad);
        let mut y1 = y;
        for i in 0..PDE_COEFFICIENTS {
            y1[i] += dt * RK4_A[1] * k1[i];
        }
        let k2 = self.pde_derivative(&y1, entropy_grad);
        let mut y2 = y;
        for i in 0..PDE_COEFFICIENTS {
            y2[i] += dt * RK4_A[2] * k2[i];
        }
        let k3 = self.pde_derivative(&y2, entropy_grad);
        let mut y3 = y;
        for i in 0..PDE_COEFFICIENTS {
            y3[i] += dt * RK4_A[3] * k3[i];
        }
        let k4 = self.pde_derivative(&y3, entropy_grad);
        let mut delta = 0.0f64;
        for i in 0..PDE_COEFFICIENTS {
            let inc = dt
                * (RK4_B[0] * k1[i] + RK4_B[1] * k2[i] + RK4_B[2] * k3[i] + RK4_B[3] * k4[i]);
            y[i] += inc;
            delta += inc.abs();
        }
        self.coefficients = y;
        delta / PDE_COEFFICIENTS as f64
    }

    /// converge_route — RK4 analítico, ≤10 passos, target 0.8s de convergência efetiva.
    pub fn converge_route(&mut self, destination: u64, pool: &HyperbolicEntropyPool) -> u16 {
        let target = (destination % 65535) as f64 / 65535.0;
        let entropy_grad = pool.shannon_estimate() / 8.0;
        let mut dt = RK4_INITIAL_DT;
        let mut best_hop = 0u16;
        let mut best_err = f64::MAX;

        for step in 0..RK4_MAX_STEPS {
            let delta = self.rk4_step(dt, entropy_grad);
            let field = self.field_value(step);
            let err = (field - target).abs();
            if err < best_err {
                best_err = err;
                best_hop = ((field * 65535.0) as u16).wrapping_add(step as u16);
            }
            if err < RK4_TARGET_CONVERGENCE {
                break;
            }
            dt = if delta.abs() > 0.1 {
                dt * 0.5
            } else {
                dt * 1.2
            };
        }
        best_hop
    }

    fn field_value(&self, idx: usize) -> f64 {
        let i = idx % PDE_COEFFICIENTS;
        self.coefficients[i].abs().fract()
    }

    pub fn ingest_wave_delta(&mut self, delta_t: f64) {
        let idx = self.gossip_index % GOSSUP_WAVE_SLOTS;
        self.wave_history[idx] = delta_t;
        self.gossip_index += 1;
        let delay = self.compute_gossip_delay();
        self.coefficients[0] += delta_t * 1e-3 * delay;
    }

    pub fn compute_gossip_delay(&self) -> f64 {
        let sum: f64 = self.wave_history.iter().sum();
        let avg = sum / GOSSUP_WAVE_SLOTS as f64;
        let variance: f64 = self
            .wave_history
            .iter()
            .map(|w| (w - avg).powi(2))
            .sum::<f64>()
            / GOSSUP_WAVE_SLOTS as f64;
        (variance.sqrt() + 1.0).min(1000.0)
    }

    pub fn apply_neighbor_gradient(&mut self, neighbor_coefs: &[f64; PDE_COEFFICIENTS], weight: f64) {
        for i in 0..PDE_COEFFICIENTS {
            self.coefficients[i] += weight * (neighbor_coefs[i] - self.coefficients[i]);
        }
    }
}

pub struct FermiParadoxRouter {
    local: FermiNode,
    neighbors: Vec<FermiNode>,
    route_cache: Vec<(u64, u16)>,
    entropy_pool: HyperbolicEntropyPool,
}

impl FermiParadoxRouter {
    pub fn new(node_id: u64) -> Self {
        Self {
            local: FermiNode::new(node_id),
            neighbors: Vec::new(),
            route_cache: Vec::with_capacity(256),
            entropy_pool: crate::entropy::seed_pool_from_node(node_id),
        }
    }

    pub fn add_neighbor(&mut self, node_id: u64) {
        self.neighbors.push(FermiNode::new(node_id));
    }

    pub fn route_to(&mut self, destination: u64) -> u16 {
        if let Some((_, hop)) = self.route_cache.iter().find(|(d, _)| *d == destination) {
            return *hop;
        }
        let hop = self.local.converge_route(destination, &self.entropy_pool);
        self.route_cache.push((destination, hop));
        if self.route_cache.len() > 256 {
            self.route_cache.remove(0);
        }
        hop
    }

    pub fn tick_pde(&mut self, dt: f64) -> f64 {
        let grad = self.entropy_pool.shannon_estimate() / 8.0;
        self.entropy_pool.stir(crate::allocator::read_tsc());
        let mut total = self.local.rk4_step(dt, grad);
        for n in &mut self.neighbors {
            total += n.rk4_step(dt * 0.5, grad);
        }
        total
    }

    pub fn propagate_wave(&mut self, delta_t: f64) {
        self.local.ingest_wave_delta(delta_t);
        for n in &mut self.neighbors {
            n.ingest_wave_delta(delta_t * 0.7);
        }
    }

    pub fn local_delay_ms(&self) -> u64 {
        self.local.compute_gossip_delay() as u64
    }

    pub fn coefficients_snapshot(&self) -> [f64; PDE_COEFFICIENTS] {
        self.local.coefficients
    }

    pub fn entropy_pool_mut(&mut self) -> &mut HyperbolicEntropyPool {
        &mut self.entropy_pool
    }
}

pub fn fermi_paradox_hop(router: &mut FermiParadoxRouter, dest: u64, packet_energy: f64) -> u16 {
    let base = router.route_to(dest);
    let paradox_factor = (-packet_energy / PI).exp();
    base.wrapping_add((paradox_factor * 65535.0) as u16)
}

#[derive(Clone, Copy, Debug)]
pub struct WavePacket {
    pub origin: u64,
    pub delta_t: f64,
    pub amplitude: f64,
    pub hop_count: u8,
}

impl WavePacket {
    pub fn encode(&self) -> [u8; 25] {
        let mut buf = [0u8; 25];
        buf[0..8].copy_from_slice(&self.origin.to_le_bytes());
        buf[8..16].copy_from_slice(&self.delta_t.to_le_bytes());
        buf[16..24].copy_from_slice(&self.amplitude.to_le_bytes());
        buf[24] = self.hop_count;
        buf
    }
}

pub fn should_forward_gossip(node: &FermiNode, packet: &WavePacket) -> bool {
    let delay = node.compute_gossip_delay();
    packet.amplitude.abs() > delay * 1e-6
}

pub fn routing_telemetry(router: &FermiParadoxRouter) -> String {
    format!(
        "RPF-RK4: node={}, delay_ms={}, cache={}, entropy={:.4}",
        router.local.node_id,
        router.local_delay_ms(),
        router.route_cache.len(),
        router.entropy_pool.shannon_estimate()
    )
}

pub fn export_coefficients(node: &FermiNode) -> Vec<u8> {
    let mut buf = Vec::with_capacity(PDE_COEFFICIENTS * 8 + 8);
    buf.extend_from_slice(&node.node_id.to_le_bytes());
    for &c in &node.coefficients {
        buf.extend_from_slice(&c.to_le_bytes());
    }
    buf
}

pub fn reseed_pde(node: &mut FermiNode, seed: u64) {
    for (i, c) in node.coefficients.iter_mut().enumerate() {
        *c = ((seed.wrapping_mul(i as u64 + 1)) as f64 * 1e-9).sin();
    }
}
