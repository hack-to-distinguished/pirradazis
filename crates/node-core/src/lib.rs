mod identity;

use std::{error::Error, path::PathBuf};

use futures::StreamExt;
use libp2p::{
    Multiaddr, PeerId, Swarm, noise, ping,
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux,
};

pub use identity::Identity;

/// Configuration for a local p2pSFIS node.
#[derive(Debug, Clone)]
pub struct NodeConfig {
    /// Location of the node's persistent libp2p private identity key.
    pub identity_path: PathBuf,
}

impl Default for NodeConfig {
    fn default() -> Self {
        Self {
            identity_path: PathBuf::from(".p2psfis/identity.key"),
        }
    }
}

#[derive(NetworkBehaviour)]
struct Behaviour {
    ping: ping::Behaviour,
}

/// Events surfaced by node-core without exposing its internal behaviour type.
#[derive(Debug)]
pub enum NodeEvent {
    NewListenAddr(Multiaddr),
    Ping(ping::Event),
    ConnectionEstablished(PeerId),
    ConnectionClosed(PeerId),
    OutgoingConnectionError(Option<PeerId>, String),
}

pub struct Node {
    identity: Identity,
    swarm: Swarm<Behaviour>,
}

impl Node {
    /// Load the existing identity at `config.identity_path`, or create it once.
    pub fn new(config: NodeConfig) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let identity = Identity::load_or_create(&config.identity_path)?;

        let swarm = libp2p::SwarmBuilder::with_existing_identity(identity.keypair().clone())
            .with_tokio()
            .with_tcp(
                tcp::Config::default(),
                noise::Config::new,
                yamux::Config::default,
            )?
            .with_behaviour(|_| Behaviour {
                ping: ping::Behaviour::default(),
            })?
            .build();

        Ok(Self { identity, swarm })
    }

    /// Stable identity for this node, derived from its persistent keypair.
    pub fn peer_id(&self) -> PeerId {
        self.identity.peer_id()
    }

    pub fn listen_on(&mut self, address: Multiaddr) -> Result<(), Box<dyn Error + Send + Sync>> {
        self.swarm.listen_on(address)?;
        Ok(())
    }

    pub fn dial(&mut self, address: Multiaddr) -> Result<(), libp2p::swarm::DialError> {
        self.swarm.dial(address)
    }

    /// Wait for the next event relevant to the current node skeleton.
    pub async fn next_event(&mut self) -> NodeEvent {
        loop {
            match self.swarm.select_next_some().await {
                SwarmEvent::NewListenAddr { address, .. } => {
                    return NodeEvent::NewListenAddr(address);
                }
                SwarmEvent::Behaviour(BehaviourEvent::Ping(event)) => {
                    return NodeEvent::Ping(event);
                }
                SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                    return NodeEvent::ConnectionEstablished(peer_id);
                }
                SwarmEvent::ConnectionClosed { peer_id, .. } => {
                    return NodeEvent::ConnectionClosed(peer_id);
                }
                SwarmEvent::OutgoingConnectionError { peer_id, error, .. } => {
                    return NodeEvent::OutgoingConnectionError(peer_id, error.to_string());
                }
                _ => {}
            }
        }
    }
}
