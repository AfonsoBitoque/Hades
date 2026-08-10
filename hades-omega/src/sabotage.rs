//! Sabotagem Quântica — Doutor Vórtex
//! DPI detecta pacotes; nós detectamos DPI e detonamos honeypots nucleares.

use blake2::{Blake2s256, Digest};
use sha2::{Sha256, Digest as ShaDigest};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{SystemTime, UNIX_EPOCH};

pub const HONEYPOT_PAYLOAD_SIZE: usize = 512;
pub const PORT_KNOCK_COUNT: usize = 3;

/// Sinais de inspeção DPI — TTL anómalo, atraso constante, padrões estáticos.
#[derive(Clone, Debug, Default)]
pub struct DpiProbeSignals {
    pub ttl: u8,
    pub inter_arrival_ms: u64,
    pub constant_delay_detected: bool,
    pub inspection_score: f64,
}

impl DpiProbeSignals {
    pub fn from_packet(ttl: u8, arrival_delta_ms: u64, prev_delta_ms: u64) -> Self {
        let constant_delay = arrival_delta_ms > 0
            && prev_delta_ms > 0
            && (arrival_delta_ms as i64 - prev_delta_ms as i64).unsigned_abs() < 2;
        let mut score: f64 = 0.0;
        if ttl < 32 || ttl > 128 {
            score += 0.4;
        }
        if constant_delay {
            score += 0.5;
        }
        if arrival_delta_ms == 0 {
            score += 0.1;
        }
        Self {
            ttl,
            inter_arrival_ms: arrival_delta_ms,
            constant_delay_detected: constant_delay,
            inspection_score: score.min(1.0),
        }
    }

    pub fn is_inspection(&self) -> bool {
        self.inspection_score >= 0.5
    }
}

/// Portas de port knocking reverso — derivadas do hash temporal.
pub fn reverse_port_knock_sequence(moment_hash: u64) -> [u16; PORT_KNOCK_COUNT] {
    let mut ports = [0u16; PORT_KNOCK_COUNT];
    for i in 0..PORT_KNOCK_COUNT {
        let h = moment_hash.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(i as u64);
        ports[i] = 1024 + ((h >> 16) as u16 % 60000);
    }
    ports
}

/// Hash do momento — sincronizado entre nós via TSC + tempo Unix.
pub fn moment_hash(tsc: u64) -> u64 {
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut hasher = Blake2s256::new();
    hasher.update(b"HADES-MOMENT");
    hasher.update(tsc.to_le_bytes());
    hasher.update(unix.to_le_bytes());
    let d = hasher.finalize();
    u64::from_le_bytes(d[..8].try_into().unwrap_or([0; 8]))
}

/// Gera lixo criptográfico para honeypot — confunde DPI como radiação de Cherenkov.
pub fn generate_honeypot_garbage(seed: u64, size: usize) -> Vec<u8> {
    let mut out = vec![0u8; size.min(HONEYPOT_PAYLOAD_SIZE)];
    let mut hasher = Sha256::new();
    hasher.update(b"HONEYPOT-GARBAGE");
    hasher.update(seed.to_le_bytes());
    let mut counter = 0u64;
    let mut offset = 0;
    while offset < out.len() {
        hasher.update(counter.to_le_bytes());
        let block = hasher.finalize_reset();
        for b in block {
            if offset >= out.len() {
                break;
            }
            out[offset] = b;
            offset += 1;
        }
        counter += 1;
    }
    out
}

/// Autodestruição lógica — envia garbage ao honeypot e prepara reencarnação.
pub struct QuantumSabotage {
    pub triggered: u64,
    pub honeypot: SocketAddr,
    pub last_arrival_ms: u64,
}

impl QuantumSabotage {
    pub fn new(honeypot_port: u16) -> Self {
        Self {
            triggered: 0,
            honeypot: SocketAddr::from((Ipv4Addr::LOCALHOST, honeypot_port)),
            last_arrival_ms: 0,
        }
    }

    /// Avalia sinais DPI e dispara sabotagem se necessário.
    pub fn evaluate_and_sabotage(
        &mut self,
        signals: &DpiProbeSignals,
        tsc: u64,
        reincarnate_port: u16,
    ) -> SabotageAction {
        if !signals.is_inspection() {
            self.last_arrival_ms = signals.inter_arrival_ms;
            return SabotageAction::None;
        }
        self.triggered += 1;
        let mh = moment_hash(tsc);
        let knock_ports = reverse_port_knock_sequence(mh);
        let garbage = generate_honeypot_garbage(mh, HONEYPOT_PAYLOAD_SIZE);
        let _ = self.send_honeypot(&garbage);
        SabotageAction::Reincarnate {
            knock_ports,
            new_base_port: reincarnate_port.wrapping_add((mh & 0xFF) as u16),
            garbage_sent: garbage.len(),
        }
    }

    fn send_honeypot(&self, garbage: &[u8]) -> std::io::Result<usize> {
        let sock = UdpSocket::bind("0.0.0.0:0")?;
        sock.send_to(garbage, self.honeypot)
    }

    /// Executa port knocking reverso nas 3 portas previstas.
    pub fn execute_reverse_knock(ports: &[u16; PORT_KNOCK_COUNT], peer: Ipv4Addr) -> std::io::Result<()> {
        let sock = UdpSocket::bind("0.0.0.0:0")?;
        for &port in ports {
            let addr = SocketAddr::from((peer, port));
            let knock = [0x4B, 0x0C, 0xC0]; // SYN knock pattern (K-0C-K)
            let _ = sock.send_to(&knock, addr);
        }
        Ok(())
    }

    /// Nó remoto prevê portas a partir do mesmo moment_hash.
    pub fn predict_knock_ports(tsc: u64) -> [u16; PORT_KNOCK_COUNT] {
        reverse_port_knock_sequence(moment_hash(tsc))
    }
}

#[derive(Clone, Debug)]
pub enum SabotageAction {
    None,
    Reincarnate {
        knock_ports: [u16; PORT_KNOCK_COUNT],
        new_base_port: u16,
        garbage_sent: usize,
    },
}

pub fn sabotage_telemetry(s: &QuantumSabotage) -> String {
    format!(
        "SABOTAGE: triggered={}, honeypot={}",
        s.triggered, s.honeypot
    )
}

/// TTL extractor de pacote IP bruto (offset 8 em IPv4).
pub fn extract_ipv4_ttl(raw: &[u8]) -> Option<u8> {
    if raw.len() < 20 {
        return None;
    }
    if raw[0] >> 4 != 4 {
        return None;
    }
    Some(raw[8])
}

/// Score combinado de ameaça DPI.
pub fn combined_threat_score(signals: &[DpiProbeSignals]) -> f64 {
    if signals.is_empty() {
        return 0.0;
    }
    signals.iter().map(|s| s.inspection_score).sum::<f64>() / signals.len() as f64
}
