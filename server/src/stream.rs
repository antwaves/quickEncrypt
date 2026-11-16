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
pub async fn respond_to_stream(
    source : &mut SplitStream<WebSocketStream<TcpStream>>,
    user_store: user_store::UserStore,
    producer_channel: &tokio::sync::mpsc::Sender<String>,
) -> std::io::Result<()> 
{
    let buffer = match read_stream(source).await {
        Ok(vec) => vec,
        Err(e) => return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
    };

    println!("{:?}", buffer);

    let buf_as_vec: &Vec<&str> = &(buffer.iter().map(|s| s.as_str()).collect());
    let a = request::get_action_from_request(buf_as_vec);

    println!("BUFFER: {buf_as_vec:?}\nACTION: {a:?}");

    match a {
        request::Action::SendMessageToUser(message_info) => {
            println!("MESSAGE INFO: {message_info:?}");
            let _ = route::route_msg(message_info, &user_store).await;
        }
        request::Action::RegisterUser(username) => {
            println!("USER INFO: {username:?}");
            let _ = user_store.register_user(username, producer_channel);
        }
        _ => (),
    }

    Ok(())
}

/// Takes a buffer string, consumes a socket stream and returns the buffer as a split vector
async fn read_stream(
    source: &mut SplitStream<WebSocketStream<tokio::net::TcpStream>>,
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
