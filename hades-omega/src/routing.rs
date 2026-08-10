//! RPF — Roteamento por Paradoxo de Fermi
//! Doutor Vórtex: BGP é uma planilha; eu resolvo PDEs enquanto pacotes ainda existem em superposição.

use std::f64::consts::PI;

pub const PDE_COEFFICIENTS: usize = 64;
pub const EULER_MAX_STEPS: usize = 256;
pub const GOSSUP_WAVE_SLOTS: usize = 128;

/// Estado PDE de um nó — coeficientes float64 substituem tabelas de roteamento.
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

    /// Resolve equação numericamente — método de Euler adaptativo.
    pub fn euler_adaptive_step(&mut self, dt: f64) -> f64 {
        let n = PDE_COEFFICIENTS;
        let mut laplacian = 0.0f64;
        for i in 1..n - 1 {
            laplacian += self.coefficients[i + 1] - 2.0 * self.coefficients[i] + self.coefficients[i - 1];
        }
        let diffusion = laplacian * self.convergence_rate;
        let reaction = self.coefficients[1].sin() * 0.001;
        let delta = dt * (diffusion + reaction);
        self.coefficients[1] += delta;
        self.coefficients[n / 2] -= delta * 0.5;
        delta
    }

    /// converge_route(destination) — prevê próximo hop via resolução PDE.
    pub fn converge_route(&mut self, destination: u64) -> u16 {
        let target = (destination % 65535) as f64 / 65535.0;
        let mut dt = 0.01f64;
        let mut best_hop = 0u16;
        let mut best_err = f64::MAX;
        for step in 0..EULER_MAX_STEPS {
            let delta = self.euler_adaptive_step(dt);
            let field = self.field_value(step);
            let err = (field - target).abs();
            if err < best_err {
                best_err = err;
                best_hop = ((field * 65535.0) as u16).wrapping_add(step as u16);
            }
            if err < 1e-6 {
                break;
            }
            dt = if delta.abs() > 0.1 { dt * 0.5 } else { dt * 1.05 };
        }
        best_hop
    }

    fn field_value(&self, idx: usize) -> f64 {
        let i = idx % PDE_COEFFICIENTS;
        self.coefficients[i].abs().fract()
    }

    /// Gossip de ondas — pacote carrega delta de tempo.
    pub fn ingest_wave_delta(&mut self, delta_t: f64) {
        let idx = self.gossip_index % GOSSUP_WAVE_SLOTS;
        self.wave_history[idx] = delta_t;
        self.gossip_index += 1;
        let delay = self.compute_gossip_delay();
        self.coefficients[0] += delta_t * 1e-3 * delay;
    }

    /// Atraso de repasse baseado na resolução PDE — evita colisões.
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

    /// Atualiza coeficientes com gradiente de vizinhança simulada.
    pub fn apply_neighbor_gradient(&mut self, neighbor_coefs: &[f64; PDE_COEFFICIENTS], weight: f64) {
        for i in 0..PDE_COEFFICIENTS {
            self.coefficients[i] += weight * (neighbor_coefs[i] - self.coefficients[i]);
        }
    }
}

/// Paradoxo de Fermi aplicado — "onde estão todos os pacotes?" → roteamento probabilístico.
pub struct FermiParadoxRouter {
    local: FermiNode,
    neighbors: Vec<FermiNode>,
    route_cache: Vec<(u64, u16)>,
}

impl FermiParadoxRouter {
    pub fn new(node_id: u64) -> Self {
        Self {
            local: FermiNode::new(node_id),
            neighbors: Vec::new(),
            route_cache: Vec::with_capacity(256),
        }
    }

    pub fn add_neighbor(&mut self, node_id: u64) {
        self.neighbors.push(FermiNode::new(node_id));
    }

    pub fn route_to(&mut self, destination: u64) -> u16 {
        if let Some((_, hop)) = self.route_cache.iter().find(|(d, _)| *d == destination) {
            return *hop;
        }
        let hop = self.local.converge_route(destination);
        self.route_cache.push((destination, hop));
        if self.route_cache.len() > 256 {
            self.route_cache.remove(0);
        }
        hop
    }

    /// Resolve PDE em loop — chamado pelo scheduler quântico.
    pub fn tick_pde(&mut self, dt: f64) -> f64 {
        let mut total = 0.0;
        total += self.local.euler_adaptive_step(dt);
        for n in &mut self.neighbors {
            total += n.euler_adaptive_step(dt * 0.5);
        }
        total
    }

    /// Propaga delta de onda para gossip.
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
}

/// Equação de campo hiperbólico simplificada — ∂²u/∂t² = c²∇²u
pub fn hyperbolic_field_step(field: &mut [f64], c: f64, dt: f64, dx: f64) {
    let n = field.len();
    if n < 3 {
        return;
    }
    let mut next = field.to_vec();
    let r = (c * dt / dx).powi(2);
    for i in 1..n - 1 {
        next[i] = 2.0 * field[i] - field[i]
            + r * (field[i + 1] - 2.0 * field[i] + field[i - 1]);
    }
    field.copy_from_slice(&next);
}

