use colored::Colorize;
use std::{
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
    print, println, thread, writeln,
};

pub const DEFAULT_ADDR: &str = "localhost:8080";

pub fn get_connection_addr(provided_prompt: &str) -> io::Result<String> {
    print!(
        "{} (Endereço Padrão: {}) > ",
        provided_prompt.bold(),
        DEFAULT_ADDR.cyan()
    );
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
    print!("{} > ", "[VOCÊ]".bold().cyan());
    io::stdout().flush()?;
    let mut message = String::new();
    io::stdin().read_line(&mut message)?;

    if message.trim().is_empty() || message.trim() == "sair" {
        println!("{}", "[VOCÊ ENCERROU A CONEXÃO]".bold().yellow());
        return Ok(None);
    }

    return Ok(Some(message.trim().to_string()));
}

pub fn send_message(stream: &mut TcpStream, message: &str) -> io::Result<()> {
    writeln!(stream, "{}", message)?;
    stream.flush()
}

pub fn star_receiver(stream: &mut TcpStream, peer_name: &str) -> io::Result<()> {
    const CLEAR_LINE: &str = "\r\x1b[2K";

    let reader_stream = stream.try_clone()?;
    let peer = peer_name.to_string();

    thread::spawn(move || {
        let mut reader = BufReader::new(reader_stream);
        let mut line = String::new();

        loop {
            line.clear();

            match reader.read_line(&mut line) {
                Ok(0) => {
                    println!("{CLEAR_LINE}{}", format!("[{peer} DESCONECTOU]").bold().red());
                    std::process::exit(0);
                }
                Ok(_) => {
                    print!(
                        "{CLEAR_LINE}{} > {}\n{} > ",
                        format!("[{peer}]").bold().green(),
                        line.trim(),
                        "[VOCÊ]".bold().cyan()
                    );
                    let _ = io::stdout().flush();
                }
                Err(_) => break,
            }
        }
    });

    Ok(())
}
