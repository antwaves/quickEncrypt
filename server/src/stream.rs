use futures_util::StreamExt;
use futures_util::stream::SplitStream;
use std::str;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{self, WebSocketStream};

use crate::request;
use crate::route;
use crate::user_store;

/// takes a stream, reads it, and runs the necessary action based on the request
pub async fn respond_to_stream<'a>(
    ws: &mut tokio_tungstenite::WebSocketStream<TcpStream>,
    user_store: &user_store::UserStore,
    socket_addr: std::net::SocketAddr,
) -> std::io::Result<()> {
    let (mut _sink, mut source) = ws.split();

    let buffer = match read_stream(&mut source).await {
        Ok(vec) => vec,
        Err(e) => return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
    };

    println!("{:?}", buffer);
    let buf_as_vec: &Vec<&str> = &(buffer.iter().map(|s| s.as_str()).collect());
    let a = request::get_action_from_request(buf_as_vec, &socket_addr);
    println!("BUFFER: {buf_as_vec:?}\nACTION: {a:?}");

    match a {
        request::Action::SendMessageToUser(message_info) => {
            println!("MESSAGE INFO: {message_info:?}");
            let _ = route::route_msg(message_info, user_store).await;
        }
        request::Action::RegisterUser(user_info) => {
            println!("USER INFO: {user_info:?}");
            let _ = user_store.register_user(user_info);
        }
        _ => (),
    }

    Ok(())
}

/// Takes a buffer string, consumes a socket stream and returns the buffer as a split vector
async fn read_stream(
    source: &mut SplitStream<&mut WebSocketStream<tokio::net::TcpStream>>,
) -> Result<Vec<String>, std::str::Utf8Error> {
    let mut out_buf = Vec::new();

    while let Some(Ok(msg)) = source.next().await {
        if let Message::Text(text) = msg {
            let raw_text = str::from_utf8(text.as_bytes())?;
            out_buf.extend(raw_text.trim().lines().map(String::from))
        }
    }

    Ok(out_buf)
}