/// Calcula próximo hop via paradoxo — nenhum vizinho? então o destino não existe ainda.
pub fn fermi_paradox_hop(router: &mut FermiParadoxRouter, dest: u64, packet_energy: f64) -> u16 {
    let base = router.route_to(dest);
    let paradox_factor = (-packet_energy / PI).exp();
    base.wrapping_add((paradox_factor * 65535.0) as u16)
}

/// Mesh de coeficientes compartilhados entre nós.
pub struct CoefficientMesh {
    pub nodes: Vec<[f64; PDE_COEFFICIENTS]>,
}

impl CoefficientMesh {
    pub fn new(count: usize) -> Self {
        let mut nodes = Vec::with_capacity(count);
        for i in 0..count {
            nodes.push(FermiNode::new(i as u64).coefficients);
        }
        Self { nodes }
    }

    pub fn diffuse(&mut self, iterations: usize) {
        for _ in 0..iterations {
            let snapshot = self.nodes.clone();
            for (i, node) in self.nodes.iter_mut().enumerate() {
                let left = snapshot[(i + snapshot.len() - 1) % snapshot.len()];
                let right = snapshot[(i + 1) % snapshot.len()];
                for j in 0..PDE_COEFFICIENTS {
                    node[j] += 0.01 * (left[j] + right[j] - 2.0 * node[j]);
                }
            }
        }
    }
}

/// Tabela de atrasos por resolução PDE — substitui TTL.
pub fn pde_delay_table(node: &FermiNode) -> [u64; 16] {
    let mut table = [0u64; 16];
    for i in 0..16 {
        let coef = node.coefficients[i * 4 % PDE_COEFFICIENTS];
        table[i] = (coef.abs() * 1000.0) as u64;
    }
    table
}

/// Convergência global — mede quão "Fermi-resolvido" está a rede.
pub fn global_convergence(mesh: &CoefficientMesh) -> f64 {
    if mesh.nodes.is_empty() {
        return 0.0;
    }
    let mut sum = 0.0;
    for node in &mesh.nodes {
        sum += node.iter().map(|c| c.abs()).sum::<f64>();
    }
    sum / (mesh.nodes.len() * PDE_COEFFICIENTS) as f64
}

/// Roteamento multi-path — superposição de hops.
pub fn superposed_hops(router: &mut FermiParadoxRouter, dest: u64, paths: usize) -> Vec<u16> {
    let mut hops = Vec::with_capacity(paths);
    for i in 0..paths {
        router.local.convergence_rate = 0.01 * (i as f64 + 1.0);
        hops.push(router.route_to(dest.wrapping_add(i as u64)));
    }
    hops
}

/// Reinicia coeficientes com semente determinística.
pub fn reseed_pde(node: &mut FermiNode, seed: u64) {
    for (i, c) in node.coefficients.iter_mut().enumerate() {
        *c = ((seed.wrapping_mul(i as u64 + 1)) as f64 * 1e-9).sin();
    }
}

/// Exporta coeficientes para wire format.
pub fn export_coefficients(node: &FermiNode) -> Vec<u8> {
    let mut buf = Vec::with_capacity(PDE_COEFFICIENTS * 8 + 8);
    buf.extend_from_slice(&node.node_id.to_le_bytes());
    for &c in &node.coefficients {
        buf.extend_from_slice(&c.to_le_bytes());
    }
    buf
}

/// Importa coeficientes de vizinho via gossip.
pub fn import_coefficients(node: &mut FermiNode, data: &[u8]) {
    if data.len() < 8 + PDE_COEFFICIENTS * 8 {
        return;
    }
    for (i, chunk) in data[8..].chunks(8).enumerate().take(PDE_COEFFICIENTS) {
        if chunk.len() == 8 {
            node.coefficients[i] = f64::from_le_bytes(chunk.try_into().unwrap_or([0; 8]));
        }
    }
}

/// Wave packet para gossip — carrega delta temporal.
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

    pub fn decode(buf: &[u8; 25]) -> Self {
        Self {
            origin: u64::from_le_bytes(buf[0..8].try_into().unwrap_or([0; 8])),
            delta_t: f64::from_le_bytes(buf[8..16].try_into().unwrap_or([0; 8])),
            amplitude: f64::from_le_bytes(buf[16..24].try_into().unwrap_or([0; 8])),
            hop_count: buf[24],
        }
    }
}

/// Scheduler interno de gossip — decide quando repassar.
pub fn should_forward_gossip(node: &FermiNode, packet: &WavePacket) -> bool {
    let delay = node.compute_gossip_delay();
    packet.amplitude.abs() > delay * 1e-6
}

/// Métricas arrogantes de roteamento.
pub fn routing_telemetry(router: &FermiParadoxRouter) -> String {
    format!(
        "RPF: node={}, delay_ms={}, cache={}",
        router.local.node_id,
        router.local_delay_ms(),
        router.route_cache.len()
    )
}
