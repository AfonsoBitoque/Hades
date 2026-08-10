//! Transport UDP + FEC 4ª Dimensão — Doutor Vórtex
//! sendmmsg/recvmmsg porque syscalls sequenciais são para quem aceita a velocidade da luz.

use crate::generated_constants;
use std::io;
use std::mem;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::ptr;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_PACKET_SIZE: usize = 1400;
pub const FEC_DATA_SHARDS: usize = 4;
pub const FEC_PARITY_SHARDS: usize = 2;
pub const BATCH_SIZE: usize = 32;

/// Header HADES wire — timestamp negativo indica paridade temporal.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct HadesPacketHeader {
    pub magic: u32,
    pub seq: u64,
    pub timestamp_ns: i64,
    pub shard_idx: u8,
    pub shard_total: u8,
    pub parity: u8,
    pub flags: u8,
}

impl HadesPacketHeader {
    pub const MAGIC: u32 = 0x4841_4445; // "HADE"

    pub fn encode(&self) -> [u8; 24] {
        let mut buf = [0u8; 24];
        buf[0..4].copy_from_slice(&self.magic.to_le_bytes());
        buf[4..12].copy_from_slice(&self.seq.to_le_bytes());
        buf[12..20].copy_from_slice(&self.timestamp_ns.to_le_bytes());
        buf[20] = self.shard_idx;
        buf[21] = self.shard_total;
        buf[22] = self.parity;
        buf[23] = self.flags;
        buf
    }

    pub fn decode(buf: &[u8; 24]) -> Self {
        Self {
            magic: u32::from_le_bytes(buf[0..4].try_into().unwrap_or([0; 4])),
            seq: u64::from_le_bytes(buf[4..12].try_into().unwrap_or([0; 8])),
            timestamp_ns: i64::from_le_bytes(buf[12..20].try_into().unwrap_or([0; 8])),
            shard_idx: buf[20],
            shard_total: buf[21],
            parity: buf[22],
            flags: buf[23],
        }
    }
}

/// FEC preditivo — Reed-Solomon simulado via XOR GF(256).
pub struct PredictiveFec {
    pub history_loss: f64,
    pub block_counter: u64,
    pub parity_cache: [[u8; MAX_PACKET_SIZE]; FEC_PARITY_SHARDS],
}

impl PredictiveFec {
    pub fn new() -> Self {
        Self {
            history_loss: 0.03,
            block_counter: 0,
            parity_cache: [[0u8; MAX_PACKET_SIZE]; FEC_PARITY_SHARDS],
        }
    }

    /// Calcula paridade para o *próximo* bloco baseado no histórico.
    pub fn compute_predictive_parity(&mut self, shards: &[&[u8]]) -> Vec<u8> {
        let predicted = generated_constants::fec_parity_predictor(
            self.history_loss,
            self.block_counter as usize,
        );
        let mut parity = vec![predicted; MAX_PACKET_SIZE];
        for (i, shard) in shards.iter().enumerate() {
            for (j, &b) in shard.iter().enumerate().take(MAX_PACKET_SIZE) {
                parity[j] ^= b.wrapping_mul((i + 1) as u8);
            }
        }
        let idx = (self.block_counter as usize) % FEC_PARITY_SHARDS;
        parity.truncate(256);
        self.parity_cache[idx][..parity.len()].copy_from_slice(&parity);
        self.block_counter += 1;
        parity
    }

    pub fn record_loss(&mut self, lost: bool) {
        let sample = if lost { 1.0 } else { 0.0 };
        self.history_loss = self.history_loss * 0.95 + sample * 0.05;
    }

    /// Reconstrói shard ausente — algebra linear simulada.
    pub fn reconstruct(&self, shards: &mut [Option<Vec<u8>>]) -> bool {
        let missing = shards.iter().filter(|s| s.is_none()).count();
        if missing == 0 {
            return true;
        }
        if missing > FEC_PARITY_SHARDS {
            return false;
        }
        for i in 0..shards.len() {
            if shards[i].is_none() {
                let mut recovered = vec![0u8; 256];
                for (j, other) in shards.iter().enumerate() {
                    if j != i {
                        if let Some(data) = other {
                            for (k, &b) in data.iter().enumerate().take(256) {
                                recovered[k] ^= b.wrapping_mul((j + 1) as u8);
                            }
                        }
                    }
                }
                recovered[0] ^= (i as u8).wrapping_mul(0x5A);
                shards[i] = Some(recovered);
            }
        }
        true
    }
}

impl Default for PredictiveFec {
    fn default() -> Self {
        Self::new()
    }
}

