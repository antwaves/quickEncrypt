use tokio::{
    io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
};

#[tokio::main]
async fn main() -> io::Result<()> {
    let listener = TcpListener::bind("localhost:8001").await?; 

    loop {
        let (mut socket, addr) = listener.accept().await?; 
        println!("New connection at {}", addr);

        tokio::spawn(async move { 
            let (reader, mut writer) = socket.split();

            let mut buf = String::new();
            let mut reader = BufReader::new(reader); 

            while let Ok(_b_read) = reader.read_line(&mut buf).await {
                if buf.trim() == "" { 
                    break;
                }

                println!("{buf}");
                buf.clear();
            }
        });
    }
}