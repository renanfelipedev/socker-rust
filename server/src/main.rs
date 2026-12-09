use protocol;

use std::io;
use std::net::TcpListener;

fn main() -> io::Result<()> {
    let bind_addr = protocol::get_connection_addr("Informe o IP e Porta de Escuta")?;

    let socket = TcpListener::bind(&bind_addr)?;
    println!("Servidor rodando em: {}", bind_addr);
    println!("Aguardando conexão...");

    let (mut client_socket, client_addr) = socket.accept()?;
    println!("[CONECTADO] Endereço Cliente: {}", client_addr);

    protocol::star_receiver(&mut client_socket, "CLIENTE")?;

    while let Some(message) = protocol::read_message()? {
        protocol::send_message(&mut client_socket, &message)?;
    }

    Ok(())
}
