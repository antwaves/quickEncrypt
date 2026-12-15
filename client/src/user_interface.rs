//! # User Interface
//! This module handles taking actions based on user input

use crate::{
    commands::{ClientState, Command, SendCommandBuilder, quit}, 
    request_handler,
    user_read::get_command
};
use fibre::spsc;


/// Returns a handle to an input thread, which parses user input and sends it to the websocket thread
pub fn get_input_thread(
    mut sender_channel: spsc::BoundedAsyncSender<request_handler::Request>,
    mut log_consumer_channel: spsc::BoundedAsyncReceiver<String>,

) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut stdout = tokio::io::stdout();
        let mut stdin = tokio::io::BufReader::new(tokio::io::stdin());
        let mut client_state = ClientState { connected_server : None, username : None, reciever_username : None};

        loop {
            let input_prompt = &(format!("{}: ", client_state.username.clone().unwrap_or("Enter".to_string())));
            let mut input = String::new();

            let req = action_from_command(get_command(&mut input, &mut stdout, &mut stdin, input_prompt).await, &mut client_state, &input);
            let Some(request) = req else {
                continue;
            };
            
            if let Err(e) = sender_channel.send(request).await {
                eprintln!("[Sync Command Sender] Send error: {:?}", e);
            }
        }
    })
}


pub fn action_from_command(cmd : Command, client_state : &mut ClientState, input : &str) -> Option<request_handler::Request> {
    match cmd {
        Command::SendToUserUsingServer(command) => {
            if let Ok(request) = build_send_from_context(command, &client_state) {
                return Some(request)
            }
            None
        },

        Command::SendToUser(command) => {
            if let Ok(request) = build_send_from_context(command, &client_state) {
                return Some(request)
            };
            None
        },

        Command::PossibleMessage => {
            let command = SendCommandBuilder { 
                message : Some(format!("\"{}\"", input.trim())),
                send_username : None,
                recv_username : None,
                server_uri : None
            };

            if let Ok(request) = build_send_from_context(command, &client_state) {
                return Some(request)
            }
            None
        },

        Command::RegisterAsUser(user_info) => {
            client_state.username = Some(user_info.username.clone());
            let Some(server_uri) = client_state.connected_server.clone() else {
                eprintln!("Connect to a server first!");
                return None
            };
            
            Some(request_handler::Request {body: user_info.get_request(), server_uri})
        },
        

        Command::ConnectToServer(server) => {
            client_state.connected_server = Some(server);
            None
        },

        Command::OpenUserConversation(username) => {
            client_state.reciever_username = Some(username);
            None
        },

        Command::CloseConversation => {
            client_state.reciever_username = None;
            None
        }

        Command::Quit => {
            Some(quit())
        },

        _ => {
            eprintln!("Please enter a proper command");
            None
        }
    }
}

pub fn build_send_from_context(builder : SendCommandBuilder, client_context : &ClientState) -> Result<request_handler::Request, &'static str> {
    let command = match builder.build(&client_context) {
        Ok(c) => c,
        Err(e) => return Err(e)
    };

    Ok(request_handler::Request {
        body : command.get_request(), 
        server_uri : command.server_uri
    })
}