use futures_util::{StreamExt, TryStreamExt};
use rtnetlink::constants::{RTMGRP_IPV4_ROUTE, RTMGRP_IPV6_ROUTE, RTMGRP_LINK};
use rtnetlink::packet_core::{NetlinkMessage, NetlinkPayload};
use rtnetlink::packet_route::link::{LinkAttribute, LinkFlags, LinkMessage};
use rtnetlink::packet_route::route::RouteAttribute;
use rtnetlink::packet_route::RouteNetlinkMessage;
use rtnetlink::sys::{AsyncSocket, SocketAddr};
use rtnetlink::{new_connection, Handle, RouteMessageBuilder};
use std::ffi::CStr;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::mpsc as std_mpsc;
use std::sync::Arc;
use tokio::sync::mpsc as tokio_mpsc;

/// A route-resolution request: the destination to resolve, and the channel on which to send back
/// the resolved interface name (or `None` when the destination is unreachable).
pub type RouteQuery = (IpAddr, std_mpsc::Sender<Option<Arc<str>>>);

/// A routing-related event received through the netlink multicast groups
pub enum NetlinkEvent {
    /// A new route was added to a routing table
    NewRoute,
    /// A link changed state
    LinkChanged { name: String, up: bool },
}

/// Spawns a dedicated OS thread that owns the application's single netlink connection.
///
/// The connection serves two purposes:
///
/// 1. It answers route-resolution requests sent through the returned query sender (the equivalent
///    of `ip route get <destination>`; used by [`crate::interface_map::SystemInterfaceMap`]).
/// 2. It subscribes to the route and link multicast groups and publishes the resulting
///    [`NetlinkEvent`]s on the returned receiver.
///
/// The thread runs its own single-threaded Tokio runtime so that netlink operations are
/// independent of the application's main runtime. This allows callers in either async or blocking
/// contexts to resolve routes by blocking on a reply channel: the resolution is always driven by
/// this thread, never by the caller's runtime.
pub fn spawn_netlink_worker() -> (
    tokio_mpsc::UnboundedSender<RouteQuery>,
    tokio_mpsc::UnboundedReceiver<NetlinkEvent>,
) {
    let (query_tx, mut query_rx) = tokio_mpsc::unbounded_channel::<RouteQuery>();
    let (event_tx, event_rx) = tokio_mpsc::unbounded_channel::<NetlinkEvent>();

    let spawned = std::thread::Builder::new()
        .name("netlink-worker".to_string())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    println!("WARN: failed to build netlink worker runtime: {e}");
                    return;
                }
            };

            runtime.block_on(async move {
                let (mut connection, handle, mut messages) = match new_connection() {
                    Ok(conn) => conn,
                    Err(e) => {
                        println!("WARN: failed to open netlink connection: {e}");
                        return;
                    }
                };

                // Subscribe to the multicast groups for route and link events
                let netlink_groups = RTMGRP_IPV4_ROUTE | RTMGRP_IPV6_ROUTE | RTMGRP_LINK;
                let addr = SocketAddr::new(0, netlink_groups);
                if let Err(e) = connection.socket_mut().socket_mut().bind(&addr) {
                    println!("WARN: failed to bind netlink socket: {e}");
                    return;
                }
                tokio::spawn(connection);

                // Publish multicast events
                tokio::spawn(async move {
                    while let Some((message, _addr)) = messages.next().await {
                        if let Some(event) = digest_message(message) {
                            // If the receiver is gone, an error is reported on its end
                            event_tx.send(event).ok();
                        }
                    }
                });

                // Answer route-resolution queries
                while let Some((destination, reply_tx)) = query_rx.recv().await {
                    let if_name = resolve_interface_name(&handle, destination).await;
                    // The requester may have already given up; ignore send failures.
                    reply_tx.send(if_name).ok();
                }
            });
        });

    if let Err(e) = spawned {
        println!("WARN: failed to spawn netlink worker thread: {e}");
    }

    (query_tx, event_rx)
}

/// Extracts a [`NetlinkEvent`] from a multicast netlink message, if it is of interest
fn digest_message(message: NetlinkMessage<RouteNetlinkMessage>) -> Option<NetlinkEvent> {
    match message.payload {
        NetlinkPayload::InnerMessage(RouteNetlinkMessage::NewRoute(_)) => {
            Some(NetlinkEvent::NewRoute)
        }
        NetlinkPayload::InnerMessage(RouteNetlinkMessage::NewLink(link)) => {
            digest_link_message(link)
        }
        _ => None,
    }
}

fn digest_link_message(link: LinkMessage) -> Option<NetlinkEvent> {
    let name = link.attributes.iter().find_map(|a| match a {
        LinkAttribute::IfName(name) => Some(name.clone()),
        _ => None,
    });

    let Some(name) = name else {
        println!("WARN: missing interface name in netlink link event");
        return None;
    };

    Some(NetlinkEvent::LinkChanged {
        name,
        up: link.header.flags.contains(LinkFlags::Up),
    })
}

/// Resolves the outgoing interface for `destination` using an `RTM_GETROUTE` request (the netlink
/// equivalent of `ip route get <destination>`). Returns `None` when the destination is unreachable
/// (the kernel answers such requests with an error, e.g. `ENETUNREACH`).
async fn resolve_interface_name(handle: &Handle, destination: IpAddr) -> Option<Arc<str>> {
    // Providing a destination makes this a single-route lookup (no NLM_F_DUMP), so the kernel
    // performs a FIB lookup and returns the one route that would be used for this destination.
    let route = match destination {
        IpAddr::V4(addr) => RouteMessageBuilder::<Ipv4Addr>::new()
            .destination_prefix(addr, 32)
            .build(),
        IpAddr::V6(addr) => RouteMessageBuilder::<Ipv6Addr>::new()
            .destination_prefix(addr, 128)
            .build(),
    };

    let mut routes = handle.route().get(route).execute();
    let route = match routes.try_next().await {
        Ok(Some(route)) => route,
        // No route was returned for this destination.
        Ok(None) => return None,
        // A netlink error (e.g. ENETUNREACH) means the destination is currently unreachable.
        Err(_) => return None,
    };

    let out_if_index = route.attributes.iter().find_map(|attr| match attr {
        RouteAttribute::Oif(index) => Some(*index),
        _ => None,
    })?;

    interface_name_from_index(out_if_index)
}

/// Looks up the interface name for a given interface index via `if_indextoname(3)`.
fn interface_name_from_index(index: u32) -> Option<Arc<str>> {
    let mut buffer = [0 as libc::c_char; libc::IF_NAMESIZE];
    // SAFETY: `buffer` is exactly `IF_NAMESIZE` bytes, the size `if_indextoname` requires.
    let result = unsafe { libc::if_indextoname(index, buffer.as_mut_ptr()) };
    if result.is_null() {
        return None;
    }

    // SAFETY: on success `if_indextoname` wrote a NUL-terminated string into `buffer`.
    let name = unsafe { CStr::from_ptr(buffer.as_ptr()) };
    name.to_str().ok().map(Arc::from)
}
