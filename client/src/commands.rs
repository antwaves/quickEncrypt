//! # User Commands
//! This module contains definitions for user commands and their associated data. It is used by [`crate::user_interface`]

/// Contains information needed to route a message through a server. Used in [`crate::user_interface`]
///
/// Usage
/// ```
/// use client::commands::SendCommand;
///
/// let message = "\"Hey!\""; // normally, messages should come in quoted
/// let (send_username, recv_username) = ("bob", "alice"); // send_username is the sender of the message, recv_username is the reciever
/// let server_ip = "ws://localhost:8001";
/// let data = SendCommand { message, send_username, recv_username, server_ip };
///
/// assert_eq!(data.get_request(), "SEND\nalice\n\"Hey!\"\nFROM\nbob\n\n");
/// ```
#[derive(Debug)]
pub struct SendCommand {
    pub message: Option<String>,
    pub send_username: Option<String>,
    pub recv_username: Option<String>,
    pub server_uri: Option<String>,
}

impl SendCommand {
    pub fn get_request(&self, client_state : &ClientState) -> Option<String> {
        let recv_username = self.recv_username.as_ref()?;
        let send_username = self.send_username
            .as_deref()
            .or(client_state.username.as_deref())?;

        Some(format!(
            "SEND\n{}\nFROM\n{}\n{}\n\n",
            recv_username, send_username, self.message.as_deref()?
        ))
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
#[derive(Debug)]
pub struct RegisterCommand {
    pub username: String,
    pub server_uri: String,
}

impl RegisterCommand {
    pub fn get_request(&self) -> String {
        format!("REGISTER\n{}\n\n", self.username)
    }
}

/// Describes the possible commands that a user can input
pub enum Command {
    SendToUserUsingServer(SendCommand),
    ConnectToServer(String), // client-side persistent
    SendToUser(),
    OpenUserConversation, // client-side conversation
    SendMessage,
    RegisterAsUser(RegisterCommand),
    AnnounceAsUser,
    Quit,
    Unknown,
}

#[derive(Debug)]
pub struct ClientState {
    pub connected_server : Option<String>,
    pub username : Option<String>
}

/// Quits
pub fn quit() -> std::io::Result<()> {
    // for now, does nothing
    // later, should include any cleanup logic
    Ok(())
}
