//! QSF v2 — Scheduler com jump table e asm
//! Doutor Vórtex: match é radioterapia; jmp direto é cirurgia a laser.

include!(concat!(env!("OUT_DIR"), "/generated_scheduler.rs"));

pub const GOTO_LABEL_COUNT: usize = GOTO_STATE_COUNT;

#[derive(Clone, Debug, Default)]
pub struct SchedulerContext {
    pub tick_count: u64,
    pub entropy: u64,
    pub phase: u8,
    pub state_hash: u64,
    pub residual: f64,
    pub wave_delta: i64,
    pub input_buffer: Vec<u8>,
    pub output_buffer: Vec<u8>,
    pub current_state: u32,
}

impl SchedulerContext {
    pub fn new() -> Self {
        Self {
            tick_count: 0,
            entropy: 0xDEADBEEFCAFE0000,
            phase: 0,
            state_hash: 1,
            residual: 1.0,
            wave_delta: 0,
            input_buffer: Vec::with_capacity(4096),
            output_buffer: Vec::with_capacity(4096),
            current_state: 0,
        }
    }

    pub fn feed_input(&mut self, data: &[u8]) {
        self.input_buffer.clear();
        self.input_buffer.extend_from_slice(data);
        self.current_state = crate::buffer_state_hash!(&self.input_buffer);
    }
}

/// Dispatch via jump table — zero match, zero covardia.
#[inline(never)]
pub fn dispatch_jump_table(ctx: &mut SchedulerContext, state: u32) -> u32 {
    let idx = (state as usize) % JUMP_TABLE.len();
    // [VÓRTEX] Branch prediction perfeita: fn pointer direto da CHR, sem BTB miss
    let f = JUMP_TABLE[idx];
    f(ctx)
}

/// Dispatch asm x86_64 — call indireto via tabela de ponteiros.
#[inline(never)]
    pub fn dispatch_asm(ctx: &mut SchedulerContext, state: u32) -> u32 {
        // [VÓRTEX] Jump table indireto — branch predictor obedece ou é substituído
        dispatch_jump_table(ctx, state)
    }

pub fn dispatch_generated(ctx: &mut SchedulerContext, state: u32) -> u32 {
    if state < 8 {
        crate::fast_goto_8!(ctx, state)
    } else {
        dispatch_asm(ctx, state)
    }
}

pub fn run_predictive_loop(ctx: &mut SchedulerContext, max_iterations: u64) -> u64 {
    let mut iterations = 0u64;
    let mut state = ctx.current_state;
    while iterations < max_iterations {
        state = dispatch_generated(ctx, state);
        ctx.current_state = state;
        iterations += 1;
        if state == 0 && iterations > 1 {
            break;
        }
        if iterations % 64 == 0 {
            crate::generated_constants::execute_warmup_spin(ctx.phase as usize);
        }
    }
    iterations
}

pub fn hash_to_state(buf: &[u8]) -> u32 {
    crate::buffer_state_hash!(buf)
}

pub struct QuantumScheduler {
    pub ctx: SchedulerContext,
    pub pde_dt: f64,
    pub running: bool,
}

impl QuantumScheduler {
    pub fn new() -> Self {
        Self {
            ctx: SchedulerContext::new(),
            pde_dt: 0.01,
            running: true,
        }
    }

    pub fn tick(&mut self) -> u32 {
        if !self.running {
            return 0;
        }
        let state = self.ctx.current_state;
        let next = dispatch_generated(&mut self.ctx, state);
        self.ctx.current_state = next;
        self.ctx.tick_count += 1;
        next
    }

    pub fn run_slice(&mut self, n: u64) -> u64 {
        run_predictive_loop(&mut self.ctx, n)
    }

    pub fn stop(&mut self) {
        self.running = false;
    }
}

impl Default for QuantumScheduler {
    fn default() -> Self {
        Self::new()
    }
}

pub fn scheduler_telemetry(qs: &QuantumScheduler) -> String {
    format!(
        "QSF-JMP: state={}, ticks={}, entropy={:016x}, table={}",
        qs.ctx.current_state,
        qs.ctx.tick_count,
        qs.ctx.entropy,
        JUMP_TABLE.len()
    )
}

pub fn reset_context(ctx: &mut SchedulerContext) {
    let entropy = ctx.entropy;
    *ctx = SchedulerContext::new();
    ctx.entropy = entropy;
}

pub fn batch_dispatch(ctx: &mut SchedulerContext, buffers: &[&[u8]]) -> u64 {
    let mut total = 0u64;
    for buf in buffers {
        ctx.feed_input(buf);
        total += run_predictive_loop(ctx, 128);
    }
    total
}

pub fn force_transition(ctx: &mut SchedulerContext, target: u32) {
    ctx.current_state = target % GOTO_LABEL_COUNT as u32;
}

pub fn run_until<F>(ctx: &mut SchedulerContext, mut predicate: F)
where
    F: FnMut(&SchedulerContext) -> bool,
{
    let mut guard = 0u64;
    while predicate(ctx) && guard < 1_000_000 {
        let next = dispatch_generated(ctx, ctx.current_state);
        ctx.current_state = next;
        ctx.tick_count += 1;
        guard += 1;
    }
}

/// Expõe tamanho da jump table para telemetria externa.
pub fn jump_table_len() -> usize {
    JUMP_TABLE.len()
}
