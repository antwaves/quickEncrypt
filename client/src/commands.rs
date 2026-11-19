//! # User Commands
//! This module contains definitions for user commands and their associated data. It is used by [`crate::user_interface`]

/// Contains information needed to route a message through a server. Used in [`crate::user_interface`]
/// 
/// Usage
/// ```
/// use client::commands::SendCommand;
///
/// let message = "Hey!";
/// let (send_username, recv_username) = ("bob", "alice"); // send_username is the sender of the message, recv_username is the reciever
/// let server_ip = "ws://localhost:8001";
/// let data = SendCommand { message, send_username, recv_username, server_ip };
///
/// assert_eq!(data.get_request(), "SEND\nalice\n\"Hey!\"\nFROM\nbob\n\n");
/// ```
pub struct SendCommand<'a> {
    pub message: &'a str,
    pub send_username: &'a str,
    pub recv_username: &'a str,
    pub server_uri: &'a str,
}

impl SendCommand<'_> {
    pub fn get_request(&self) -> String {
        format!(
            "SEND\n{}\n\"{}\"\nFROM\n{}\n\n",
            self.recv_username, self.message, self.send_username
        )
    }
}

/// Contains information needed to register as a user at a server. Used in [`crate::user_interface`]
/// 
/// Usage
/// ```
/// use client::commands::RegisterCommand;
///
/// let username = "bob";
/// let server_ip = "ws://localhost:8001";
/// let data = RegisterCommand { username, server_ip };
///
/// assert_eq!(data.get_request(), "SEND\nalice\n\"Hey!\"\nFROM\nbob\n\n");
/// ```
pub struct RegisterCommand<'a> {
    pub username: &'a str,
    pub server_uri: &'a str,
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
