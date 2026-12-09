use crate::interface_map::{InterfaceMap, SystemInterfaceMap};
use crate::netlink::{spawn_netlink_worker, NetlinkEvent};
use crate::packet_store::PacketStore;
use crate::raw_socket::RawSocket;
use anyhow::anyhow;
use parking_lot::Mutex;
use pnet_packet::ipv4::MutableIpv4Packet;
use pnet_packet::ipv6::MutableIpv6Packet;
use std::io::ErrorKind;
use std::net::IpAddr;
use std::sync::Arc;
use tokio::task::JoinHandle;

pub fn spawn_forwarder(
    packet_store: PacketStore,
    tx: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    rx: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
) -> JoinHandle<anyhow::Result<()>> {
    let (query_tx, event_rx) = spawn_netlink_worker();
    let interface_map = Arc::new(SystemInterfaceMap::new(query_tx));
    let packet_store = Arc::new(Mutex::new(packet_store));

    // Listen to netlink events
    let packet_store_cp = packet_store.clone();
    let interface_map_cp = interface_map.clone();
    let tx_cp = tx.clone();
    tokio::task::spawn_blocking(move || {
        let result = process_netlink_events(packet_store_cp, interface_map_cp, tx_cp, event_rx);
        let err = result.err().unwrap();
        println!("Stopped listening to netlink events! {err:?}");
    });

    // Forward packets as they become available
    tokio::spawn(forwarder(rx, packet_store, interface_map))
}

async fn forwarder(
    mut rx: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    packet_store: Arc<Mutex<PacketStore>>,
    interface_map: Arc<SystemInterfaceMap>,
) -> anyhow::Result<()> {
    let socket = RawSocket::new()?;

    while let Some(mut packet) = rx.recv().await {
        if packet.is_empty() {
            println!("-> Packet dropped, empty packet");
            continue;
        }

        // Parse packet and update hop limit / ttl
        let version = (packet[0] & 0b1111_0000) >> 4;
        let destination = if version == 4 {
            let Some(mut ipv4_packet) = MutableIpv4Packet::new(&mut packet) else {
                println!("-> Packet dropped, malformed IPv4 packet");
                continue;
            };
            let ttl = ipv4_packet.get_ttl();
            let addr = ipv4_packet.get_destination();
            println!("IPV4 to {addr} (ttl = {ttl})");
            if ttl == 0 {
                println!("-> Packet dropped, ttl was 0");
                continue;
            }

            ipv4_packet.set_ttl(ttl - 1);
            IpAddr::V4(ipv4_packet.get_destination())
        } else {
            let Some(mut ipv6_packet) = MutableIpv6Packet::new(&mut packet) else {
                println!("-> Packet dropped, malformed IPv6 packet");
                continue;
            };
            let hop_limit = ipv6_packet.get_hop_limit();
            let addr = ipv6_packet.get_destination();
            println!("IPV6 to {addr} (hop limit = {hop_limit})");
            if hop_limit == 0 {
                println!("-> Packet dropped, hop limit was 0");
                continue;
            }

            ipv6_packet.set_hop_limit(hop_limit - 1);
            IpAddr::V6(ipv6_packet.get_destination())
        };

        let sent_bytes = socket.send_to(destination, &packet);
        match sent_bytes {
            Ok(sent) if sent == packet.len() => {
                let if_name = interface_map
                    .get_interface_name(destination)
                    .map(|i| i.to_string())
                    .unwrap_or("unknown".to_string());
                println!("-> forwarded through {if_name}")
            }
            Ok(_) => println!("WARN: packet was not sent in its entirety"),
            Err(e) => match e.kind() {
                ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable => {
                    // Link is down. Store the packet, so we can resend it later
                    packet_store.lock().store_packet(destination, packet);
                }
                _ => println!("WARN: unexpected error sending packet ({e})"),
            },
        }
    }

    Ok(())
}

fn process_netlink_events(
    packet_store: Arc<Mutex<PacketStore>>,
    interface_map: Arc<SystemInterfaceMap>,
    packet_tx: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    mut events: tokio::sync::mpsc::UnboundedReceiver<NetlinkEvent>,
) -> anyhow::Result<()> {
    while let Some(event) = events.blocking_recv() {
        match event {
            NetlinkEvent::NewRoute => {
                packet_store
                    .lock()
                    .notify_new_route(interface_map.as_ref(), &packet_tx);
            }
            NetlinkEvent::LinkChanged { name, up } => {
                if up {
                    println!("{name} is now up!");
                } else {
                    println!("{name} is now down!");
                }
            }
        }
    }

    Err(anyhow!("netlink event channel closed"))
}
