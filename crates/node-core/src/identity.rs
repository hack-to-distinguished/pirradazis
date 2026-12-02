use std::{
    error::Error,
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::Path,
};

use libp2p::{PeerId, identity::Keypair};

/// Owns a node's persistent libp2p keypair.
///
/// The key file contains private key material. Do not commit it, upload it,
/// or share it with another node.
pub struct Identity {
    keypair: Keypair,
    peer_id: PeerId,
}

impl Identity {
    pub fn load_or_create(path: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let keypair = match fs::read(path) {
            Ok(encoded) => Keypair::from_protobuf_encoding(&encoded)?,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let keypair = Keypair::generate_ed25519();
                let encoded = keypair.to_protobuf_encoding()?;

                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }

                // create_new avoids overwriting an identity if two processes
                // start simultaneously. If another process wins, load its key.
                match create_private_key_file(path, &encoded) {
                    Ok(()) => keypair,
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                        let existing = fs::read(path)?;
                        Keypair::from_protobuf_encoding(&existing)?
                    }
                    Err(error) => return Err(error.into()),
                }
            }
            Err(error) => return Err(error.into()),
        };

        let peer_id = keypair.public().to_peer_id();
        Ok(Self { keypair, peer_id })
    }

    pub fn peer_id(&self) -> PeerId {
        self.peer_id
    }

    pub(crate) fn keypair(&self) -> &Keypair {
        &self.keypair
    }
}

#[cfg(unix)]
fn create_private_key_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(unix))]
fn create_private_key_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
