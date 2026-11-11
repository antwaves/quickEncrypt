use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

/// Contains information needed to route a message through a server
pub struct SendCommand {
    pub message : String,
    pub username : String,
    pub server_ip : String
}

/// Describes the possible commands that a user can input 
pub enum CommandType {
    SendToUserUsingServer(SendCommand),
    OpenPersistentServerConnection, // client-side persistent
    SendToUser,
    OpenUserConversation, // client-side conversation
    SendMessage,
    RegisterAsUser,
    AnnounceAsUser,
    Quit,
    Unknown
}

/// sends a request over TCP to a server to route a message to a given user
/// 
/// Sends a (currently) plaintext request over TCP to a server, asking the server to route the 
/// message to a user. 
pub async fn send_to_user_using_server(command : SendCommand) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(resolve_server(&command.server_ip)).await?;

    let message = format!("SEND\n{}\n\"{}\"\n\n", command.username, command.message);
    stream.write_all(message.as_bytes()).await?;
    println!("{} {} {}", command.message, command.username, command.server_ip);

    Ok(())
}

/// Takes user input, and resolves to a server ip
fn resolve_server(server_input : &String) -> &String {
    server_input // will eventually allow for aliasing
}

/// Quits
pub fn quit() -> std::io::Result<()> {
    // for now, does nothing
    // later, should include any cleanup logic
    Ok(())
}