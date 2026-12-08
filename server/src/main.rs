use std::io::{self, BufRead, BufReader};
use std::net::TcpListener;

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("Servidor rodando em: 127.0.0.1:8080");

    let (stream, addr) = listener.accept()?;
    println!("Cliente conectado: {}", addr);

    let mut reader = BufReader::new(stream);
    let mut mensagem = String::new();
    reader.read_line(&mut mensagem)?;

    println!("Mensagem recebida: {}", mensagem.trim());

    Ok(())
}
