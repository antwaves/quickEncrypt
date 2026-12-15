//! # User Commands
//! This module contains definitions for user commands and their associated data. It is used by [`crate::user_interface`]

use crate::request_handler::{self, Request};

/// Contains information needed to route a message through a server. Used in [`crate::user_interface`]
#[derive(Debug)]
pub struct SendCommandBuilder {
    pub message: Option<String>,
    pub send_username: Option<String>,
    pub recv_username: Option<String>,
    pub server_uri: Option<String>,
}

impl SendCommandBuilder {
    pub fn build(self, context : &ClientState ) -> Result<SendCommand, &'static str> {
        let message = self
            .message
            .filter(|s| !s.is_empty())
            .ok_or("Message cannot be empty")?;
        let server_uri = self.server_uri.or(context.connected_server.clone()).ok_or("provide server")?;
        let send_username = self.send_username.or(context.username.clone()).ok_or("provide sender username")?;
        let recv_username = self.recv_username.or(context.reciever_username.clone()).ok_or("provide recieve username")?;

        Ok(SendCommand { 
            message,
            send_username,
            recv_username,
            server_uri
        })
    }
}

#[derive(Debug)]
pub struct SendCommand {
    pub message : String,
    pub send_username : String,
    pub recv_username : String,
    pub server_uri : String
}

impl SendCommand {
    pub fn get_request(&self) -> String {
        format!(
            "SEND\n{}\nFROM\n{}\n{}\n\n",
            self.recv_username, self.send_username, self.message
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
    SendToUserUsingServer(SendCommandBuilder),
    /// Connects to a server, updates the client context
    /// 
    /// usage by input: connect to \[server_uri\]
    ConnectToServer(String),
    /// Sends a message to a user, requiring the client context to provide a server_uri and receiever username
    ///
    /// usage by input: send "\[message\]" to \[reciever_username\]
    SendToUser(SendCommandBuilder),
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

/// Quit request
pub fn quit() -> request_handler::Request {
    Request {
        body : "QUIT".to_string(),
        server_uri : "".to_string()
    }
}
