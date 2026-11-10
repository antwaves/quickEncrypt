use std::io::ErrorKind::OutOfMemory;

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
            let _ = respond_to_stream(&mut reader).await;
        }); 
    }
}

async fn respond_to_stream<'a>(reader : &mut tokio::net::tcp::ReadHalf<'a>) -> std::io::Result<()>  {
    let mut str_buf = String::new();
    
    let buffer = accept_sock_stream(&mut str_buf, reader).await;
    println!("{buffer:?}");

    let a = get_action_from_request(
        &buffer
            .iter()
            .map(|s| s.as_str())
            .collect()
    );

    match a {
        _ => ()
    }

    Ok(())
}


/// Takes a buffer string, consumes a socket stream and returns the buffer as a split vector
async fn accept_sock_stream<'a>(input_buf : &'_ mut String, reader :  &mut tokio::net::tcp::ReadHalf<'a>) -> Vec<String> {
    let mut reader = BufReader::new(reader); 
    let mut out_buf = Vec::new();


    while let Ok(b_read) = reader.read_line(input_buf).await {
        if input_buf.trim().is_empty() || b_read == 0 { 
            break;
        }

        out_buf.push(input_buf.trim().to_string()); // is this slow? yes. I don't care
        input_buf.clear();
    }

    out_buf
}
