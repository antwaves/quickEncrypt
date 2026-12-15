//! # User Read
//! This module handles reading and parsing user input

use crate::commands::{self, Command};
use fibre::mpsc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

const CLEAR_LINE : &'static str = "\r\x1b[2K";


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
    prompt : &str,
    log_channel : &mut mpsc::BoundedAsyncReceiver<String>
) -> commands::Command {
    write_input_to_buffer(stdout, stdin, prompt, input, log_channel).await;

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
        ] => Command::SendToUserUsingServer(commands::SendCommandBuilder {
            message: Some(message.to_string()),
            recv_username: Some(recv_username.to_string()),
            server_uri: Some(server_uri.to_string()),
            send_username: None,
        }),
        ["send", message, "to", recv_username] => {
            Command::SendToUser(commands::SendCommandBuilder {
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

/// Writes user input to a mutable string, taking in a prompt and an async stdout
async fn write_input_to_buffer(
    stdout: &mut tokio::io::Stdout,
    stdin: &mut tokio::io::BufReader<tokio::io::Stdin>,
    prompt: &str,
    buffer: &mut String,
    log_channel : &mut mpsc::BoundedAsyncReceiver<String>
) {
    loop {
        stdout
            .write_all(prompt.as_bytes())
            .await
            .expect("failed to write");
        stdout
            .flush()
            .await
            .expect("failed to flush");

        tokio::select! {
            Ok(log) = log_channel.recv() => {
                let output = format!("{CLEAR_LINE}{log}\n");
                stdout.write_all(output.as_bytes()).await.expect("failed to write");
                stdout.flush().await.expect("failed to flush");
            }

            line = stdin.read_line(buffer) => {
                line.expect("failed to recv input");
                break; 
            }
        };
    }
}
