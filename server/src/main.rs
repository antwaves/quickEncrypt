use futures_util::SinkExt;
use futures_util::StreamExt;
use tokio::{io, net::TcpListener, signal, task::JoinSet};
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;


use server::stream;
use server::user_store;


// from oida.dev/rust-tokio-guide/getting-started/
#[tokio::main]
async fn main() -> io::Result<()> {
    let user_store = user_store::UserStore::new();
    let listener = TcpListener::bind("localhost:8001").await?;
    let mut tasks = JoinSet::new();
    //let mut sender_tasks = JoinSet::new();

    loop {

        tokio::select! {
            Ok((stream, _)) = listener.accept() => {
                let user_store_copy = user_store.clone();

                tasks.spawn (async move {
                    println!("new!");
                    let (mut producer, mut consumer) = tokio::sync::mpsc::channel(5);

                    let Ok(ws) = accept_async(stream).await else {
                        println!("Failed to upgrade!");
                        return Err(std::io::Error::new(std::io::ErrorKind::ConnectionAborted, "Handshake failed"));
                    };
                    let (mut sink, mut source) = ws.split();

                    // sender_tasks.spawn(async move {
                    //     loop {
                    //         tokio::select! {
                    //             Some(recv) = consumer.recv() => {
                    //                 sink.send(Message::text(recv)).await;
                    //             }
                    //             _ = signal::ctrl_c() => {
                    //                 eprint!("shutting down, draining");
                    //                 break;
                    //             }
                    //         }
                    //     }
                        
                    //     Ok(())
                    // });

                    loop {
                        if let Some(Err(e)) = stream::respond_to_stream(&mut source, user_store_copy.clone(), &producer).await {
                            println!("AA {e:?}");
                            break
                        }
                    }
                    println!("New!");

                    return Ok(())
                    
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
