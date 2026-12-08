use std::io::{self, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    print!("Digite o IP e a Porta (Ex.: 127.0.0.1:8080): ");
    io::stdout().flush()?;
    let mut addr = String::new();
    io::stdin().read_line(&mut addr)?;
    println!("{ addr }");
    // let addr = "127.0.0.1:8080";
    let mut stream = TcpStream::connect(addr)?;
    let mut resposta = String::new();

    println!("Mande uma mensagem para o servidor: ");
    io::stdin().read_line(&mut resposta)?;

    stream.write_all(resposta.as_bytes())?;
    println!("Mensagem enviada!");

    Ok(())
}
