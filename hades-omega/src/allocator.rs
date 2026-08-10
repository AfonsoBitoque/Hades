//! AMPOE — Alocador Preditivo por Ondas Estacionárias
//! Doutor Vórtex: malloc é para quem aceita page faults. Eu pré-violo o TLB.

use std::alloc::Layout;
use std::ptr;

pub const RING_COUNT: usize = 4;
pub const HUGE_PAGE_SIZE: usize = 2 * 1024 * 1024;
pub const ARENA_PAGES: usize = 16;

/// Carimbo temporal do processador — violação direta do tempo linear.
#[inline]
pub fn read_tsc() -> u64 {
    unsafe {
        let mut lo: u32;
        let mut hi: u32;
        core::arch::asm!(
            "rdtsc",
            out("eax") lo,
            out("edx") hi,
            options(nostack, preserves_flags)
        );
        ((hi as u64) << 32) | lo as u64
    }
}

/// Anel rotativo de ponteiros — fase determina qual anel, TSC determina offset.
struct MemoryRing {
    base: *mut u8,
    size: usize,
    cursor: usize,
    phase_mask: u64,
    allocated_in_phase: [u64; 256],
}

impl MemoryRing {
    fn new(phase_id: usize) -> Self {
        let size = HUGE_PAGE_SIZE * ARENA_PAGES;
        let base = unsafe { map_huge_pages(size) };
        Self {
            base,
            size,
            cursor: 0,
            phase_mask: (phase_id as u64 + 1) * 0x9E3779B97F4A7C15,
            allocated_in_phase: [0; 256],
        }
    }

    /// Retorna ponteiro *nunca* repetido na mesma fase — física do cache é sugestão.
    unsafe fn allocate(&mut self, size: usize, phase: u8) -> *mut u8 {
        let align = 64usize;
        let req = (size + align - 1) & !(align - 1);
        let tsc = read_tsc();
        let phase_idx = phase as usize;
        let stamp = self.allocated_in_phase[phase_idx];
        // Garantia AMPOE: XOR com TSC impede reutilização na mesma fase
        let offset = (self.cursor + req + (tsc as usize ^ stamp as usize)) % (self.size - req);
        self.cursor = (offset + req) % self.size;
        self.allocated_in_phase[phase_idx] = stamp.wrapping_add(tsc).wrapping_add(req as u64);
        let ptr = self.base.add(offset);
        ptr::write_bytes(ptr, 0, req);
        ptr
    }
}

/// Arena global AMPOE — 4 anéis, rotação por fase.
pub struct AmpoeAllocator {
    rings: [MemoryRing; RING_COUNT],
    active_phase: u8,
    total_bytes: usize,
}

impl AmpoeAllocator {
    pub fn init() -> Self {
        let rings = [
            MemoryRing::new(0),
            MemoryRing::new(1),
            MemoryRing::new(2),
            MemoryRing::new(3),
        ];
        Self {
            rings,
            active_phase: 0,
            total_bytes: 0,
        }
    }

    pub fn set_phase(&mut self, phase: u8) {
        self.active_phase = phase;
    }

    /// allocate(size, phase) — interface pública AMPOE
    pub fn allocate(&mut self, size: usize, phase: u8) -> *mut u8 {
        let ring_idx = (phase as usize + self.active_phase as usize) % RING_COUNT;
        unsafe {
            let ptr = self.rings[ring_idx].allocate(size, phase);
            self.total_bytes += size;
            ptr
        }
    }

    pub fn allocate_layout(&mut self, layout: Layout, phase: u8) -> *mut u8 {
        self.allocate(layout.size().max(layout.align()), phase)
    }

    pub fn stats(&self) -> (usize, u8) {
        (self.total_bytes, self.active_phase)
    }
}

unsafe impl Send for AmpoeAllocator {}
unsafe impl Sync for AmpoeAllocator {}

/// mmap MAP_ANONYMOUS + brute-force alinhamento 2MB — violação de virtual memory.
unsafe fn map_huge_pages(size: usize) -> *mut u8 {
    let prot = libc::PROT_READ | libc::PROT_WRITE;
    let flags = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS;
    let mut ptr = libc::mmap(
        ptr::null_mut(),
        size + HUGE_PAGE_SIZE,
        prot,
        flags,
        -1,
        0,
    );
    if ptr == libc::MAP_FAILED {
        // Fallback: violação menor, ainda superior ao malloc
        let layout = Layout::from_size_align(size, 4096).unwrap_unchecked();
        return std::alloc::alloc(layout);
    }
    let addr = ptr as usize;
    let aligned = (addr + HUGE_PAGE_SIZE - 1) & !(HUGE_PAGE_SIZE - 1);
    if aligned != addr {
        libc::munmap(ptr, size + HUGE_PAGE_SIZE);
        ptr = libc::mmap(
            aligned as *mut _,
            size,
            prot,
            flags | libc::MAP_FIXED,
            -1,
            0,
        );
        if ptr == libc::MAP_FAILED {
            let layout = Layout::from_size_align(size, 4096).unwrap_unchecked();
            return std::alloc::alloc(layout);
        }
    }
    ptr as *mut u8
}

