use protocol::get_connection_addr;

use std::io::{self, ErrorKind};
use std::net::TcpStream;
use std::println;

fn main() -> io::Result<()> {
    let bind_addr = get_connection_addr("Informe o IP e Porta do Servidor ")?;

    let mut socket = match TcpStream::connect(&bind_addr) {
        Ok(socket) => {
            println!("[CONECTADO]");
            socket
        }
        Err(error) => {
            return Err(if error.kind() == ErrorKind::ConnectionRefused {
                io::Error::new(error.kind(), "[FORA DO AR]")
            } else {
                error
            });
        }
    };

    protocol::star_receiver(&mut socket, "SERVIDOR")?;

    while let Some(message) = protocol::read_message()? {
        protocol::send_message(&mut socket, &message)?;
    }

    Ok(())
}
