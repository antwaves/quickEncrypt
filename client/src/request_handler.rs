//! # Websocket Connection Handler
//! This module handles connecting to a websocket server. It recieves messages from [`crate::user_interface`]

use fibre::spsc;
use futures_util::{SinkExt, StreamExt};
use tokio::io::AsyncWriteExt;
use tokio_tungstenite::{connect_async_tls_with_config, Connector};
use tokio_tungstenite::tungstenite::{Error, Message};

use crypto_handler::connector_config;

use std::sync::Arc;
use std::fs::File;

/// Contains a request and the server to send it to
///
/// Usage
/// ```
/// let req = Request {"REGISTER\nalice\n\n", "ws://localhost:8001"};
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
    let path = "certs";
    let path_to_file = format!("{path}/certs.pem");

    let tls_config = match connector_config::create_client_config(&path_to_file) {
        Ok(config) => config,
        _ => {
            if !std::path::Path::new(&path).exists() {
                std::fs::create_dir(path).expect("Failed to create directory for certificate");
            }

            if !std::path::Path::new(&path_to_file).exists() {
                File::create_new(path_to_file).expect("Failed to create certificate file");
            }

            connector_config::create_client_config("certs/certs.pem").expect("Failed to open/create certificates")
        }
    };

    tokio::spawn(async move {
        let stdout = &mut tokio::io::stdout();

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
                let connector = Connector::Rustls(Arc::clone(&tls_config));

                if reconnects >= 5 {
                    break 'connect;
                }

                print_async(stdout, "Connected\n").await;
                let current_server_uri = resolve_server(&last_recieved_item.server_uri);
                let req_body = &last_recieved_item.body;
                let connection = connect_async_tls_with_config(&current_server_uri, None, false, Some(connector)).await;
                print_async(stdout, &format!("{connection:?}")).await;

                match connection {
                    Ok((ws, _)) => {
                        let (mut sink, mut source) = ws.split();
                        print_async(stdout, &format!("Sending {}\n", req_body)).await;

                        if let Err(e) = sink.send(Message::text(req_body)).await {
                            eprintln!("send failed: {e}")
                        } else {
                            reconnects = 0;
                            print_async(stdout, "Sent message!\n").await;
                        }

                        'listen: loop {
                            tokio::select! {
                                msg = source.next() => {
                                    if let None = parse_server_msg(&msg) {
                                        reconnects += 1;
                                        print_async(stdout, "Exited bcs of none!\n").await;
                                        break 'listen
                                    }
                                }

                                Ok(cmd) = consumer_channel.recv() => {
                                    print_async(stdout, "Recieved from consumer channel!\n").await;
                                    last_recieved_item = cmd.clone();
                                    let cmd_server_uri = resolve_server(&cmd.server_uri);

                                    if cmd_server_uri != current_server_uri {
                                        reconnects += 1;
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
