use std::{
    io::{self, Write},
    net::TcpStream,
    print, writeln,
};

pub const DEFAULT_ADDR: &str = "localhost:8080";

pub fn get_connection_addr(provided_prompt: &str) -> io::Result<String> {
    print!("{} (Endereço Padrão: {}) > ", provided_prompt, DEFAULT_ADDR);
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let addr = match input.trim() {
        "" => DEFAULT_ADDR.to_string(),
        value => value.to_string(),
    };

    Ok(addr)
}

pub fn read_message() -> io::Result<Option<String>> {
    print!("[VOCÊ] > ");
    io::stdout().flush()?;
    let mut message = String::new();
    io::stdin().read_line(&mut message)?;

    if message.trim().is_empty() || message.trim() == "sair" {
        print!("Você encerrou a conexão!");
        return Ok(None);
    }

    return Ok(Some(message));
}

pub fn send_message(stream: &mut TcpStream, message: &str) -> io::Result<()> {
    writeln!(stream, "{}", message)?;
    stream.flush()
}
