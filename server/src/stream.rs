use futures_util::StreamExt;
use futures_util::stream::SplitStream;
use tokio::io::{AsyncRead, AsyncWrite};
use std::str;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{self, WebSocketStream};

use crate::request;
use crate::route;
use crate::user_store;

/// takes a stream, reads it, and runs the necessary action based on the request
pub async fn action_from_stream<T>(
    source: &mut SplitStream<WebSocketStream<T>>,
    user_store: user_store::UserStore,
    producer_channel: &tokio::sync::mpsc::Sender<String>,
) -> Option<std::io::Result<()>> 
where 
    T : AsyncRead + AsyncWrite + Unpin,
{
    let buffer = match read_stream(source).await {
        Some(Ok(vec)) => vec,
        Some(Err(e)) => return Some(Err(std::io::Error::new(std::io::ErrorKind::InvalidData, e))),
        None => return None,
    };

    let buf_as_vec: &Vec<&str> = &(buffer.iter().map(|s| s.as_str()).collect());
    let a = request::get_action_from_request(buf_as_vec);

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

    Some(Ok(()))
}

/// Takes a buffer string, consumes a socket stream and returns the buffer as a split vector
async fn read_stream<T>(
    source: &mut SplitStream<WebSocketStream<T>>,
) -> Option<Result<Vec<String>, tokio_tungstenite::tungstenite::Error>> 
where 
    T : AsyncRead + AsyncWrite + Unpin,
{
    while let Some(result) = source.next().await {
        match result {
            Ok(Message::Text(text)) => {
                let lines = text.trim().lines().map(String::from).collect();
                println!("{lines:?}");
                return Some(Ok(lines));
            }
            Ok(Message::Close(_)) => {
                println!("closed!");
                return None;
            }
            Ok(_) => continue,
            Err(e) => {
                println!("Err  : {e:?}");
                return Some(Err(e));
            }
        }
    }
    None
}
