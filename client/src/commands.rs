use tokio::io::{AsyncWriteExt};
use tokio::net::TcpStream;

/// Contains information needed to route a message through a server
pub struct SendCommand<'a> {
    pub message : &'a str,
    pub username : &'a str,
    pub server_ip : &'a str
}


/// Contains information needed to register as a user at a server
pub struct RegisterCommand<'a> { 
    pub username : &'a str,
    pub server_ip : &'a str
}

/// Describes the possible commands that a user can input 
pub enum CommandType<'a> {
    SendToUserUsingServer(SendCommand<'a>),
    OpenPersistentServerConnection, // client-side persistent
    SendToUser,
    OpenUserConversation, // client-side conversation
    SendMessage,
    RegisterAsUser(RegisterCommand<'a>),
    AnnounceAsUser,
    Quit,
    Unknown
}


// TODO : REFACTOR 
/// sends a request over TCP to a server to route a message to a given user
/// 
/// Sends a (currently) plaintext request over TCP to a server, asking the server to route the 
/// message to a user. 
pub async fn send_to_user_using_server(command : SendCommand<'_>) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(resolve_server(&command.server_ip)).await?;

    let message = format!("SEND\n{}\n\"{}\"\n\n", command.username, command.message);
    stream.write_all(message.as_bytes()).await?;

    Ok(())
}

pub async fn register_as_user_at_server(command : RegisterCommand<'_>) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(resolve_server(&command.server_ip)).await?;
    let message = format!("REGISTER\n{}\n\n", command.username);

    stream.write_all(message.as_bytes()).await?;

    Ok(())
}

/// Takes user input, and resolves to a server ip
fn resolve_server(server_input : &str) -> &str {
    server_input // will eventually allow for aliasing
}

/// Quits
pub fn quit() -> std::io::Result<()> {
    // for now, does nothing
    // later, should include any cleanup logic
    Ok(())
}