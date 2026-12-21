//! # User Read
//! This module handles reading and parsing user input while also accepting log/server messages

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
    message_channel: &mut mpsc::BoundedAsyncReceiver<String>,
) -> commands::Command {
    read_line_with_messages(stdout, stdin, prompt, input, message_channel).await;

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

/// Writes user input to a mutable string, while also printing logs
async fn read_line_with_messages<O, I>(
    out: &mut O,
    input: &mut I,
    prompt: &str,
    buffer: &mut String,
    message_channel: &mut mpsc::BoundedAsyncReceiver<String>
)
where
    O: AsyncWriteExt + Unpin,
    I: AsyncBufReadExt + Unpin,
{
    loop {
        out
            .write_all(prompt.as_bytes())
            .await
            .expect("failed to write");
        out
            .flush()
            .await
            .expect("failed to flush");

        tokio::select! {
            Ok(msg) = message_channel.recv() => {
                let parsed = parse_message(msg);
                let output = format!("{CLEAR_LINE}{parsed}\n");
                out.write_all(output.as_bytes()).await.expect("failed to write");
                out.flush().await.expect("failed to flush");
            }

            line = input.read_line(buffer) => {
                line.expect("failed to recv input");
                break; 
            }
        };
    }
}

fn parse_message(msg : String) -> String {
    if !msg.contains("\n\n") { // every server thingy should end with this
        return msg;
    }
    let fields : Vec<_> = msg.trim().lines().collect();

    match fields.as_slice() {
        ["SEND", _, "FROM", send_username, msg] => {
            let mut m = msg.chars();
            m.next();
            m.next_back();
            format!("{} : {}", send_username, m.as_str())
        },
        ["SERVER", msg] => {
            format!("SERVER | {msg}\n")
        }
        _ => {
            msg
        }
    }
}
