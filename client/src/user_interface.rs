//! # User Interface
//! This module handles taking in and parsing user input

use crate::{
    commands::{self, ClientState, Command, SendCommand, quit}, request_handler, user_interface,
};
use fibre::spsc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};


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

            let cmd = match user_interface::get_command(&mut input, &mut stdout, &mut stdin, input_prompt).await {
                Command::SendToUserUsingServer(command) => {
                    let Some(body) = command.get_request(&client_state) else {
                        eprintln!("malformed input");
                        continue;
                    };

                    let Some(server_uri) = command.server_uri else {
                        eprintln!("malformed input");
                        continue;
                    };
                    
                    Some(request_handler::Request {body, server_uri})
                },

                Command::SendToUser(command) => {
                    let Some(body) = command.get_request(&client_state) else {
                        eprintln!("malformed input");
                        continue;
                    };

                    let Some(server_uri) = client_state.connected_server.clone() else {
                        eprintln!("Connect to a server first!");
                        continue;
                    };

                    Some(request_handler::Request {body, server_uri})
                },


                Command::RegisterAsUser(user_info) => {
                    client_state.username = Some(user_info.username.clone());
                    let Some(server_uri) = client_state.connected_server.clone() else {
                        eprintln!("Connect to a server first!");
                        continue;
                    };
                    Some(request_handler::Request {body: user_info.get_request(), server_uri})
                },
                
                Command::PossibleMessage => {
                    let Some(connected) = client_state.connected_server.clone() else {
                        eprintln!("Connect to a server first!");
                        continue;
                    };
                    if client_state.username.is_none() || client_state.reciever_username.is_none() {
                        eprintln!("malformed input");
                        continue;
                    }

                    let command = SendCommand { 
                        message : Some(format!("\"{}\"", input.trim())),
                        send_username : None,
                        recv_username : None,
                        server_uri : None
                    };
                    let Some(body) = command.get_request(&client_state) else {
                        eprintln!("malformed input");
                        continue;
                    };

                    Some(request_handler::Request { body : body, server_uri: connected })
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
                    quit(&mut sender_channel).await;
                    None
                },

                _ => {
                    eprintln!("Please enter a proper command");
                    continue;
                }
            };

            let Some(command) = cmd else {
                continue;
            };
            if let Err(e) = sender_channel.send(command).await {
                eprintln!("[Sync Command Sender] Send error: {:?}", e);
            }
        }
    })
}


/// Gets a command from the user, and parses it into a `CommandType`.
/// See [`crate::commands::Command`]
///
/// # Input Usage
/// - `send {message} to {reciever_username} as {sender_username} using {server_ur}`
/// - `register as {username} at server`
/// - `QUIT`
pub async fn get_command<'a>(
    input: &mut String,
    stdout: &mut tokio::io::Stdout,
    stdin: &mut tokio::io::BufReader<tokio::io::Stdin>,
    prompt : &str
) -> commands::Command {
    write_input_to_buffer(stdout, stdin, prompt, input).await;

    let mut fields : Vec<String> = vec![];
    let mut current_contained = String::new();
    let mut in_quotes = false;
    let mut last_char : char = '\0';

    for chunk in input.split_whitespace() {
        for c in chunk.chars() {
            if c == '"' && last_char != '\\' {
                in_quotes = !in_quotes;
            }
            last_char = c;
        }

        if !current_contained.is_empty() {
            current_contained.push(' ');
        }
        current_contained.push_str(chunk);

        if !in_quotes {
            fields.push(current_contained);
            current_contained = String::new();
        }
    }

    let fields = fields.iter().map(|item| item.as_str()).collect();
    parse_command(fields)
}


/// Parses a vector of command fields and returns a command enum. See [`crate::commands::CommandType`]
fn parse_command(fields: Vec<&str>) -> commands::Command {
    match fields.as_slice() {
        [
            "send", message, "to", recv_username, "using", server_uri,
        ] => Command::SendToUserUsingServer(commands::SendCommand {
            message: Some(message.to_string()),
            recv_username: Some(recv_username.to_string()),
            server_uri: Some(server_uri.to_string()),
            send_username: None,
        }),
        ["send", message, "to", recv_username] => {
            Command::SendToUser(commands::SendCommand {
                message: Some(message.to_string()),
                recv_username: Some(recv_username.to_string()),
                server_uri : None,
                send_username: None
            })
        },
        ["register", "as", username] => {
            Command::RegisterAsUser(
                commands::RegisterCommand {
                    username: username.to_string(),
                    server_uri: None
                }
            )
        }, 
        ["connect", "to", server_uri] => {
            Command::ConnectToServer(server_uri.to_string())
        }
        ["chat", "with", username] => {
            Command::OpenUserConversation(username.to_string())
        }
        ["close", "chat"] => {
            Command::CloseConversation
        }
        ["QUIT"] => Command::Quit,
        _ => Command::PossibleMessage,
    }
}

/// Handles any invalid input given by the user
pub fn handle_invalid_input(error: std::io::Error) {
    // this should do more later on

    match error.kind() {
        std::io::ErrorKind::InvalidInput => {
            eprintln!(
                "Error: Invalid socket adress (Invalid Input). An invalid IP adress was given."
            );
            eprint!("Full Error: {error:?}")
        }
        _ => eprintln!("Error of kind {}: {}", error.kind(), error),
    }
}

/// Writes user input to a mutable string, taking in a prompt and an async stdout
pub async fn write_input_to_buffer(
    stdout: &mut tokio::io::Stdout,
    stdin: &mut tokio::io::BufReader<tokio::io::Stdin>,
    prompt: &str,
    buffer: &mut String,
) {
    stdout
        .write_all(prompt.as_bytes())
        .await
        .expect("Failed write while giving input prompt!");
    stdout
        .flush()
        .await
        .expect("Failed flush while getting input");
    stdin
        .read_line(buffer)
        .await
        .expect("Failed to recieve input");
}
