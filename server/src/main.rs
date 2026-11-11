use tokio::{io, net::TcpListener};

use server::stream;
use server::user_store;

// mutex for the user store
// from oida.dev/rust-tokio-guide/getting-started/
#[tokio::main]
async fn main() -> io::Result<()> {
    let user_store = user_store::UserStore::new();
    let listener = TcpListener::bind("localhost:8001").await?;

    loop {
        let (mut socket, addr) = listener.accept().await?;
        println!("New connection at {}", addr);
        let connector = socket.peer_addr().unwrap();
        let user_store_copy = user_store.clone();

        // GET THIS WORKING

        tokio::spawn(async move {
            // to-do - make this use websockets, dont open a new
            let (mut reader, mut _writer) = socket.split();
            let _ = stream::respond_to_stream(&mut reader, &user_store_copy, connector).await;
        });
    }
}
