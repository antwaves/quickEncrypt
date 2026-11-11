use tokio::{
    io::self,
    net::TcpListener,
};

use server::stream;
use server::user_store;


// from oida.dev/rust-tokio-guide/getting-started/
#[tokio::main]
async fn main() -> io::Result<()> {
    let mut user_store = user_store::UserStore::new();
    let listener = TcpListener::bind("localhost:8001").await?; 

    loop {
        let (mut socket, addr) = listener.accept().await?; 
        println!("New connection at {}", addr);

        // to-do - make this use websockets, dont open a new
        // connection every single time
        tokio::spawn(async move { 
            let (mut reader, mut _writer) = socket.split();
            let _ = stream::respond_to_stream(&mut reader, &mut user_store).await;
        }); 
    }
}