/// Engine de transporte UDP com batching.
pub struct HadesTransport {
    socket: UdpSocket,
    local_addr: SocketAddr,
    fec: PredictiveFec,
    seq: u64,
    send_buf: Vec<[u8; MAX_PACKET_SIZE]>,
}

impl HadesTransport {
    pub fn bind(port: u16) -> io::Result<Self> {
        let addr = SocketAddr::from((Ipv4Addr::UNSPECIFIED, port));
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        let local_addr = socket.local_addr()?;
        Ok(Self {
            socket,
            local_addr,
            fec: PredictiveFec::new(),
            seq: 0,
            send_buf: Vec::with_capacity(BATCH_SIZE),
        })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    fn now_ns() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as i64)
            .unwrap_or(0)
    }

    /// Envia pacote com FEC preditivo e timestamp negativo na paridade.
    pub fn send_with_fec(&mut self, dest: SocketAddr, payload: &[u8]) -> io::Result<usize> {
        let shards: Vec<&[u8]> = payload
            .chunks(payload.len() / FEC_DATA_SHARDS + 1)
            .collect();
        let parity = self.fec.compute_predictive_parity(&shards);
        let mut sent = 0usize;
        for (i, shard) in shards.iter().enumerate() {
            let hdr = HadesPacketHeader {
                magic: HadesPacketHeader::MAGIC,
                seq: self.seq,
                timestamp_ns: Self::now_ns(),
                shard_idx: i as u8,
                shard_total: (shards.len() + 1) as u8,
                parity: 0,
                flags: 0,
            };
            let mut packet = vec![0u8; 24 + shard.len()];
            packet[..24].copy_from_slice(&hdr.encode());
            packet[24..].copy_from_slice(shard);
            sent += self.socket.send_to(&packet, dest)?;
        }
        let parity_hdr = HadesPacketHeader {
            magic: HadesPacketHeader::MAGIC,
            seq: self.seq,
            timestamp_ns: -Self::now_ns(), // paridade temporal: anterior E próximo
            shard_idx: shards.len() as u8,
            shard_total: (shards.len() + 1) as u8,
            parity: 1,
            flags: 0x80,
        };
        let mut parity_pkt = vec![0u8; 24 + parity.len()];
        parity_pkt[..24].copy_from_slice(&parity_hdr.encode());
        parity_pkt[24..].copy_from_slice(&parity);
        sent += self.socket.send_to(&parity_pkt, dest)?;
        self.seq += 1;
        Ok(sent)
    }

    /// sendmmsg batch — paralelismo de syscalls.
    pub fn send_batch(&mut self, dest: SocketAddr, packets: &[Vec<u8>]) -> io::Result<usize> {
        if packets.is_empty() {
            return Ok(0);
        }
        unsafe { self.sendmmsg_impl(dest, packets) }
    }

    unsafe fn sendmmsg_impl(&self, dest: SocketAddr, packets: &[Vec<u8>]) -> io::Result<usize> {
        let dest_sock = socket2_sockaddr_in(dest);
        let batch = packets.len().min(BATCH_SIZE);
        let mut iovecs: Vec<libc::iovec> = Vec::with_capacity(batch);
        let mut msgs: Vec<libc::mmsghdr> = Vec::with_capacity(batch);
        let mut bufs: Vec<*const u8> = Vec::with_capacity(batch);
        let mut lens: Vec<usize> = Vec::with_capacity(batch);

        for pkt in packets.iter().take(batch) {
            bufs.push(pkt.as_ptr());
            lens.push(pkt.len());
        }

        for i in 0..batch {
            iovecs.push(libc::iovec {
                iov_base: bufs[i] as *mut _,
                iov_len: lens[i],
            });
        }

        for i in 0..batch {
            msgs.push(libc::mmsghdr {
                msg_hdr: libc::msghdr {
                    msg_name: &dest_sock as *const _ as *mut _,
                    msg_namelen: mem::size_of::<libc::sockaddr_in>() as u32,
                    msg_iov: &mut iovecs[i] as *mut _,
                    msg_iovlen: 1,
                    msg_control: ptr::null_mut(),
                    msg_controllen: 0,
                    msg_flags: 0,
                },
                msg_len: 0,
            });
        }

        let ret = libc::sendmmsg(
            std::os::unix::io::AsRawFd::as_raw_fd(&self.socket),
            msgs.as_mut_ptr(),
            batch as u32,
            0,
        );
        if ret < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(ret as usize)
        }
    }

    /// recvmmsg batch receive.
    pub fn recv_batch(&self, bufs: &mut [Vec<u8>]) -> io::Result<usize> {
        unsafe { self.recvmmsg_impl(bufs) }
    }

    unsafe fn recvmmsg_impl(&self, bufs: &mut [Vec<u8>]) -> io::Result<usize> {
        let batch = bufs.len().min(BATCH_SIZE);
        let mut iovecs: Vec<libc::iovec> = Vec::with_capacity(batch);
        let mut msgs: Vec<libc::mmsghdr> = Vec::with_capacity(batch);
        let mut addrs: Vec<libc::sockaddr_in> = vec![mem::zeroed(); batch];

        for buf in bufs.iter_mut().take(batch) {
            if buf.len() < MAX_PACKET_SIZE {
                buf.resize(MAX_PACKET_SIZE, 0);
            }
            iovecs.push(libc::iovec {
                iov_base: buf.as_mut_ptr() as *mut libc::c_void,
                iov_len: buf.len(),
            });
        }

        for i in 0..batch {
            msgs.push(libc::mmsghdr {
                msg_hdr: libc::msghdr {
                    msg_name: &mut addrs[i] as *mut _ as *mut _,
                    msg_namelen: mem::size_of::<libc::sockaddr_in>() as u32,
                    msg_iov: &mut iovecs[i] as *mut _,
                    msg_iovlen: 1,
                    msg_control: ptr::null_mut(),
                    msg_controllen: 0,
                    msg_flags: 0,
                },
                msg_len: 0,
            });
        }

        let ret = libc::recvmmsg(
            std::os::unix::io::AsRawFd::as_raw_fd(&self.socket),
            msgs.as_mut_ptr(),
            batch as u32,
            libc::MSG_DONTWAIT,
            ptr::null_mut(),
        );
        if ret < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::WouldBlock {
                Ok(0)
            } else {
                Err(err)
            }
        } else {
            Ok(ret as usize)
        }
    }

    /// Receive single packet non-blocking.
    pub fn recv_one(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        match self.socket.recv_from(buf) {
            Ok(v) => Ok(v),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok((0, self.local_addr)),
            Err(e) => Err(e),
        }
    }

    pub fn fec_mut(&mut self) -> &mut PredictiveFec {
        &mut self.fec
    }
}

