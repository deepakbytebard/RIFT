use std::io::{Error, ErrorKind, Result};
use std::net::{SocketAddr, ToSocketAddrs};

pub struct TcpConfig {
    addresses: Vec<SocketAddr>,
}

impl TcpConfig {
    pub fn new<I, A>(addresses: I) -> Result<Self>
    where
        I: IntoIterator<Item = A>,
        A: ToSocketAddrs,
    {
        let mut address: Vec<SocketAddr> = vec![];

        for addr in addresses {
            let resolved = addr.to_socket_addrs()?;
            address.extend(resolved);
        }

        if address.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "No valid socket address",
            ));
        }

        Ok(Self { addresses: address })
    }

    pub fn addresses(&self) -> &[SocketAddr] {
        &self.addresses
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_accept_socket_address() {
        let config = TcpConfig::new(vec!["127.0.0.1:8080"]).unwrap();

        assert!(!config.addresses().is_empty());
        assert_eq!(config.addresses()[0].port(), 8080);
    }

    #[test]
    fn should_accept_multiple_addresses() {
        let config = TcpConfig::new(vec!["127.0.0.1:8080", "127.0.0.1:8081"]).unwrap();

        assert_eq!(config.addresses().len(), 2);
    }

    #[test]
    fn should_reject_empty_addresses() {
        let config = TcpConfig::new(Vec::<SocketAddr>::new());

        assert!(config.is_err());
    }
}
