use std::sync::Arc;

use crate::request::Message;
use crate::user_store::UserStore;

// to-do : docs and proper error handling and user sender validation
pub async fn route_msg(msg: Message<'_>, user_store: &UserStore) -> std::io::Result<()> {
    let message = format!(
        "SEND\n{}\nFROM\n{}\n{}\n\n",
        msg.recv_user, msg.send_user, msg.message
    );

    match resolve_user(user_store, msg.recv_user).await {
        Some(channel) => {
            let _ = channel.send(message).await;
        }
        None => {
            println!("Send failed!");
            let message = format!("SERVER\nSend to {} failed.\n\n", msg.recv_user);
            if let Some(c) = resolve_user(user_store, msg.send_user).await {
                let _ = c.send(message).await;
                
            }
        }
    };

    Ok(())
}

pub async fn resolve_user(
    user_store: &UserStore,
    username: &str,
) -> Option<Arc<tokio::sync::mpsc::Sender<String>>> {
    user_store.get_user_channel(username).await
}
