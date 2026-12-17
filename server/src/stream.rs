use futures_util::{SinkExt, StreamExt};
use futures_util::stream::{SplitSink, SplitStream};
use std::str;
use tokio::io::{AsyncRead, AsyncWrite};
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
    T: AsyncRead + AsyncWrite + Unpin,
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
            let _ = route::route_msg(message_info, &user_store).await;
        }
        request::Action::RegisterUser(username) => {
            println!("USER INFO: {username:?}");
            let r = user_store.clone().register_user(username, producer_channel);

            match r {
                Ok(_) => {
                    let msg = format!("SERVER\nRegister successful! Hello {username}.\n\n");
                    if let Some(channel) = route::resolve_user(&user_store, username).await {
                        let _ = channel.send(msg).await;
                    }
    
                }
                Err(e) => println!("ERROR WHEN REGISTERING : {e}")
            }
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
    T: AsyncRead + AsyncWrite + Unpin,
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
                return Some(Err(e));
            }
        }
    }
    None
}

pub async fn send_server_hi<T>(
    sink: &mut SplitSink<WebSocketStream<T>, Message>
) -> Result<(), tokio_tungstenite::tungstenite::Error>
where 
    T: AsyncRead + AsyncWrite + Unpin,
{
    let server_hi = format!("SERVER\nYou are connected. Server says hello.\n\n");
    sink.send(Message::text(server_hi)).await
}