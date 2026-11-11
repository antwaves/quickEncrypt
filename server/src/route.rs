use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use crate::request::Message;
use crate::user_store::UserStore;

// to-do : docs and proper error handling
pub async fn route_msg<'a>(
    msg: Message<'_>,
    user_store: &UserStore
) -> std::io::Result<()>{
    let message = format!("SEND\n{}\n{}\n\n", msg.user, msg.message);
    let user_socket = resolve_user(user_store, msg.user).await.unwrap();
    let mut stream : TcpStream = TcpStream::connect(user_socket).await?;

    stream.write_all(message.as_bytes()).await?;

    Ok(())
}


async fn resolve_user(user_store: &UserStore, username : &str) -> Option<String>{
    return user_store.get_user_socket(username);
}
