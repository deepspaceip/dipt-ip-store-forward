use crate::interface_map::InterfaceMap;
use anyhow::{anyhow, Context};
use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::{cmp, fs};

pub struct PacketStore {
    packets_by_destination: HashMap<IpAddr, VecDeque<Vec<u8>>>,
    next_packet_id: u64,
    stored_packets_dir: PathBuf,
}

impl PacketStore {
    pub fn new(stored_packets_dir: PathBuf) -> anyhow::Result<Self> {
        let mut packets_by_destination: HashMap<_, VecDeque<_>> = HashMap::default();

        // Each destination collects packets in its own directory
        let mut highest_packet_id = 0;
        fs::create_dir_all(&stored_packets_dir)?;
        for destination_entry in fs::read_dir(&stored_packets_dir)? {
            let destination_entry = destination_entry?;
            let is_dir = destination_entry.file_type().is_ok_and(|t| t.is_dir());
            if !is_dir {
                println!(
                    "WARN: non-directory file found when loading packet store from disk: {}",
                    destination_entry.path().display()
                );
                continue;
            }

            let destination_name = destination_entry.file_name();
            let destination_ip: IpAddr = destination_name
                .to_str()
                .ok_or(anyhow!("destination dir name was not a valid string"))?
                .parse()?;
            let packets_for_this_destination =
                packets_by_destination.entry(destination_ip).or_default();

            let mut packets_by_id = Vec::new();
            for packet_entry in fs::read_dir(destination_entry.path())? {
                let packet_entry = packet_entry?;
                let packet_entry_path = packet_entry.path();
                let is_file = packet_entry.file_type().is_ok_and(|t| t.is_file());
                if !is_file {
                    println!(
                        "WARN: non-file found when loading packet store from disk: {}",
                        packet_entry_path.display()
                    );
                    continue;
                }

                let Some(name) = packet_entry_path.file_name() else {
                    println!(
                        "WARN: missing file name when loading packet store from disk: {}",
                        packet_entry_path.display()
                    );
                    continue;
                };

                let name = name
                    .to_str()
                    .ok_or(anyhow!("packet file name was not a valid string"))?;
                let packet_id: u64 = name.parse().with_context(|| {
                    format!(
                        "packet file name was not a valid integer (path = `{}`)",
                        packet_entry_path.display()
                    )
                })?;

                highest_packet_id = cmp::max(highest_packet_id, packet_id);
                packets_by_id.push((packet_id, packet_entry_path));
            }

            // Make sure packets with lower ids come first
            packets_by_id.sort_unstable_by_key(|p| p.0);
            for (_, packet_path) in packets_by_id {
                let bytes = fs::read(packet_path).context("failed to read packet bytes")?;
                packets_for_this_destination.push_back(bytes);
            }
        }

        Ok(Self {
            packets_by_destination,
            next_packet_id: highest_packet_id + 1,
            stored_packets_dir,
        })
    }

    fn store_packet_on_disk(
        &mut self,
        packet_id: u64,
        destination: IpAddr,
        bytes: &[u8],
    ) -> anyhow::Result<()> {
        let destination_dir = Self::get_destination_dir(&self.stored_packets_dir, destination);
        fs::create_dir_all(&destination_dir)?;

        let packet_path = destination_dir.join(packet_id.to_string());
        fs::write(&packet_path, bytes).context("failed to write packet bytes to disk")?;

        Ok(())
    }

    pub fn store_packet(&mut self, destination: IpAddr, bytes: Vec<u8>) {
        let packet_id = self.next_packet_id;
        self.next_packet_id += 1;

        if let Err(e) = self.store_packet_on_disk(packet_id, destination, &bytes) {
            println!(
                "WARN: failed to store packet to {destination} with id `{packet_id}`. Error: {e:?}"
            );
        }

        self.packets_by_destination
            .entry(destination)
            .or_default()
            .push_back(bytes);
    }

    fn resend_packets(
        stored_packets_dir: &Path,
        destination: IpAddr,
        packets: &mut VecDeque<Vec<u8>>,
        tx: &tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    ) {
        let packet_count = packets.len();
        for packet in packets.drain(..) {
            // If the channel is closed, an error will be shown on the forwarder's end
            tx.send(packet).ok();
        }

        // All packets to this destination have been resent, so we can get rid of them on disk
        let destination_dir = Self::get_destination_dir(stored_packets_dir, destination);
        if let Err(e) = fs::remove_dir_all(&destination_dir) {
            if packet_count > 0 {
                println!(
                    "WARN: failed to remove directory `{}`. Error: {e}",
                    destination_dir.display()
                );
            }
        }

        if packet_count > 0 {
            println!("* {destination} became reachable; forwarded {packet_count} packets");
        }
    }

