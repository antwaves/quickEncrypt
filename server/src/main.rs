use futures_util::{SinkExt, StreamExt};
use tokio::{io, net::TcpListener, signal, task::JoinSet};
use tokio_tungstenite::{accept_async};
use tokio_tungstenite::tungstenite::Message;
use tokio_rustls::TlsAcceptor;


use server::user_store;
use server::stream;

use crypto_handler::connector_config;

// from oida.dev/rust-tokio-guide/getting-started/
#[tokio::main]
async fn main() -> io::Result<()> {
    let user_store = user_store::UserStore::new();
    let listener = TcpListener::bind("localhost:8001").await?;
    let mut tasks = JoinSet::new();

    let config = connector_config::create_server_config("whatever").unwrap();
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
                            println!("Failed to connect to tls stream with error: {e}!");
                            panic!("AAAAAAA")
                        }
                    };

                    println!("new tls!");
                    let (producer, mut consumer) = tokio::sync::mpsc::channel(5);
                    let Ok(ws) = accept_async(tls_stream).await else {
                        println!("Failed to upgrade!");
                        return Err(std::io::Error::new(std::io::ErrorKind::ConnectionAborted, "Handshake failed"));
                    };
                    let (mut sink, mut source) = ws.split();

                    loop {
                        tokio::select! {
                            Some(Ok(_)) = stream::action_from_stream(&mut source, user_store_copy.clone(), &producer) => (),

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

// Server generates root certificates
// Server generates its own public and private key
// Client connects to server for first time and requests CA’s public key (saves it) (or gets it through other means)
// Client connects to the server and asks for the server’s public key. It compares this against the CA’s public key
// Client and server agree on a public key (diffie-hellman elliptic, probably)
