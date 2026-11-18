/// Contains information needed to route a message through a server
pub struct SendCommand<'a> {
    pub message: &'a str,
    pub send_username: &'a str,
    pub recv_username: &'a str,
    pub server_ip: &'a str,
}

impl SendCommand<'_> {
    pub fn get_request(&self) -> String {
        format!(
            "SEND\n{}\n\"{}\"\nFROM\n{}\n\n",
            self.recv_username, self.message, self.send_username
        )
    }
}

/// Contains information needed to register as a user at a server
pub struct RegisterCommand<'a> {
    pub username: &'a str,
    pub server_ip: &'a str,
}

impl RegisterCommand<'_> {
    pub fn get_request(&self) -> String {
        format!("REGISTER\n{}\n\n", self.username)
    }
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
    Unknown,
}

/// Quits
pub fn quit() -> std::io::Result<()> {
    // for now, does nothing
    // later, should include any cleanup logic
    Ok(())
}
