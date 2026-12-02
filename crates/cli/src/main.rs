use std::error::Error;

use libp2p::Multiaddr;
use p2psfis_node_core::{Node, NodeConfig, NodeEvent};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .try_init();

    let mut node = Node::new(NodeConfig::default())?;
    println!("Local PeerId: {}", node.peer_id());

    node.listen_on("/ip4/0.0.0.0/tcp/0".parse::<Multiaddr>()?)?;

    if let Some(address) = std::env::args().nth(1) {
        let remote: Multiaddr = address.parse()?;
        node.dial(remote)?;
        println!("Dialing {address}");
    }

    loop {
        match node.next_event().await {
            NodeEvent::NewListenAddr(address) => println!("Listening on {address}"),
            NodeEvent::Ping(event) => println!("{event:?}"),
            NodeEvent::ConnectionEstablished(peer_id) => println!("Connected to {peer_id}"),
            NodeEvent::ConnectionClosed(peer_id) => println!("Disconnected from {peer_id}"),
            NodeEvent::OutgoingConnectionError(peer_id, error) => {
                eprintln!("Connection to {peer_id:?} failed: {error}");
            }
        }
    }
}
