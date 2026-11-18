// use tokio::io::AsyncWriteExt;
// use tokio::net::TcpStream;

// use tokio_tungstenite::tungstenite;

// use futures_util::{SinkExt, stream::SplitSink}

use std::sync::Arc;

use crate::request::Message;
use crate::user_store::UserStore;

// to-do : docs and proper error handling and user sender validation
pub async fn route_msg<'a>(msg: Message<'_>, user_store: &UserStore) -> std::io::Result<()> {
    let message = format!("SEND\n{}\n{}\nFROM\n{}\n", msg.recv_user, msg.message, msg.send_user);
    let channel = match resolve_user(user_store, msg.recv_user).await {
        Some(channel) => {
            println!("Sent {message}");
            let _ = channel.send(message).await;
        }
        None => todo!(),
    };

    Ok(())
}

async fn resolve_user<'a>(
    user_store: &UserStore,
    username: &str,
) -> Option<Arc<tokio::sync::mpsc::Sender<String>>> {
    user_store.get_user_channel(username).await
}
