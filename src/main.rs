use std::{
    error::Error,
    fs,
    path::Path,
};

use futures::prelude::*;
use libp2p::{
    identity::Keypair,
    noise,
    ping,
    swarm::SwarmEvent,
    tcp,
    yamux,
    Multiaddr,
};
use tracing_subscriber::EnvFilter;

fn load_or_create_identity(path: &Path) -> Result<Keypair, Box<dyn Error>> {
    if path.exists() {
        // Load existing priv key
        let encoded_key = fs::read(path)?;
        let keypair = Keypair::from_protobuf_encoding(&encoded_key)?;

        println!("Loaded existing identity.");
        Ok(keypair)
    } else {
        let keypair = Keypair::generate_ed25519();
        let encoded_key = keypair.to_protobuf_encoding()?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Save private key
        fs::write(path, encoded_key)?; // TODO: find better storage method for production
        println!("generated and saved a new identity.");

        Ok(keypair)
    }
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .try_init();

    let identity_path = std::path::Path::new(".p2psfis/identity.key");
    let keypair = load_or_create_identity(identity_path)?;
    let peer_id = keypair.public().to_peer_id();
    println!("Local PeerId: {peer_id}");

    let mut swarm = libp2p::SwarmBuilder::with_existing_identity(keypair)
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_behaviour(|_| ping::Behaviour::default())?
        .build();

    // Tell the swarm to listen on all interfaces and a random, OS-assigned port.
    swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;

    // Dial the peer identified by the multi-address given as the second command-line argument, if any.
    if let Some(addr) = std::env::args().nth(1) {
        let remote: Multiaddr = addr.parse()?;
        swarm.dial(remote)?;
        println!("Dialed {addr}")
    }

    loop {
        match swarm.select_next_some().await {
            SwarmEvent::NewListenAddr { address, .. } => println!("Listening on {address:?}"),
            SwarmEvent::Behaviour(event) => println!("{event:?}"),
            _ => {}
        }
    }
}
