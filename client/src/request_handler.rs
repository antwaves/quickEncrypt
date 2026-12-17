//! # Websocket Connection Handler
//! This module handles connecting to a websocket server. It recieves messages from [`crate::user_interface`]

use fibre::{spsc, mpsc};
use futures_util::{SinkExt, StreamExt};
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
    mut log_producer_channel: mpsc::BoundedAsyncSender<String>,
) -> tokio::task::JoinHandle<()> {
    let tls_config = connector_config::get_or_create_tls_config(Path::new("certs/certs.pem"));

    tokio::spawn(async move {
        'reconnect : loop {
            let mut reconnects = 0;
            let mut last_recieved_item = match consumer_channel.recv().await {
                Ok(item) => item,
                Err(e) => {
                    send_message_over_channel(&mut log_producer_channel, &format!("Error: {e}!")).await;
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

                let current_server_uri = resolve_server(&last_recieved_item.server_uri);
                let req_body = &last_recieved_item.body;
                let connection = connect_async_tls_with_config(&current_server_uri, None, false, Some(connector)).await;

                match connection {
                    Ok((ws, _)) => {
                        let (mut sink, mut source) = ws.split();
                        
                        if req_body != "CONNECT" && let Err(e) = sink.send(Message::text(req_body)).await {
                            eprintln!("send failed: {e}")
                        } else {
                            reconnects = 0;
                        }

                        'listen: loop {
                            tokio::select! {
                                msg = source.next() => {
                                    if let Some(message) = parse_server_msg(&msg) {
                                        send_message_over_channel(&mut log_producer_channel, message.to_text().unwrap()).await
                                    }
                                    else {
                                        reconnects += 1;
                                        send_message_over_channel(&mut log_producer_channel, "no message").await;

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

                                    if let Err(e) = sink.send(Message::text(cmd.body)).await {
                                        eprintln!("send failed: {e}")
                                    } else {
                                        reconnects = 0;
                                    }
                                }
                            }
                        }

                        send_message_over_channel(&mut log_producer_channel, &format!("disconnected from {current_server_uri}")).await;
                    }

                    Err(Error::Io(io_err)) => {
                        send_message_over_channel(&mut log_producer_channel, &format!("io err {io_err}")).await;
                        break 'connect;
                    }

                    Err(e) => {
                        send_message_over_channel(&mut log_producer_channel, &format!("connect failed: {e}")).await;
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
            Some(msg)
        }
    }
}

async fn send_message_over_channel(channel : &mut mpsc::BoundedAsyncSender<String>, message : &str) {
    if let Err(e) = channel.send(message.to_string()).await {
        eprintln!("[Sync Log Sender] Send error: {:?}", e);
    }
}
