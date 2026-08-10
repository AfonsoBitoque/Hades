//! HADES-Ω main — Scheduler Quântico de Estado Finito em loop infinito
//! Doutor Vórtex: main() é apenas o bootstrap da singularidade.

use hades_omega::allocator::{AmpoeAllocator, PacketSlab, read_tsc};
use hades_omega::crypto::{HadesIdentity, TimeSliceAggregator};
use hades_omega::routing::{FermiParadoxRouter, WavePacket};
use hades_omega::scheduler::{QuantumScheduler, SchedulerContext};
use hades_omega::serialization::{HadesPayload, serialize, SECT_BLOB_SIZE};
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
        .unwrap_or_else(|| {
            vec![SocketAddr::from((Ipv4Addr::LOCALHOST, DEFAULT_PORT + 1))]
        })
}

/// Reescreve cache L1 com copy_nonoverlapping — routing logic self-modifying.
unsafe fn l1_routing_rewrite(routing_stub: &mut [u8], source: &[u8]) {
    hades_omega::l1_rewrite!(source, routing_stub, routing_stub.len().min(source.len()));
}

fn main() {
    eprintln!("╔══════════════════════════════════════════════════════════╗");
    eprintln!("║  HADES-Ω v{} — Hyperbolic Async Data Entropy System   ║", hades_omega::HADES_VERSION);
    eprintln!("║  Doutor Elias Vórtex — Física é opcional.               ║");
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

    eprintln!("[QSF] Bootstrapping scheduler quântico ({} estados)...",
        hades_omega::scheduler::GOTO_LABEL_COUNT);
    let mut scheduler = QuantumScheduler::new();
    let mut ctx = SchedulerContext::new();

    eprintln!("[RPF] Resolvendo PDEs iniciais...");
    let mut router = FermiParadoxRouter::new(node_id);
    router.add_neighbor(node_id.wrapping_add(1));
    router.add_neighbor(node_id.wrapping_add(2));

    eprintln!("[UDP-4D] Binding porta {}...", port);
    let mut transport = match HadesTransport::bind(port) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("[FATAL] UDP bind falhou (mortais demais?): {}", e);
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

    let pubkey_bytes = {
        let mut pk = [0u8; 32];
        pk.copy_from_slice(&identity.public_key.key[..32]);
        pk
    };

    let mut tick: u64 = 0;
    eprintln!("[LOOP] Entrando no loop infinito quântico. Ctrl+C para colapsar.");

    loop {
        tick += 1;

        // 1. Resolver PDEs
        let pde_delta = router.tick_pde(0.01);
        if tick % 100 == 0 {
            router.propagate_wave(pde_delta);
        }

        // 2. Scheduler goto machine
        scheduler.ctx.phase = (tick % 256) as u8;
        allocator.set_phase(scheduler.ctx.phase);
        let _iters = scheduler.run_slice(16);

        // 3. Receber pacotes (recvmmsg batch)
        if let Ok(n) = transport.recv_batch(&mut recv_bufs) {
            for i in 0..n {
                let buf = &recv_bufs[i];
                if let Some((hdr, payload)) = parse_packet(buf) {
                    if hdr.parity != 0 {
                        let delay = temporal_parity_delay(hdr.timestamp_ns);
                        thread::sleep(Duration::from_micros(delay.min(1000)));
                    }
                    scheduler.ctx.feed_input(payload);
                    run_predictive_loop_inner(&mut ctx, 8);
                    transport.fec_mut().record_loss(false);
                    let _ = payload;
                }
            }
        }

        // 4. Enviar pacotes periódicos para peers
        if tick % 50 == 0 {
            for peer in &peers {
                let dest_id = peer.port() as u64;
                let hop = router.route_to(dest_id);
                let mut payload = HadesPayload::new(1, format!("HADES-Ω tick={} hop={}", tick, hop).into_bytes());
                payload.tensor_residual = pde_delta;
                let blob = serialize(&payload, &pubkey_bytes);
                let mut wire = blob.to_vec();
                wire.extend_from_slice(&hop.to_le_bytes());
                let _ = transport.send_with_fec(*peer, &wire);

                let sig = sk.sign(&blob);
                if let Some(agg) = sig_agg.push(sig, blob.to_vec()) {
                    eprintln!("[BLS] Agregado time-slice: {:02x?}...", &agg.bytes[..8]);
                }
            }
        }

        // 5. L1 routing rewrite via copy_nonoverlapping
        if tick % 200 == 0 {
            unsafe {
                l1_routing_rewrite(&mut routing_cache_stub, &routing_source);
            }
            eprintln!("[L1] Cache reescrito. telemetria:");
            eprintln!("  {}", hades_omega::allocator::ampoe_telemetry(&allocator));
            eprintln!("  {}", hades_omega::routing::routing_telemetry(&router));
            eprintln!("  {}", hades_omega::scheduler::scheduler_telemetry(&scheduler));
            eprintln!("  {}", hades_omega::transport::transport_telemetry(&transport));
            eprintln!("  {}", hades_omega::crypto::crypto_telemetry(&sig_agg));
        }

        // 6. Warmup spin CHR
        if tick % 10 == 0 {
            hades_omega::generated_constants::execute_warmup_spin(tick as usize);
        }

        // 7. Gossip wave broadcast
        if tick % 300 == 0 {
            let wave = WavePacket {
                origin: node_id,
                delta_t: pde_delta,
                amplitude: scheduler.ctx.residual,
                hop_count: 0,
            };
            let wave_bytes = wave.encode();
            for peer in &peers {
                let _ = transport.send_with_fec(*peer, &wave_bytes);
            }
        }

        thread::sleep(Duration::from_millis(1));
    }
}

fn run_predictive_loop_inner(ctx: &mut SchedulerContext, n: u64) {
    hades_omega::scheduler::run_predictive_loop(ctx, n);
}

// Re-export para evitar unused import de SECT_BLOB_SIZE em builds sem warnings
#[allow(dead_code)]
const _SECT_SIZE: usize = SECT_BLOB_SIZE;
