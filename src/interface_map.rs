use parking_lot::Mutex;
use regex_lite::Regex;
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::net::IpAddr;
use std::process::Command;
use std::sync::{Arc, LazyLock};

/// A map from destination ip addresses to network interface names
///
/// The mapping is such that, when a packet is sent to `destination`, the returned interface name
/// corresponds to the interface through which the packet will be routed
pub trait InterfaceMap {
    fn get_interface_name(&self, destination: IpAddr) -> Option<Arc<str>>;
    fn purge_cache(&self);
}

/// An `InterfaceMap` in which the entries are automatically populated by the system
#[derive(Default)]
pub struct SystemInterfaceMap {
    interfaces_by_destination: Mutex<HashMap<IpAddr, Arc<str>>>,
}

impl InterfaceMap for SystemInterfaceMap {
    fn get_interface_name(&self, destination: IpAddr) -> Option<Arc<str>> {
        match self.interfaces_by_destination.lock().entry(destination) {
            Entry::Occupied(e) => Some(e.get().clone()),
            Entry::Vacant(e) => {
                let name = get_if_name(destination)?;
                e.insert(name.clone());
                Some(name)
            }
        }
    }

    fn purge_cache(&self) {
        self.interfaces_by_destination.lock().clear();
    }
}

static IF_NAME_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r".*dev (\w+).*").unwrap());

/// Returns the name of the interface through which the destination can be reached, or `None` if the
/// network is unreachable
fn get_if_name(destination: IpAddr) -> Option<Arc<str>> {
    let cmd = match destination {
        IpAddr::V4(_) => Command::new("ip")
            .arg("-o")
            .arg("route")
            .arg("get")
            .arg(destination.to_string())
            .output(),
        IpAddr::V6(_) => Command::new("ip")
            .arg("-6")
            .arg("-o")
            .arg("route")
            .arg("get")
            .arg(destination.to_string())
            .output(),
    };

    let output = cmd.expect("failed to run `ip` command");
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        if error.contains("Network is unreachable") {
            return None;
        }

        println!("WARN: `ip route get` failed.");
        println!("stdout: {}", String::from_utf8_lossy(&output.stdout));
        println!("stderr: {}", String::from_utf8_lossy(&output.stderr));
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    match IF_NAME_REGEX.captures(&stdout) {
        None => {
            println!("WARN: `ip route get` output did not match regex.");
            println!("stdout: {stdout}");
            None
        }
        Some(captures) => {
            let if_name = captures
                .get(1)
                .expect("the match is guaranteed to contain 2 captures");
            Some(if_name.as_str().to_string().into_boxed_str().into())
        }
    }
}
