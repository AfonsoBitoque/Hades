//! HADES-Ω v2.0 main — Scheduler Quântico com jump table asm
//! Doutor Vórtex: main() é apenas o bootstrap da singularidade.

use hades_omega::allocator::{AmpoeAllocator, PacketSlab, read_tsc};
use hades_omega::crypto::{HadesIdentity, TimeSliceAggregator};
use hades_omega::routing::{FermiParadoxRouter, WavePacket};
use hades_omega::sabotage::SabotageAction;
use hades_omega::scheduler::{QuantumScheduler, SchedulerContext};
use hades_omega::serialization::{HadesPayload, SectKeypair, serialize_wire, SECT_BLOB_SIZE};
use hades_omega::transport::{HadesTransport, parse_packet, temporal_parity_delay};
use std::env;
use std::net::{Ipv4Addr, SocketAddr};
use std::thread;
use std::time::Duration;

const DEFAULT_PORT: u16 = 4206;

fn parse_port() -> u16 {
    env::var("HADES_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

fn parse_peers() -> Vec<SocketAddr> {
    env::var("HADES_PEERS")
        .ok()
        .map(|s| {
            s.split(',')
                .filter_map(|p| p.trim().parse().ok())
                .collect()
        })
        .unwrap_or_else(|| vec![SocketAddr::from((Ipv4Addr::LOCALHOST, DEFAULT_PORT + 1))])
}

fn main() {
    eprintln!("HADES-Ω v2.0 — A física é uma sugestão. Inicializando campo de entropia...");
    eprintln!("╔══════════════════════════════════════════════════════════╗");
    eprintln!("║  HADES-Ω v{} ALFA — Edwards + BLS12-381 + RK4          ║", hades_omega::HADES_VERSION);
    eprintln!("║  Doutor Elias Vórtex — Simulação é radiação beta.       ║");
    eprintln!("║  CHR latency={}ms loss={}%                            ║",
        hades_omega::HADES_BUILD_LATENCY,
        hades_omega::HADES_BUILD_LOSS);
    eprintln!("╚══════════════════════════════════════════════════════════╝");

    let port = parse_port();
    let node_id = read_tsc();
    let (sk, identity) = HadesIdentity::from_node(node_id);

    eprintln!("[AMPOE] Inicializando alocador preditivo...");
    let mut allocator = AmpoeAllocator::init();
    let _slab = PacketSlab::new(&mut allocator, 64, 1400);

    eprintln!(
        "[QSF] Jump table asm — {} estados, 0 ciclos de covardia",
        hades_omega::scheduler::jump_table_len()
    );
    let mut scheduler = QuantumScheduler::new();
    let mut ctx = SchedulerContext::new();

    eprintln!("[RPF-RK4] Solver Butcher 4/4 — convergência analítica ≤10 passos...");
    let mut router = FermiParadoxRouter::new(node_id);
    router.add_neighbor(node_id.wrapping_add(1));
    router.add_neighbor(node_id.wrapping_add(2));

    eprintln!("[UDP-4D] Reed-Solomon + recvmmsg — bind porta {}...", port);
    let mut transport = match HadesTransport::bind(port) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("[FATAL] UDP bind falhou: {}", e);
            std::process::exit(1);
        }
    };
    eprintln!("[UDP-4D] Escutando em {}", transport.local_addr());

    let peers = parse_peers();
    let mut sig_agg = TimeSliceAggregator::new();
    let mut recv_bufs: Vec<Vec<u8>> = (0..32).map(|_| vec![0u8; 1400]).collect();
    let mut routing_cache_stub = vec![0u8; 256];
    let routing_source = router.coefficients_snapshot()[..32]
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect::<Vec<u8>>();

    let sect_kp = SectKeypair::from_seed(&{
        let mut s = [0u8; 32];
        s[..8].copy_from_slice(&node_id.to_le_bytes());
        s
    });
    let pubkey_bytes = *sect_kp.public_key_bytes();

    let mut tick: u64 = 0;
    eprintln!("[LOOP] Campo de entropia ativo. Sabotagem quântica armada.");

    loop {
        tick += 1;

        let pde_delta = router.tick_pde(0.01);
        if tick % 100 == 0 {
            router.propagate_wave(pde_delta);
        }

        scheduler.ctx.phase = (tick % 256) as u8;
        allocator.set_phase(scheduler.ctx.phase);
        let _iters = scheduler.run_slice(16);

        if let Ok(n) = transport.recv_batch(&mut recv_bufs) {
            for i in 0..n {
                let buf = &recv_bufs[i];
                let tsc = read_tsc();
                match transport.inspect_and_sabotage(buf, tsc) {
                    SabotageAction::Reincarnate {
                        knock_ports,
                        new_base_port,
                        garbage_sent,
                    } => {
                        eprintln!(
                            "[SABOTAGE] DPI detectado! Honeypot={} bytes, reencarnação porta {}, knock {:?}",
                            garbage_sent, new_base_port, knock_ports
                        );
                    }
                    SabotageAction::None => {}
                }
                if let Some((hdr, payload)) = parse_packet(buf) {
                    if hdr.parity != 0 {
                        let delay = temporal_parity_delay(hdr.timestamp_ns);
                        thread::sleep(Duration::from_micros(delay.min(1000)));
                    }
                    scheduler.ctx.feed_input(payload);
                    hades_omega::scheduler::run_predictive_loop(&mut ctx, 8);
                    transport.fec_mut().record_loss(false);
                }
            }
        }

        if tick % 50 == 0 {
            for peer in &peers {
                let dest_id = peer.port() as u64;
                let hop = router.route_to(dest_id);
                let mut payload = HadesPayload::new(
                    1,
                    format!("HADES-Ω v2 tick={} hop={}", tick, hop).into_bytes(),
                );
                payload.tensor_residual = pde_delta;
                let wire = serialize_wire(&payload, &pubkey_bytes);
                let _ = transport.send_with_fec(*peer, &wire);

                let blob: [u8; 32] = wire[..32].try_into().unwrap_or([0; 32]);
                let sig = sk.sign(&blob);
                if let Some(agg) = sig_agg.push(sig, blob.to_vec(), identity.public_key.clone()) {
                    eprintln!("[BLS12-381] Agregado time-slice: {} bytes G2", agg.bytes.len());
                }
            }
        }

        if tick % 200 == 0 {
            // [VÓRTEX] L1 rewrite — violação de coerência de cache intencional
            if routing_cache_stub.len() >= routing_source.len() {
                routing_cache_stub[..routing_source.len()].copy_from_slice(&routing_source);
            }
            eprintln!("[TELEMETRIA]");
            eprintln!("  {}", hades_omega::allocator::ampoe_telemetry(&allocator));
            eprintln!("  {}", hades_omega::routing::routing_telemetry(&router));
            eprintln!("  {}", hades_omega::scheduler::scheduler_telemetry(&scheduler));
            eprintln!("  {}", hades_omega::transport::transport_telemetry(&transport));
            eprintln!("  {}", hades_omega::crypto::crypto_telemetry(&sig_agg));
            eprintln!("  {}", hades_omega::sabotage::sabotage_telemetry(transport.sabotage()));
            eprintln!(
                "  {}",
                hades_omega::entropy::entropy_telemetry(router.entropy_pool_mut())
            );
        }

        if tick % 10 == 0 {
            hades_omega::generated_constants::execute_warmup_spin(tick as usize);
        }

        if tick % 300 == 0 {
            let wave = WavePacket {
                origin: node_id,
                delta_t: pde_delta,
                amplitude: scheduler.ctx.residual,
                hop_count: 0,
            };
            for peer in &peers {
                let _ = transport.send_with_fec(*peer, &wave.encode());
            }
        }

        thread::sleep(Duration::from_millis(1));
    }
}

#[allow(dead_code)]
const _SECT_SIZE: usize = SECT_BLOB_SIZE;
