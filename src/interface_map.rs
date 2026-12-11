use crate::netlink::RouteQuery;
use parking_lot::Mutex;
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::mpsc as std_mpsc;
use std::sync::Arc;
use tokio::sync::mpsc as tokio_mpsc;

/// A map from destination ip addresses to network interface names
///
/// The mapping is such that, when a packet is sent to `destination`, the returned interface name
/// corresponds to the interface through which the packet will be routed
pub trait InterfaceMap {
    fn get_interface_name(&self, destination: IpAddr) -> Option<Arc<str>>;
    fn purge_cache(&self);
}

/// An `InterfaceMap` in which the entries are automatically populated by the system
pub struct SystemInterfaceMap {
    interfaces_by_destination: Mutex<HashMap<IpAddr, Arc<str>>>,
    /// Route resolution is delegated to the netlink worker (see
    /// [`crate::netlink::spawn_netlink_worker`]) and requests are sent through this sender.
    route_resolution_query_tx: tokio_mpsc::UnboundedSender<RouteQuery>,
}

impl SystemInterfaceMap {
    pub fn new(query_tx: tokio_mpsc::UnboundedSender<RouteQuery>) -> Self {
        Self {
            interfaces_by_destination: Mutex::new(HashMap::new()),
            route_resolution_query_tx: query_tx,
        }
    }

    /// Asks the netlink worker to resolve the outgoing interface for `destination` and blocks
    /// until it answers. Returns `None` if the destination is unreachable or the worker is
    /// unavailable.
    fn resolve(&self, destination: IpAddr) -> Option<Arc<str>> {
        let (reply_tx, reply_rx) = std_mpsc::channel();
        // If the worker thread is gone, treat the destination as unreachable.
        self.route_resolution_query_tx
            .send((destination, reply_tx))
            .ok()?;
        reply_rx.recv().ok().flatten()
    }
}

impl InterfaceMap for SystemInterfaceMap {
    fn get_interface_name(&self, destination: IpAddr) -> Option<Arc<str>> {
        match self.interfaces_by_destination.lock().entry(destination) {
            Entry::Occupied(e) => Some(e.get().clone()),
            Entry::Vacant(e) => {
                let name = self.resolve(destination)?;
                e.insert(name.clone());
                Some(name)
            }
        }
    }

    fn purge_cache(&self) {
        self.interfaces_by_destination.lock().clear();
    }
}
