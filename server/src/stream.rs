use futures_util::StreamExt;
use futures_util::stream::SplitStream;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{self, WebSocketStream};

use crate::request;
use crate::route;
use crate::user_store;

/// takes a stream, reads it, and runs the necessary action based on the request
pub async fn respond_to_stream<'a> (
    ws: &mut tokio_tungstenite::WebSocketStream<TcpStream>,
    user_store: &user_store::UserStore,
    socket_addr: std::net::SocketAddr,
) -> std::io::Result<()> {
    let (mut _sink, mut source) = ws.split();
    let mut str_buf = String::new();

    let buffer = accept_sock_stream(&mut str_buf, &mut source).await;
    let buf_as_vec: &Vec<&str> = &(buffer.iter().map(|s| s.as_str()).collect());
    let a = request::get_action_from_request(buf_as_vec, &socket_addr);
    println!("BUFFER: {buffer:?}\nACTION: {a:?}");

    // match a {
    //     request::Action::SendMessageToUser(message_info) => {
    //         println!("MESSAGE INFO: {message_info:?}");
    //         let _ = route::route_msg(message_info, user_store).await;
    //     }
    //     request::Action::RegisterUser(user_info) => {
    //         println!("USER INFO: {user_info:?}");
    //         let _ = user_store.register_user(user_info);
    //     }
    //     _ => (),
    // }

    Ok(())
}

/// Takes a buffer string, consumes a socket stream and returns the buffer as a split vector
async fn accept_sock_stream<'a>(
    input_buf: &'_ mut String,
    source : &mut SplitStream<&mut WebSocketStream<tokio::net::TcpStream>>,
) -> Vec<String> {
    let mut out_buf = Vec::new();

    while let Some(Ok(msg)) = source.next().await {
        if let Message::Text(text) = msg {
            
            println!("{text:?}");
            
        }

        out_buf.push(input_buf.trim().to_string()); // is this slow? yes. I don't care
        input_buf.clear();
    }

    out_buf
}
