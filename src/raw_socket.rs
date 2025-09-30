use anyhow::Context;
use socket2::{Domain, Protocol, SockAddr, Socket, Type};
use std::net::{IpAddr, SocketAddrV4, SocketAddrV6};

pub struct RawSocket {
    ipv4: Socket,
    ipv6: Socket,
}

impl RawSocket {
    pub fn new() -> anyhow::Result<Self> {
        const IPPROTO_RAW: i32 = 255;
        let ipv4 = Socket::new_raw(Domain::IPV4, Type::RAW, Some(Protocol::from(IPPROTO_RAW)))
            .context("failed to open raw IPv4 socket")?;
        let ipv6 = Socket::new_raw(Domain::IPV6, Type::RAW, Some(Protocol::from(IPPROTO_RAW)))
            .context("failed to open raw IPv6 socket")?;

        Ok(Self { ipv4, ipv6 })
    }

    pub fn send_to(&self, addr: IpAddr, packet: &[u8]) -> std::io::Result<usize> {
        match addr {
            IpAddr::V4(ipv4) => self
                .ipv4
                .send_to(packet, &SockAddr::from(SocketAddrV4::new(ipv4, 0))),
            IpAddr::V6(ipv6) => self
                .ipv6
                .send_to(packet, &SockAddr::from(SocketAddrV6::new(ipv6, 0, 0, 0))),
        }
    }
}
