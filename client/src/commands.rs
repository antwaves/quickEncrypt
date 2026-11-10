use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

pub struct SendCommand {
    pub message : String,
    pub username : String,
    pub server_ip : String
}

/// All commands possible to send
/// SendToUserUsingServer - 
/// "send hello to rob using 1.1.1.1"
/// QUIT - quits
/// "QUIT"
pub enum CommandType {
    SendToUserUsingServer(SendCommand),
    OpenPersistentServerConnection, // client-side persistent
    SendToUser,
    OpenUserConversation, // client-side conversation
    SendMessage,
    Quit,
    Unknown
}


pub async fn send_to_user_using_server(command : SendCommand) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(&command.server_ip).await?;

    let message = format!("SEND\n{}\n\"{}\"\n\n", command.username, command.message);
    stream.write_all(message.as_bytes()).await?;


    println!("{} {} {}", command.message, command.username, command.server_ip);


    Ok(())
}


pub fn quit() -> std::io::Result<()> {
    // for now, does nothing
    // later, should include any cleanup logic
    Ok(())
}