    pub fn notify_new_route(
        &mut self,
        interface_map: &dyn InterfaceMap,
        tx: &tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    ) {
        // There are new routes, so let's discard cached interface info and see if any of the
        // stored packets has an outgoing interface now (in which case we can resend).
        interface_map.purge_cache();
        for (destination, packets) in &mut self.packets_by_destination {
            let packet_if_name = interface_map.get_interface_name(*destination);
            if packet_if_name.is_some() {
                Self::resend_packets(&self.stored_packets_dir, *destination, packets, tx);
            }
        }
    }

    fn get_destination_dir(stored_packets_dir: &Path, destination: IpAddr) -> PathBuf {
        stored_packets_dir.join(destination.to_string())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use parking_lot::Mutex;
    use std::net::Ipv4Addr;
    use std::sync::Arc;
    use temp_dir::TempDir;

    const TEST_IP1: IpAddr = IpAddr::V4(Ipv4Addr::new(200, 200, 200, 200));
    const TEST_IP2: IpAddr = IpAddr::V4(Ipv4Addr::new(100, 100, 100, 100));

    #[derive(Default)]
    struct FakeInterfaceMap {
        interfaces_by_destination: Mutex<HashMap<IpAddr, Arc<str>>>,
    }

    impl InterfaceMap for FakeInterfaceMap {
        fn get_interface_name(&self, destination: IpAddr) -> Option<Arc<str>> {
            self.interfaces_by_destination
                .lock()
                .get(&destination)
                .cloned()
        }

        fn purge_cache(&self) {}
    }

    impl FakeInterfaceMap {
        fn insert(&self, destination: IpAddr, name: Arc<str>) {
            self.interfaces_by_destination
                .lock()
                .insert(destination, name);
        }
    }

    fn assert_packet_stores_are_equivalent(store1: &PacketStore, store2: &PacketStore) {
        assert_eq!(store1.next_packet_id, store2.next_packet_id);

        let store1_packets: HashMap<_, _> = store1
            .packets_by_destination
            .iter()
            .flat_map(|(k, v)| if v.is_empty() { None } else { Some((k, v)) })
            .collect();
        let store2_packets = store2
            .packets_by_destination
            .iter()
            .flat_map(|(k, v)| if v.is_empty() { None } else { Some((k, v)) })
            .collect();

        assert_eq!(store1_packets, store2_packets);
    }

    #[test]
    fn test_new_store_is_empty() {
        let tmp = TempDir::new().unwrap();
        let store = PacketStore::new(tmp.path().to_owned()).unwrap();
        assert!(store.packets_by_destination.is_empty());
    }

    #[test]
    fn test_store_packet_is_persisted() {
        let tmp = TempDir::new().unwrap();
        let mut store = PacketStore::new(tmp.path().to_owned()).unwrap();

        let packets = [
            (TEST_IP1, vec![1, 2, 3, 4]),
            (TEST_IP1, vec![4, 5, 6, 7]),
            (TEST_IP2, vec![8, 9, 10, 11]),
        ];
        for (addr, body) in packets {
            store.store_packet(addr, body);
        }

        let from_disk = PacketStore::new(tmp.path().to_owned()).unwrap();
        assert_packet_stores_are_equivalent(&store, &from_disk);
    }

    #[test]
    fn test_new_route_removes_packet_from_disk() {
        let tmp = TempDir::new().unwrap();
        let mut store = PacketStore::new(tmp.path().to_owned()).unwrap();

        let packets = [
            (TEST_IP1, vec![1, 2, 3, 4]),
            (TEST_IP1, vec![4, 5, 6, 7]),
            (TEST_IP2, vec![8, 9, 10, 11]),
            (TEST_IP1, vec![12, 13, 14, 15]),
        ];
        for (addr, body) in packets {
            store.store_packet(addr, body);
        }

        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let interface_map = FakeInterfaceMap::default();
        interface_map.insert(TEST_IP2, "dummy-interface".into());
        store.notify_new_route(&interface_map, &tx);

        // The packet was resent
        assert_eq!(rx.try_recv(), Ok(vec![8, 9, 10, 11]));

        // The packet is no longer present in the store
        assert_eq!(
            store
                .packets_by_destination
                .get(&TEST_IP2)
                .map(|d| d.len())
                .unwrap_or_default(),
            0
        );

        // Other packets are still there
        assert_eq!(store.packets_by_destination[&TEST_IP1].len(), 3);

        // Store from disk is consistent with existing store
        let from_disk = PacketStore::new(tmp.path().to_owned()).unwrap();
        assert_packet_stores_are_equivalent(&store, &from_disk);
    }
}
