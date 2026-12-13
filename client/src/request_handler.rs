//! # Websocket Connection Handler
//! This module handles connecting to a websocket server. It recieves messages from [`crate::user_interface`]

use fibre::spsc;
use futures_util::{SinkExt, StreamExt};
use tokio::io::AsyncWriteExt;
use tokio_tungstenite::{connect_async_tls_with_config, Connector};
use tokio_tungstenite::tungstenite::{Error, Message};

use crypto_handler::connector_config;

use std::sync::Arc;
use std::path::Path;

/// Contains a request and the server to send it to
///
/// Usage
/// ```
/// use client::request_handler::Request;
/// let req = Request {body : "REGISTER\nalice\n\n".to_string(), server_uri : "ws://localhost:8001".to_string()};
/// ```
#[derive(Debug, Clone)]
pub struct Request {
    /// Request body
    pub body: String,
    /// Server uri
    ///
    /// Should include protocol, the hostname, and the port
    pub server_uri: String,
}

/// Returns the connect thread, which consumes messages from the input thread, and connects to a websocket server based on said messages
pub fn get_connect_thread(
    mut consumer_channel: spsc::BoundedAsyncReceiver<Request>,
) -> tokio::task::JoinHandle<()> {

    let tls_config = connector_config::get_or_create_tls_config(Path::new("certs/certs.pem"));

    tokio::spawn(async move {
        let stdout = &mut tokio::io::stdout();

        'reconnect : loop {
            let mut reconnects = 0;
            let mut last_recieved_item = match consumer_channel.recv().await {
                Ok(item) => item,
                Err(e) => {
                    println!("{e}:?");
                    return;
                }
            };

            if last_recieved_item.body == "QUIT" {
                break 'reconnect;
            }

            'connect: loop {
                if last_recieved_item.body == "QUIT" {
                    break 'reconnect;
                }

                let connector = Connector::Rustls(Arc::clone(&tls_config));
                if reconnects >= 5 {
                    break 'connect;
                }

                print_async(stdout, "Connected\n").await;
                let current_server_uri = resolve_server(&last_recieved_item.server_uri);
                let req_body = &last_recieved_item.body;
                let connection = connect_async_tls_with_config(&current_server_uri, None, false, Some(connector)).await;

                match connection {
                    Ok((ws, _)) => {
                        let (mut sink, mut source) = ws.split();
                        print_async(stdout, &format!("Sending {}\n", req_body)).await;

                        if let Err(e) = sink.send(Message::text(req_body)).await {
                            eprintln!("send failed: {e}")
                        } else {
                            reconnects = 0;
                        }

                        'listen: loop {
                            tokio::select! {
                                msg = source.next() => {
                                    if let None = parse_server_msg(&msg) {
                                        reconnects += 1;
                                        print_async(stdout, "no message\n").await;
                                        let _ = sink.send(Message::Close(None)).await;
                                        break 'listen
                                    }
                                }

                                Ok(cmd) = consumer_channel.recv() => {
                                    if cmd.body == "QUIT" {
                                        let _ = sink.send(Message::Close(None)).await;
                                        break 'reconnect;
                                    }
                                    
                                    last_recieved_item = cmd.clone();
                                    let cmd_server_uri = resolve_server(&cmd.server_uri);

                                    if cmd_server_uri != current_server_uri {
                                        reconnects += 1;
                                        let _ = sink.send(Message::Close(None)).await;
                                        break 'listen;
                                    }

                                    print_async(stdout, &format!("Sending {}\n", &cmd.body)).await;
                                    if let Err(e) = sink.send(Message::text(cmd.body)).await {
                                        eprintln!("send failed: {e}")
                                    } else {
                                        reconnects = 0;
                                    }
                                }
                            }
                        }

                        eprintln!("disconnected from {current_server_uri}...");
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

/// Takes a server response / message, checks for errors. Returns None if encountering an error, returns Some(msg) otherwise
fn parse_server_msg(msg: &Option<Result<Message, Error>>) -> Option<&Message> {
    match msg {
        Some(Ok(Message::Close(_))) | None => {
            eprintln!("disconnected, reconnecting...");
            None
        }
        Some(Err(e)) => {
            eprintln!("Recieved err {e}");
            None
        }
        Some(Ok(msg)) => {
            eprintln!("Recieved {msg}");
            Some(msg)
        }
    }
}

/// Prints out a string without blocking
async fn print_async(stdout: &mut tokio::io::Stdout, output: &str) {
    stdout
        .write_all(output.as_bytes())
        .await
        .expect("Failed write while giving input prompt!");
    stdout
        .flush()
        .await
        .expect("Failed flush while getting input");
}
