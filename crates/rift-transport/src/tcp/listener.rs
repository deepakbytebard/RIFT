use std::io::{Error, ErrorKind, Result};
use std::net::{SocketAddr, TcpListener as StdTcpListener, TcpStream};

use crate::tcp::{TcpConfig, TcpConnection};

pub struct TcpListener {
    listeners: Vec<StdTcpListener>,
}

impl TcpListener {
    /// Bind all addresses provided in the TCP configuration.
    pub fn bind(config: &TcpConfig) -> Result<Self> {
        let mut listeners = Vec::new();

        for address in config.addresses() {
            let listener = StdTcpListener::bind(address)?;
            listeners.push(listener);
        }

        Ok(Self { listeners })
    }

    /// Return the local addresses of all listening sockets.
    pub fn local_addresses(&self) -> Result<Vec<SocketAddr>> {
        self.listeners
            .iter()
            .map(|listener| listener.local_addr())
            .collect()
    }

    /// Accept an incoming connection from a specific listener.
    pub fn accept(&self, index: usize) -> Result<TcpConnection> {
        let listener = self
            .listeners
            .get(index)
            .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "Invalid listener index"))?;

        let (stream, _) = listener.accept()?;
        Ok(TcpConnection::new(stream))
    }

    /// Return the number of active listening sockets.
    pub fn len(&self) -> usize {
        self.listeners.len()
    }

    /// Check whether there are any listening sockets.
    pub fn is_empty(&self) -> bool {
        self.listeners.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpStream;

    #[test]
    fn should_bind_tcp_listener() {
        let config = TcpConfig::new(vec!["127.0.0.1:0"]).unwrap();

        let listener = TcpListener::bind(&config).unwrap();

        assert_eq!(listener.len(), 1);
        assert!(!listener.is_empty());
        assert_eq!(listener.local_addresses().unwrap().len(), 1);
    }

    #[test]
    fn should_bind_multiple_listeners() {
        let config = TcpConfig::new(vec!["127.0.0.1:0", "127.0.0.1:0"]).unwrap();

        let listener = TcpListener::bind(&config).unwrap();

        assert_eq!(listener.len(), 2);
    }

    #[test]
    fn should_reject_invalid_listener_index() {
        let config = TcpConfig::new(vec!["127.0.0.1:0"]).unwrap();

        let listener = TcpListener::bind(&config).unwrap();

        assert!(matches!(
            listener.accept(1),
            Err(err) if err.kind() == ErrorKind::InvalidInput
        ));
    }

    #[test]
    fn should_accept_tcp_connection() {
        let config = TcpConfig::new(vec!["127.0.0.1:0"]).unwrap();

        let listener = TcpListener::bind(&config).unwrap();

        let address = listener.local_addresses().unwrap()[0];

        let client = std::thread::spawn(move || {
            TcpStream::connect(address).unwrap();
        });

        let connection = listener.accept(0).unwrap();

        assert!(connection.peer_addr().is_ok());
        assert!(connection.local_addr().is_ok());

        client.join().unwrap();
    }

    #[test]
    fn should_support_bidirectional_communication() {
        let config = TcpConfig::new(vec!["127.0.0.1:0"]).unwrap();

        let listener = TcpListener::bind(&config).unwrap();

        let address = listener.local_addresses().unwrap()[0];

        // Client thread
        let client = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(address).unwrap();

            stream.write_all(b"Hello RIFT").unwrap();

            let mut buffer = [0u8; 12];

            stream.read_exact(&mut buffer).unwrap();

            assert_eq!(&buffer, b"Hello Client");
        });

        // Server accepts the connection
        let mut connection = listener.accept(0).unwrap();

        let mut buffer = [0u8; 10];

        connection.read_exact(&mut buffer).unwrap();

        assert_eq!(&buffer, b"Hello RIFT");

        connection.write_all(b"Hello Client").unwrap();

        client.join().unwrap();
    }
}
