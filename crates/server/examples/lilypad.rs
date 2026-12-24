//! A Lilypad server on this computer, to try online play without the real one. Prints its address, for LILYPAD_SERVER, and runs
//! until its input ends. With the argument "old" it is one that cannot hide the addresses of guests. See scripts/online.sh.

use anyhow::{Result, bail};
use iroh_base::SecretKey;
use lilypad_server::{Config, Server};
use std::net::Ipv4Addr;
use tokio::io::AsyncReadExt;

/// Ports to try, for one that is free for both TCP and UDP. Windows hands them out in order and keeps whole blocks of either kind to
/// itself, so after the first they are spread.
fn ports() -> impl Iterator<Item = u16> {
    use std::hash::{BuildHasher, Hasher, RandomState};
    let spread = || 20_000 + (RandomState::new().build_hasher().finish() % 29_000) as u16;
    std::iter::once(0).chain(std::iter::repeat_with(spread)).take(40)
}

#[tokio::main]
async fn main() -> Result<()> {
    for port in ports() {
        if std::env::args().any(|a| a == "old") {
            let config =
                lilypad_server_old::Config::new((Ipv4Addr::LOCALHOST, port).into(), SecretKey::from_bytes(&[5; 32]));
            if let Ok(server) = lilypad_server_old::Server::start(config).await {
                println!("{}", server.address("127.0.0.1"));
                tokio::io::stdin().read_to_end(&mut Vec::new()).await?;
                server.shut_down().await;
                return Ok(());
            }
            continue;
        }
        let config = Config::new((Ipv4Addr::LOCALHOST, port).into(), SecretKey::from_bytes(&[5; 32]));
        if let Ok(server) = Server::start(config).await {
            println!("{}", server.address("127.0.0.1"));
            tokio::io::stdin().read_to_end(&mut Vec::new()).await?;
            server.shut_down().await;
            return Ok(());
        }
    }
    bail!("no port is free")
}
