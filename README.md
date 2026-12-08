# Chat em Rust (Socket TCP)

Projeto de chat em Rust construído com **Cargo Workspace** e biblioteca padrão (`std::net`), com o objetivo de evoluir de uma conexão TCP simples até um sistema multiusuário e multisala.

## Estrutura do Workspace

```text
chat/
├── Cargo.toml      # Configuração do workspace
├── protocol/       # Biblioteca compartilhada para tipos e protocolo de mensagens
├── server/         # Executável do servidor TCP
└── client/         # Executável do cliente TCP
```

* **`server`**: Abre um socket TCP (`TcpListener`) em `127.0.0.1:8080`, aceita conexões e lê mensagens enviadas pelo cliente.
* **`client`**: Conecta-se ao servidor (`TcpStream`) no IP e porta informados pelo usuário e envia mensagens via terminal.
* **`protocol`**: Crate de biblioteca reservado para compartilhar estruturas de mensagens e comandos entre cliente e servidor.

## Pré-requisitos

* [Rust e Cargo](https://www.rust-lang.org/tools/install) instalados.

## Como executar

Como o servidor e o cliente são executáveis separados dentro do mesmo workspace, rode cada um em um terminal diferente a partir da raiz do projeto:

### 1. Iniciar o servidor
No primeiro terminal:

```bash
cargo run -p server
```

Saída esperada:
```text
Servidor rodando em: 127.0.0.1:8080
```

### 2. Iniciar o cliente
No segundo terminal:

```bash
cargo run -p client
```

Em seguida, informe o endereço do servidor (por exemplo, `127.0.0.1:8080`) e digite a mensagem que deseja enviar.

## Comandos úteis do workspace

```bash
# Verificar compilação de todos os crates
cargo check --workspace

# Compilar todo o workspace
cargo build --workspace

# Executar os testes
cargo test --workspace
```
