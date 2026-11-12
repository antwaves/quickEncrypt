use tokio::{io, signal, task::JoinSet, net::TcpListener};
use tokio_tungstenite::accept_async;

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
                let user_store_copy = user_store.clone();
                tasks.spawn (async move {
                    let Ok(mut ws) = accept_async(stream).await else {
                        return Err(std::io::Error::new(std::io::ErrorKind::ConnectionAborted, "Handshake failed "));
                    };

                    let result = stream::respond_to_stream(&mut ws, &user_store_copy, addr).await;
                    result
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
