use fibre::spsc;
use futures_util::{SinkExt, StreamExt};
use rand::RngExt;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

#[derive(Debug)]
pub struct Request {
    pub body: String,
    pub server_addr: String,
}

/// Returns the connect thread, which does the websocket thing
pub fn get_connect_thread(
    mut consumer_channel: spsc::BoundedAsyncReceiver<Request>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut stdout = tokio::io::stdout();
        let mut delay = Duration::from_secs(1);

        let mut last_recieved_item = match consumer_channel.recv().await {
            Ok(item) => item,
            Err(e) => {
                println!("e:?");
                return;
            }
        };

        'connect : loop {
            let mut current_server_addr = resolve_server(&last_recieved_item.server_addr);
            let mut req_body = &last_recieved_item.body;
            let connection = connect_async(current_server_addr).await;

            

            match connection {
                Ok((ws, _)) => {
                    delay = Duration::from_secs(1);
                    let (mut sink, mut source) = ws.split();
                    println!("Sending {}", req_body);

                    if let Err(e) = sink.send(Message::text(req_body)).await {
                        eprintln!("send failed: {e}")
                    }

                    'listen : loop {
                        tokio::select! {
                            msg = source.next() => {
                                match msg {
                                    Some(Ok(msg)) => eprintln!("Recieved {msg}"),
                                    Some(Ok(Message::Close(_))) | None => {
                                        eprintln!("disconnected, reconnecting...");
                                        break 'listen
                                    }
                                    Some(Err(e)) => eprintln!("Recieved err {e}")

                                }
                            }


                            Ok(cmd) = consumer_channel.recv() => {       
                                let cmd_server_addr = resolve_server(&cmd.server_addr);
                                if cmd_server_addr !=current_server_addr {
                                    last_recieved_item = cmd;
                                    break 'listen;
                                }


                            }
                        }
                    }
                    
                    eprintln!("disconnected from {server_addr}...");
                }

                Err(e) => eprintln!("connect failed: {e}"),
            }

                
            // proper jitter stuff needed.,,.
        }

    })
}

/// Takes user input, and resolves to a server ip
fn resolve_server(server_input: &str) -> &str {
    server_input // will eventually allow for aliasing
}
