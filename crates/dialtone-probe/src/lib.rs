//! One probe round costs about 1 KB: five DNS queries and one TCP handshake, no payload.
//! No root, no ICMP, nothing outside std, so the same code runs on macOS, Windows and Linux.

pub mod dns;

use dialtone_core::Round;
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct ProbeConfig {
    /// Queries rotate across these, so one resolver having a bad minute does not read as loss.
    pub resolvers: Vec<SocketAddr>,
    pub query_name: String,
    pub queries: usize,
    pub spacing: Duration,
    pub connect_target: SocketAddr,
    pub timeout: Duration,
}

impl Default for ProbeConfig {
    fn default() -> Self {
        ProbeConfig {
            resolvers: vec![SocketAddr::from(([1, 1, 1, 1], 53)), SocketAddr::from(([8, 8, 8, 8], 53))],
            query_name: "example.com".into(),
            queries: 5,
            spacing: Duration::from_millis(100),
            connect_target: SocketAddr::from(([1, 1, 1, 1], 443)),
            timeout: Duration::from_millis(1500),
        }
    }
}

pub fn run_round(cfg: &ProbeConfig) -> Round {
    let at_ms = now_ms();
    let dns_ms = probe_dns(cfg);
    let connect_ms = probe_connect(cfg.connect_target, cfg.timeout * 2);
    Round { at_ms, dns_ms, connect_ms }
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Round trip per query; None when no matching reply arrives before the timeout.
pub fn probe_dns(cfg: &ProbeConfig) -> Vec<Option<f64>> {
    let socket = match UdpSocket::bind(("0.0.0.0", 0)) {
        Ok(s) => s,
        // No usable interface at all reads the same as every query lost.
        Err(_) => return vec![None; cfg.queries],
    };
    let base = (now_ms() as u16) ^ (std::process::id() as u16);
    (0..cfg.queries)
        .map(|i| {
            if i > 0 {
                sleep(cfg.spacing);
            }
            let id = base.wrapping_add(i as u16);
            let resolver = cfg.resolvers[i % cfg.resolvers.len()];
            one_query(&socket, resolver, id, &cfg.query_name, cfg.timeout)
        })
        .collect()
}

fn one_query(socket: &UdpSocket, to: SocketAddr, id: u16, name: &str, timeout: Duration) -> Option<f64> {
    let packet = dns::build_query(id, name);
    let start = Instant::now();
    socket.send_to(&packet, to).ok()?;
    let mut buf = [0u8; 512];
    loop {
        let left = timeout.checked_sub(start.elapsed())?;
        socket.set_read_timeout(Some(left.max(Duration::from_millis(1)))).ok()?;
        // A late reply to an earlier query is skipped rather than miscounted for this one.
        match socket.recv_from(&mut buf) {
            Ok((n, from)) if from == to && dns::is_reply_to(id, &buf[..n]) => {
                return Some(start.elapsed().as_secs_f64() * 1000.0);
            }
            Ok(_) => continue,
            Err(_) => return None,
        }
    }
}

/// Time to complete one TCP handshake; the connection is closed straight away.
pub fn probe_connect(target: SocketAddr, timeout: Duration) -> Option<f64> {
    let start = Instant::now();
    TcpStream::connect_timeout(&target, timeout).ok()?;
    Some(start.elapsed().as_secs_f64() * 1000.0)
}
