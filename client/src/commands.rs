//! # User Commands
//! This module contains definitions for user commands and their associated data. It is used by [`crate::user_interface`]

use fibre::spsc::BoundedAsyncSender;
use crate::request_handler::Request;

/// Contains information needed to route a message through a server. Used in [`crate::user_interface`]
#[derive(Debug)]
pub struct SendCommand {
    pub message: Option<String>,
    pub send_username: Option<String>,
    pub recv_username: Option<String>,
    pub server_uri: Option<String>,
}

impl SendCommand {
    pub fn get_request(&self, client_state : &ClientState) -> Option<String> {
        let recv_username = self.recv_username.as_deref()
            .or(client_state.reciever_username.as_deref())?;

        let send_username = self.send_username.as_deref()
            .or(client_state.username.as_deref())?;

        Some(format!(
            "SEND\n{}\nFROM\n{}\n{}\n\n",
            recv_username, send_username, self.message.as_deref()?
        ))
    }
}

#[derive(Debug)]
pub struct CompleteSendCommand {
    pub message : String,
    pub send_username : String,
    pub recv_username : String,
    pub server_uri : String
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
/// assert_eq!(data.get_request(), Some("SEND\nalice\n\"Hey!\"\nFROM\nbob\n\n".to_string()));
/// ```
#[derive(Debug)]
pub struct RegisterCommand {
    pub username: String,
    pub server_uri: Option<String>, // left as an option for logging in
}

impl RegisterCommand {
    pub fn get_request(&self) -> String {
        format!("REGISTER\n{}\n\n", self.username)
    }
}

/// Describes the possible commands that a user can input
/// 
/// Some commands rely on an earlier set client state, others set the state
pub enum Command {
    /// Sends a message to a user, requiring the client context to provide a server_uri
    /// 
    /// usage by input: send "\[message\]" to \[reciever_username\] as \[sender_username\]
    SendToUserUsingServer(SendCommand),
    /// Connects to a server, updates the client context
    /// 
    /// usage by input: connect to \[server_uri\]
    ConnectToServer(String),
    /// Sends a message to a user, requiring the client context to provide a server_uri and receiever username
    ///
    /// usage by input: send "\[message\]" to \[reciever_username\]
    SendToUser(SendCommand),
    /// Opens a conversation, updates the client context, requires client context to provide server_uri
    /// 
    /// usage by input: chat with \[reciever_username\]
    OpenUserConversation(String), 
    /// Closes a conversation, updates the client context
    /// 
    /// usage by input: close chat
    CloseConversation, 
    /// Creates a new user identiy at a 
    /// 
    /// usage by input: register as \[sender_username\]
    RegisterAsUser(RegisterCommand),
    AnnounceAsUser,
    ///usage by input: QUIT
    Quit,
    /// usage by input: \[message\]
    PossibleMessage,
}

#[derive(Debug)]
pub struct ClientState {
    pub connected_server : Option<String>,
    pub username : Option<String>,
    pub reciever_username : Option<String>
}

/// Quits
pub async fn quit(sender_channel : &mut BoundedAsyncSender<Request>) {
    let cmd = Request {
        body : "QUIT".to_string(),
        server_uri : "".to_string()
    };

    if let Err(e) = sender_channel.send(cmd).await {
        eprintln!("[Sync Sender] Send error: {:?}", e);

    }
}
