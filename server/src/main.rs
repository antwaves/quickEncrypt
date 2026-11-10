use tokio::{
    io::{self, AsyncBufReadExt, BufReader},
    net::TcpListener,
};
use server::request::{get_action_from_request};


// from oida.dev/rust-tokio-guide/getting-started/
#[tokio::main]
async fn main() -> io::Result<()> {
    let listener = TcpListener::bind("localhost:8001").await?; 

    loop {
        let (mut socket, addr) = listener.accept().await?; 
        println!("New connection at {}", addr);

        // to-do - make this use websockets, dont open a new
        // connection every single time
        tokio::spawn(async move { 
            let (mut reader, mut _writer) = socket.split();
            let buffer = accept_sock_stream(&mut reader).await;
            println!("{buffer:?}");

            let a = get_action_from_request(&buffer);
            match a {
                _ => ()
            }

        });
    }
}

/// Consumes a socket stream and returns the buffer
async fn accept_sock_stream(reader : &mut tokio::net::tcp::ReadHalf<'_>) -> Vec<String> {
    let mut buf = String::new();
    let mut final_buffer = Vec::new();
    let mut reader = BufReader::new(reader); 

    while let Ok(b_read) = reader.read_line(&mut buf).await {
        if buf.trim() == "" || b_read == 0 { 
            break;
        }

        final_buffer.push(buf.trim().to_string()); // is this slow? yes. I don't care
        buf.clear();
    }

    final_buffer
}