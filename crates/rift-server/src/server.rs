use std::io::{Read, Write};

use rift_transport::tcp::{TcpConfig, TcpConnection, TcpListener};

pub struct Server {
    listener: TcpListener,
}

impl Server {
    /// Initialize and bind the server.
    pub fn bind(config: &TcpConfig) -> std::io::Result<Self> {
        let listener = TcpListener::bind(config)?;

        Ok(Self { listener })
    }

    /// Start accepting incoming connections.
    pub fn run(&self) -> std::io::Result<()> {
        println!(
            "RIFT server listening on {:?}",
            self.listener.local_addresses()?
        );

        loop {
            let mut connection = self.listener.accept(0)?;

            if let Err(error) = Self::handle_connection(&mut connection) {
                eprintln!("Connection error: {error}");
            }
        }
    }

    /// Handle an individual client connection.
    fn handle_connection(connection: &mut TcpConnection) -> std::io::Result<()> {
        let mut buffer = [0u8; 4096];

        let bytes_read = connection.read(&mut buffer)?;

        if bytes_read == 0 {
            return Ok(());
        }

        println!(
            "Received request:\n{}",
            String::from_utf8_lossy(&buffer[..bytes_read])
        );

        let body = "Hello from RIFT!";

        let response = format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: text/plain\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            body.len(),
            body
        );

        connection.write_all(response.as_bytes())?;

        Ok(())
    }
}
