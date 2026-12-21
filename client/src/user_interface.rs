//! # User Interface
//! This module handles taking actions based on user input

use crate::{
    commands::{ClientState, Command, SendCommandBuilder, quit}, 
    request_handler,
    user_read::get_command
};
use fibre::{spsc, mpsc};


/// Returns a handle to an input thread, which parses user input and sends it to the websocket thread
pub fn get_input_thread(
    mut command_sender_channel: spsc::BoundedAsyncSender<request_handler::Request>,
    mut log_producer_channel: mpsc::BoundedAsyncSender<String>,
    mut log_consumer_channel: mpsc::BoundedAsyncReceiver<String>,

) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut stdout = tokio::io::stdout();
        let mut stdin = tokio::io::BufReader::new(tokio::io::stdin());
        let mut client_state = ClientState { connected_server : None, username : None, reciever_username : None};
        
        loop {
            let prompt = client_state.username.clone().unwrap_or("Enter".to_string());
            let prompt_sep = if client_state.reciever_username == None { "|" } else {":"};
            let input_prompt = &(format!("{} {} ", 
                                prompt, prompt_sep));

            let mut input = String::new();
            let cmd = get_command(&mut input, &mut stdout, &mut stdin, input_prompt, &mut log_consumer_channel).await;
            let req = action_from_command(cmd, &mut client_state, &input, &mut log_producer_channel).await;
            let Some(request) = req else {
                continue;
            };

            let quit = request.body == "QUIT";
            if let Err(e) = command_sender_channel.send(request).await {
                eprintln!("[Sync Command Sender] Send error: {:?}", e);
            }

            if quit {
                break;
            }
        }
    })
}


async fn action_from_command(cmd : Command, client_state : &mut ClientState, input : &str, log_producer_channel: &mut mpsc::BoundedAsyncSender<String>) -> Option<request_handler::Request> {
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
            else {
                let _ = log_producer_channel.send("Enter a valid command. Press help for help\n".to_string()).await;
                None
            }
        },

        Command::RegisterAsUser(user_info) => {
            client_state.username = Some(user_info.username.clone());
            client_state.reciever_username = None;
            let Some(server_uri) = client_state.connected_server.clone() else {
                eprintln!("Connect to a server first!");
                return None
            };
            
            Some(request_handler::Request {body: user_info.get_request(), server_uri})
        },
        

        Command::ConnectToServer(server_uri) => {
            client_state.connected_server = Some(server_uri.clone());
            client_state.username = None;
            client_state.reciever_username = None;

            Some(request_handler::Request { body: "CONNECT".to_string(), server_uri })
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
