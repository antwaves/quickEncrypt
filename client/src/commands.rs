pub struct SendCommand {
    pub message : String,
    pub username : String,
    pub server_ip : String
}

/// All commands possible to send
/// SendToUserUsingServer
/// "send hello to rob using 1.1.1.1"
pub enum CommandType {
    SendToUserUsingServer(SendCommand),
    OpenPersistentServerConnection,
    SendToUser,
    OpenUserConversation,
    SendMessage,
    Unknown
}


pub fn send_to_user_using_server(command : SendCommand) {
    println!("{} {} {}", command.message, command.username, command.server_ip)
}