fn socket2_sockaddr_in(addr: SocketAddr) -> libc::sockaddr_in {
    match addr {
        SocketAddr::V4(v4) => {
            let ip = u32::from_ne_bytes(v4.ip().octets());
            libc::sockaddr_in {
                sin_family: libc::AF_INET as _,
                sin_port: v4.port().to_be(),
                sin_addr: libc::in_addr { s_addr: ip },
                sin_zero: [0; 8],
            }
        }
        _ => unsafe { mem::zeroed() },
    }
}

/// GSO simulado — agrupa pacotes por fluxo.
pub struct GsoGrouper {
    flows: Vec<Vec<Vec<u8>>>,
}

impl GsoGrouper {
    pub fn new() -> Self {
        Self { flows: Vec::new() }
    }

    pub fn push(&mut self, flow_id: usize, packet: Vec<u8>) {
        while self.flows.len() <= flow_id {
            self.flows.push(Vec::new());
        }
        self.flows[flow_id].push(packet);
    }

    pub fn drain_flow(&mut self, flow_id: usize) -> Vec<Vec<u8>> {
        if flow_id >= self.flows.len() {
            return Vec::new();
        }
        std::mem::take(&mut self.flows[flow_id])
    }
}

impl Default for GsoGrouper {
    fn default() -> Self {
        Self::new()
    }
}

/// Telemetria de transporte.
pub fn transport_telemetry(t: &HadesTransport) -> String {
    format!(
        "UDP-4D: addr={}, seq={}, loss={:.4}",
        t.local_addr(),
        t.seq,
        t.fec.history_loss
    )
}

/// Parse header de pacote recebido.
pub fn parse_packet(data: &[u8]) -> Option<(HadesPacketHeader, &[u8])> {
    if data.len() < 24 {
        return None;
    }
    let mut hdr_buf = [0u8; 24];
    hdr_buf.copy_from_slice(&data[..24]);
    let hdr = HadesPacketHeader::decode(&hdr_buf);
    if hdr.magic != HadesPacketHeader::MAGIC {
        return None;
    }
    Some((hdr, &data[24..]))
}

/// Delay de gossip derivado do timestamp negativo.
pub fn temporal_parity_delay(timestamp_ns: i64) -> u64 {
    if timestamp_ns >= 0 {
        0
    } else {
        ((-timestamp_ns) / 1_000_000) as u64
    }
}
