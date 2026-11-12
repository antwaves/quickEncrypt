use futures_util::future::Join;
use tokio::{io, signal, task::JoinSet, net::TcpListener};
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use futures_util::{SinkExt, StreamExt};

use server::stream;
use server::user_store;

// from oida.dev/rust-tokio-guide/getting-started/
#[tokio::main]
async fn main() -> io::Result<()> {
    let user_store = user_store::UserStore::new();
    let listener = TcpListener::bind("localhost:8001").await?;
    let mut tasks = JoinSet::new();

    loop {
        tokio::select! {
            Ok((stream, addr)) = listener.accept() => {
                tasks.spawn (async move {
                    let Ok(ws) = accept_async(stream).await else {
                        return;
                    };
                    let user_store_copy = user_store.clone();
                    let (mut sink, mut source) = ws.split();


                    // GET THIS WORKING
                    // https://websocket.org/guides/languages/rust/

                    let _ = stream::respond_to_stream(&mut socket, &user_store_copy, addr).await;
                });
            },
            _ = signal::ctrl_c() => {
                eprint!("shutting down, draining");
                break;
            }
        }
    }
    
    while tasks.join_next().await.is_some() {}
    Ok(())

        
}
