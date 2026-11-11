use std::io::{self, Write};

use crate::commands;

/// Writes user input to a mutable string, taking in a prompt 
pub fn write_input(prompt : &str, result : &mut String) {
    print!("{prompt}");
    io::stdout().flush().expect("flush failed");
    io::stdin().read_line(result).expect("input failed");
}

/// Parses a vector of command fields and returns a command enum. See [`crate::commands::CommandType`]
fn parse_command(fields : Vec<&str>) -> commands::CommandType {
    match fields.as_slice() {
        ["send", message, "to", username, "using", server_ip] => {
            commands::CommandType::SendToUserUsingServer(
                commands::SendCommand {
                    message : message.to_string(), 
                    username : username.to_string(), 
                    server_ip : server_ip.to_string()
                }
            )
        },
        ["register", "as", username, "at", server_ip] => {
            commands::CommandType::RegisterAsUser(
                commands::RegisterCommand {
                    username : username.to_string(),
                    server_ip : server_ip.to_string()
                }
            )
        },
        ["QUIT"] => {
            commands::CommandType::Quit
        },
        _ => {
            commands::CommandType::Unknown
            }
    }
}

/// Handles any invalid input given by the user
pub fn handle_invalid_input(error : std::io::Error) {
    // this should do more later on

    match error.kind() {
        std::io::ErrorKind::InvalidInput => {
            eprintln!("Error: Invalid socket adress (Invalid Input). An invalid IP adress was given.");
            eprint!("Full Error: {error:?}")
        },
        _ => eprintln!("Error of kind {}: {}", error.kind(), error)
    }
}


/// Gets a command from the user, and parses it into a `CommandType`.
/// See [`crate::commands::CommandType`]
/// 
/// # Input Usage
/// - `send {message} to {username} using {server_ip}`
/// - `QUIT`
pub fn get_command<'a>() -> commands::CommandType {
    let input = &mut String::new();
    write_input("Enter: ", input);

    let fields : Vec<&str> = input.trim()
        .split_whitespace()
        .collect();

    parse_command(fields)
}
