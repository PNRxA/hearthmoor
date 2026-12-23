//! A Lilypad server on this computer, to try online play without the real one. Prints its address, for LILYPAD_SERVER, and runs
//! until its input ends. See scripts/online.sh.

use anyhow::{Result, bail};
use iroh_base::SecretKey;
use lilypad_server::{Config, Server};
use tokio::io::AsyncReadExt;

#[tokio::main]
async fn main() -> Result<()> {
    // The port has to be free for both TCP and UDP, which may take a few attempts.
    for _ in 0..20 {
        let config = Config::new("127.0.0.1:0".parse()?, SecretKey::from_bytes(&[5; 32]));
        if let Ok(server) = Server::start(config).await {
            println!("{}", server.address("127.0.0.1"));
            tokio::io::stdin().read_to_end(&mut Vec::new()).await?;
            server.shut_down().await;
            return Ok(());
        }
    }
    bail!("no port is free")
}