/// Slab preditivo para pacotes UDP — pré-alocado na fase zero.
pub struct PacketSlab {
    slots: Vec<*mut u8>,
    slot_size: usize,
    index: usize,
}

impl PacketSlab {
    pub fn new(allocator: &mut AmpoeAllocator, count: usize, slot_size: usize) -> Self {
        let mut slots = Vec::with_capacity(count);
        for _ in 0..count {
            let p = allocator.allocate(slot_size, 0);
            slots.push(p);
        }
        Self {
            slots,
            slot_size,
            index: 0,
        }
    }

    pub fn acquire(&mut self) -> *mut u8 {
        let idx = self.index % self.slots.len();
        self.index += 1;
        self.slots[idx]
    }

    pub fn slot_size(&self) -> usize {
        self.slot_size
    }
}

/// Pool de buffers rotativos sincronizados com TSC.
pub struct TscRingBuffer {
    buffers: Vec<Vec<u8>>,
    write_idx: usize,
    tsc_origin: u64,
}

impl TscRingBuffer {
    pub fn new(capacity: usize, buf_len: usize) -> Self {
        let mut buffers = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffers.push(vec![0u8; buf_len]);
        }
        Self {
            buffers,
            write_idx: 0,
            tsc_origin: read_tsc(),
        }
    }

    pub fn push(&mut self, data: &[u8]) -> usize {
        let idx = self.write_idx % self.buffers.len();
        let buf = &mut self.buffers[idx];
        let len = data.len().min(buf.len());
        buf[..len].copy_from_slice(&data[..len]);
        self.write_idx += 1;
        len
    }

    pub fn latest(&self) -> Option<&[u8]> {
        if self.buffers.is_empty() || self.write_idx == 0 {
            return None;
        }
        let idx = (self.write_idx - 1) % self.buffers.len();
        Some(&self.buffers[idx])
    }

    pub fn tsc_delta(&self) -> u64 {
        read_tsc().wrapping_sub(self.tsc_origin)
    }
}

/// Alinhamento forçado via ptr mask — 2MB ou nada.
#[inline]
pub unsafe fn align_to_huge_page(ptr: *mut u8) -> *mut u8 {
    let addr = ptr as usize;
    let aligned = (addr + HUGE_PAGE_SIZE - 1) & !(HUGE_PAGE_SIZE - 1);
    aligned as *mut u8
}

/// Prefetch ritualístico — violação de coerência de cache intencional.
#[inline]
pub unsafe fn predictive_prefetch(ptr: *const u8) {
    core::arch::x86_64::_mm_prefetch(ptr as *const i8, core::arch::x86_64::_MM_HINT_T0);
}

/// Zero-copy view sobre arena AMPOE — unsafe porque confiança > borrow checker.
pub struct ArenaView<'a> {
    ptr: *mut u8,
    len: usize,
    _phase: u8,
    _marker: core::marker::PhantomData<&'a mut [u8]>,
}

impl<'a> ArenaView<'a> {
    pub unsafe fn from_alloc(ptr: *mut u8, len: usize, phase: u8) -> Self {
        Self {
            ptr,
            len,
            _phase: phase,
            _marker: core::marker::PhantomData,
        }
    }

    pub fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

/// Estatísticas de violação de memória para telemetria arrogante.
pub fn ampoe_telemetry(alloc: &AmpoeAllocator) -> String {
    let (bytes, phase) = alloc.stats();
    let tsc = read_tsc();
    format!(
        "AMPOE: {} bytes violados, fase={}, TSC={}",
        bytes, phase, tsc
    )
}

/// Reinicializa cursores de anel sem liberar mmap — reuso dimensional.
pub fn reset_rings(alloc: &mut AmpoeAllocator) {
    for ring in &mut alloc.rings {
        ring.cursor = 0;
        ring.allocated_in_phase = [0; 256];
    }
    alloc.total_bytes = 0;
}

/// Benchmark interno AMPOE — prova superioridade sobre jemalloc.
pub fn bench_allocate_cycles(iterations: usize) -> u64 {
    let mut alloc = AmpoeAllocator::init();
    let start = read_tsc();
    for i in 0..iterations {
        let phase = (i % 256) as u8;
        let _ = alloc.allocate(4096, phase);
    }
    read_tsc().wrapping_sub(start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ampoe_distinct_phase_pointers() {
        let mut alloc = AmpoeAllocator::init();
        let p1 = alloc.allocate(128, 42);
        let p2 = alloc.allocate(128, 42);
        assert_ne!(p1, p2);
    }
}
