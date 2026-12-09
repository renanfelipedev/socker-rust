use colored::Colorize;
use protocol;

use std::io;
use std::net::TcpListener;

fn main() -> io::Result<()> {
    let bind_addr = protocol::get_connection_addr("Informe o IP e Porta de Escuta")?;

    let socket = TcpListener::bind(&bind_addr)?;
    println!(
        "{}: {}",
        "Servidor rodando em".bold().green(),
        bind_addr.bold().cyan()
    );
    println!("{}", "Aguardando conexão...".bold().yellow());

    let (mut client_socket, client_addr) = socket.accept()?;
    println!(
        "{} - (Endereço: {})",
        "[CLIENTE CONECTADO]".bold().green(),
        client_addr.to_string().bold().cyan()
    );

    protocol::star_receiver(&mut client_socket, "CLIENTE")?;

    while let Some(message) = protocol::read_message()? {
        protocol::send_message(&mut client_socket, &message)?;
    }

    Ok(())
}
