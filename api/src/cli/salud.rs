//! Chequeo del contenedor del servidor. Solo necesita el puerto local.
use std::{net::SocketAddr, process::ExitCode, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
    time::timeout,
};

async fn comprobar(puerto: u16) -> std::io::Result<bool> {
    let mut socket = TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, puerto)).await?;
    let peticion = format!(
        "GET /api/v2/salud HTTP/1.1\r\nHost: 127.0.0.1:{puerto}\r\nConnection: close\r\n\r\n"
    );
    socket.write_all(peticion.as_bytes()).await?;
    let mut linea = String::new();
    BufReader::new(socket.take(1024))
        .read_line(&mut linea)
        .await?;
    let mut partes = linea.split_ascii_whitespace();
    Ok(linea.ends_with("\r\n")
        && matches!(partes.next(), Some("HTTP/1.0" | "HTTP/1.1"))
        && partes.next() == Some("200"))
}

pub async fn ejecutar() -> ExitCode {
    let puerto = match std::env::var("API_ADDR") {
        Ok(valor) => match valor.parse::<SocketAddr>() {
            Ok(dir) => dir.port(),
            Err(_) => return ExitCode::FAILURE,
        },
        Err(std::env::VarError::NotPresent) => 8080,
        Err(_) => return ExitCode::FAILURE,
    };
    match timeout(Duration::from_secs(3), comprobar(puerto)).await {
        Ok(Ok(true)) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
