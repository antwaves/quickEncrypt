//! # Websocket Connection Handler
//! This module handles connecting to a websocket server. It recieves messages from [`crate::commands`]

use fibre::spsc;
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::{Error, Message};

#[derive(Debug, Clone)]
pub struct Request {
    pub body: String,
    pub server_addr: String,
}

/// Returns the connect thread, which consumes messages from the input thread, and connects to a websocket server based on said messages
pub fn get_connect_thread(
    mut consumer_channel: spsc::BoundedAsyncReceiver<Request>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        // todo, graceful shutdowns
        loop {
            let mut reconnects = 0;
            let mut last_recieved_item = match consumer_channel.recv().await {
                Ok(item) => item,
                Err(e) => {
                    println!("{e}:?");
                    return;
                }
            };

            'connect: loop {
                if reconnects >= 5 {
                    break 'connect;
                }

                println!("Connecting!!!");
                let current_server_addr = resolve_server(&last_recieved_item.server_addr);
                let req_body = &last_recieved_item.body;
                let connection = connect_async(&current_server_addr).await;

                match connection {
                    Ok((ws, _)) => {
                        let (mut sink, mut source) = ws.split();
                        println!("Sending {}", req_body);

                        if let Err(e) = sink.send(Message::text(req_body)).await {
                            eprintln!("send failed: {e}")
                        } else {
                            reconnects = 0;
                        }

                        'listen: loop {
                            tokio::select! {
                                msg = source.next() => {
                                    match msg {
                                        Some(Ok(Message::Close(_))) | None => {
                                            eprintln!("disconnected, reconnecting...");
                                            reconnects += 1;
                                            break 'listen
                                        }
                                        Some(Err(e)) => {
                                            eprintln!("Recieved err {e}");
                                            reconnects += 1;
                                            break 'listen;
                                        },
                                        Some(Ok(msg)) => eprintln!("Recieved {msg}"),
                                    }
                                }

                                Ok(cmd) = consumer_channel.recv() => {
                                    last_recieved_item = cmd.clone();
                                    let cmd_server_addr = resolve_server(&cmd.server_addr);
                                    if cmd_server_addr != current_server_addr {
                                        reconnects += 1;
                                        break 'listen;
                                    }

                                    if let Err(e) = sink.send(Message::text(cmd.body)).await {
                                        eprintln!("send failed: {e}")
                                    } else {
                                        reconnects = 0;
                                    }
                                }
                            }
                        }

                        eprintln!("disconnected from {current_server_addr}...");
                    }

                    Err(Error::Io(io_err)) => {
                        println!("io err {io_err}");
                        break 'connect;
                    }

                    Err(e) => {
                        eprintln!("connect failed: {e}");
                        reconnects += 1;
                    }
                }
            }
        }
    })
}

/// Takes user input, and resolves to a server ip
fn resolve_server(server_input: &str) -> String {
    server_input.to_string() // will eventually allow for aliasing
}
