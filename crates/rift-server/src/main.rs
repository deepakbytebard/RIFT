mod server;

use rift_transport::tcp::TcpConfig;
use server::Server;

fn main() -> std::io::Result<()> {
    let config = TcpConfig::new(["127.0.0.1:8080"])?;

    let server = Server::bind(&config)?;

    server.run()
}
