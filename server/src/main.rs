use std::path::Path;

use futures_util::{SinkExt, StreamExt};
use tokio::{io, net::TcpListener, signal, task::JoinSet};
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;

use server::stream;
use server::user_store;

use crypto_handler::connector_config;

#[tokio::main]
async fn main() -> io::Result<()> {
    let user_store = user_store::UserStore::new();
    let listener = TcpListener::bind("localhost:8001").await?;
    let mut tasks = JoinSet::new();

    let config = connector_config::get_server_config(
        Path::new("server_certs/server_pub.pem"),
        Path::new("server_certs/server_priv.pem"),
    )
    .unwrap();
    let acceptor = TlsAcceptor::from(config);

    loop {
        tokio::select! {
            Ok((stream, _)) = listener.accept() => {
                let acceptor = acceptor.clone();
                let user_store_copy = user_store.clone();

                tasks.spawn (async move {
                    println!("new!");

                    let tls_stream = match acceptor.accept(stream).await {
                        Ok(tls_stream) => tls_stream,
                        Err(e) => {
                            panic!("failed to connect to tls stream: {e}!")
                        }
                    };

                    let (producer, mut consumer) = tokio::sync::mpsc::channel(5);
                    let Ok(ws) = accept_async(tls_stream).await else {
                        println!("failed to upgrade!");
                        return Err(std::io::Error::new(std::io::ErrorKind::ConnectionAborted, "tls handshake failed"));
                    };
                    let (mut sink, mut source) = ws.split();
                    let _ = stream::send_server_hi(&mut sink).await;

                    loop {
                        tokio::select! {
                            Some(item) = stream::action_from_stream(&mut source, user_store_copy.clone(), &producer) => {
                                if let Err(e) = item {
                                    println!("Error : {e}");
                                    break;
                                }
                            },

                            Some(item) = consumer.recv() => {
                                println!("ITEM:: {item:?}");
                                let _res = sink.send(Message::text(item)).await;
                            }


                            _ = signal::ctrl_c() => {
                                eprintln!("shutting down, draining");
                                break;
                            }
                        }
                    }
                    Ok(())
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
