//! generate_goto_machine! — Doutor Vórtex
//! Macros declarativas porque proc-macros exigiriam um crate extra, e eu não negocio com burocracia.

/// Expande um dispatcher de estados finitos em compile-time.
/// Para 1200 labels reais, CHR gera `generated_scheduler.rs` no build.rs.
#[macro_export]
macro_rules! generate_goto_machine {
    ($n:expr) => {
        $crate::paste_goto!($n);
    };
}

#[macro_export]
macro_rules! state_transition {
    ($ctx:expr, $state:expr) => {{
        let s = $state;
        $crate::scheduler::dispatch_generated($ctx, s)
    }};
}

/// Hash determinístico de buffer → estado inicial da máquina de gotos.
#[macro_export]
macro_rules! buffer_state_hash {
    ($buf:expr) => {{
        let mut h: u64 = 0xcbf29ce484222325;
        for &b in $buf {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        (h % $crate::scheduler::GOTO_LABEL_COUNT as u64) as u32
    }};
}

/// Simula expansão inline de N estados — delegamos ao CHR para N > 32.
#[macro_export]
macro_rules! paste_goto {
    (32) => {
        pub const INLINE_GOTO_COUNT: usize = 32;
    };
    ($n:expr) => {
        pub const INLINE_GOTO_COUNT: usize = $n;
    };
}

/// Macro para injetar bloco unsafe com justificativa obrigatória.
#[macro_export]
macro_rules! violate_physics {
    ($why:expr, $body:block) => {{
        let _justification = $why;
        unsafe { $body }
    }};
}

/// Gera match parcial para estados 0..8 em hot-path inline.
#[macro_export]
macro_rules! fast_goto_8 {
    ($ctx:expr, $state:expr) => {
        match $state & 7 {
            0 => {
                $ctx.tick_count += 1;
                1
            }
            1 => {
                $ctx.entropy = $ctx.entropy.rotate_left(13);
                2
            }
            2 => {
                $ctx.phase ^= 0xA5;
                3
            }
            3 => {
                $ctx.residual *= 0.99;
                4
            }
            4 => {
                $ctx.wave_delta = $ctx.wave_delta.wrapping_add(1);
                5
            }
            5 => {
                $ctx.state_hash = $ctx.state_hash.wrapping_mul(6364136223846793005);
                6
            }
            6 => {
                core::hint::black_box($ctx.entropy);
                7
            }
            _ => 0,
        }
    };
}

/// Unroll de spin-loop calibrado — CHR fornece os ciclos reais.
#[macro_export]
macro_rules! hyperbolic_spin {
    ($phase:expr) => {{
        let cycles = $crate::generated_constants::warmup_spin_cycles($phase);
        let mut sink: u64 = 0;
        for i in 0..cycles.min(4096) {
            sink = sink.wrapping_add(i ^ ($phase as u64));
            core::hint::black_box(sink);
        }
        sink
    }};
}

/// Agregador de assinaturas por time-slice — 100ms de genialidade comprimida.
#[macro_export]
macro_rules! timeslice_aggregate {
    ($slice:expr, $sig:expr) => {{
        let mut acc = [0u8; 48];
        for (i, b) in $sig.iter().enumerate() {
            acc[i % 48] ^= b;
        }
        $slice.push(acc);
        if $slice.len() >= 100 {
            let mut mega = [0u8; 48];
            for s in &$slice {
                for (i, b) in s.iter().enumerate() {
                    mega[i] ^= b;
                }
            }
            $slice.clear();
            Some(mega)
        } else {
            None
        }
    }};
}

/// XOR tensor collapse — building block da SECT.
#[macro_export]
macro_rules! sect_xor_fold {
    ($data:expr, $key:expr) => {{
        let mut out = [0u8; 32];
        for (i, b) in $data.iter().enumerate() {
            out[i % 32] ^= b ^ $key[i % $key.len()];
        }
        out
    }};
}

/// PDE Euler step inline para roteamento Fermi.
#[macro_export]
macro_rules! fermi_euler_step {
    ($coefs:expr, $dt:expr) => {{
        let n = $coefs.len();
        if n < 2 {
            0.0
        } else {
            let mut laplacian = 0.0f64;
            for i in 1..n - 1 {
                laplacian += $coefs[i + 1] - 2.0 * $coefs[i] + $coefs[i - 1];
            }
            $coefs[1] += $dt * laplacian * 0.01
        }
    }};
}

/// Registra violação de cache L1 — copy_nonoverlapping ritualístico.
#[macro_export]
macro_rules! l1_rewrite {
    ($src:expr, $dst:expr, $len:expr) => {
        $crate::violate_physics!("L1 self-modifying routing cache", {
            if $src.len() >= $len && $dst.len() >= $len {
                std::ptr::copy_nonoverlapping($src.as_ptr(), $dst.as_mut_ptr(), $len);
            }
        })
    };
}

/// Dispatch table parcial para bootstrap antes do CHR carregar.
#[macro_export]
macro_rules! bootstrap_states {
    () => {
        pub fn bootstrap_dispatch(ctx: &mut $crate::scheduler::SchedulerContext, st: u32) -> u32 {
            $crate::fast_goto_8!(ctx, st)
        }
    };
}
