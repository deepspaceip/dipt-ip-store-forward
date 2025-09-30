use anyhow::Context;
use futures_util::StreamExt;
use tokio::task::JoinHandle;

pub async fn spawn_tunnel(
    name: &str,
    tx: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
) -> anyhow::Result<JoinHandle<anyhow::Result<()>>> {
    let mut config = tun::Configuration::default();
    config.tun_name(name).up();
    config.platform_config(|config| {
        config.ensure_root_privileges(true);
    });

    let tun_name = name.to_string();
    let tun = tun::create_as_async(&config).context("failed to create tun")?;
    let mut framed = tun.into_framed();
    Ok(tokio::spawn(async move {
        println!("Tunnel activated: {tun_name}");
        while let Some(packet) = framed.next().await {
            tx.send(packet?).context("forwarder crashed")?;
        }

        Ok(())
    }))
}
