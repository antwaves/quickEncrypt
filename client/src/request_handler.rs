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

        loop {
            let request_info = match consumer_channel.recv().await {
                Ok(item) => item,
                Err(e) => {
                    eprint!("[Async Reciever] Websocket err : {:?}", e);
                    continue;
                }
            };

            let server_addr = resolve_server(&request_info.server_addr);
            match connect_async(server_addr).await {
                Ok((ws, _)) => {
                    delay = Duration::from_secs(1);
                    let (mut sink, mut source) = ws.split();
                    println!("Sending {}", request_info.body);

                    if let Err(e) = sink.send(Message::text(request_info.body)).await {
                        eprintln!("send failed: {e}")
                    }

                    while let Some(Ok(msg)) = source.next().await {
                        eprintln!("received: {msg}");
                    }
                    
                    eprintln!("disconnected, reconnecting...");
                }
                Err(e) => eprintln!("connect failed: {e}"),
            }

            // backoff to prevent the server from exploding
            let jitter = Duration::from_millis(rand::rng().random_range(0..500));
            tokio::time::sleep(delay + jitter).await;
            delay = (delay * 2).min(Duration::from_secs(5));
            if let Err(e) = stdout.write("Server sleeping!".as_bytes()).await {
                eprintln!("print failed??: {e}")
            }
        }
    })
}

/// Takes user input, and resolves to a server ip
fn resolve_server(server_input: &str) -> &str {
    server_input // will eventually allow for aliasing
}
