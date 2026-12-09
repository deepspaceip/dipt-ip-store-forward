mod forwarder;
mod interface_map;
mod netlink;
mod packet_store;
mod raw_socket;
mod tunnel;

use crate::forwarder::spawn_forwarder;
use crate::packet_store::PacketStore;
use crate::tunnel::spawn_tunnel;
use anyhow::{anyhow, Context};
use futures_util::stream::FuturesUnordered;
use futures_util::StreamExt;
use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{ready, Poll};
use tokio::task::JoinHandle;

static STORED_PACKETS_DIR: &str = "stored-packets";

struct TaskResult {
    name: String,
    result: anyhow::Result<()>,
}

struct Task {
    name: String,
    handle: JoinHandle<anyhow::Result<()>>,
}

impl Future for Task {
    type Output = TaskResult;

    fn poll(mut self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> Poll<Self::Output> {
        let handle = pin!(&mut self.handle);
        let output = ready!(handle.poll(cx));
        Poll::Ready(TaskResult {
            name: self.name.clone(),
            result: output.context("tokio task crashed").and_then(|r| r),
        })
    }
}

fn main() -> anyhow::Result<()> {
    let tun_names = std::env::args()
        .nth(1)
        .ok_or(anyhow!("no argument provided (expected tunnel name)"))?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(run(tun_names))
}

async fn run(tun_name: String) -> anyhow::Result<()> {
    let (packet_tx, packet_rx) = tokio::sync::mpsc::unbounded_channel();

    let mut tasks = FuturesUnordered::new();

    // Spawn a tunnel for the provided name
    let handle = spawn_tunnel(&tun_name, packet_tx.clone()).await?;
    tasks.push(Task {
        name: format!("tunnel: {tun_name}"),
        handle,
    });

    let packet_store = PacketStore::new(STORED_PACKETS_DIR.into())?;

    // Spawn the forwarder
    let forwarder_handle = spawn_forwarder(packet_store, packet_tx, packet_rx);
    tasks.push(Task {
        name: "packet forwarder".to_string(),
        handle: forwarder_handle,
    });

    // Report task completion / failure
    while let Some(result) = tasks.next().await {
        match result.result {
            Ok(_) => println!("Task {} completed successfully", result.name),
            Err(e) => println!("Task {} failed: {e:?}", result.name),
        }
    }

    Ok(())
}
