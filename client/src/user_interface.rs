use std::{io::{self, Write}};
use crate::{commands::{self, quit}, user_interface};

/// Returns a handle to an input thread, which parses user input and sends it to a websocket thread
pub fn get_input_thread() -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let input = &mut String::new();

            match user_interface::get_command(input) {
                commands::CommandType::SendToUserUsingServer(command_message) => {
                    let result = commands::send_to_user_using_server(command_message).await;
                    match result {
                        Ok(()) => println!("Sent sucessfully!"),
                        Err(e) => user_interface::handle_invalid_input(e),
                    }

                },

                commands::CommandType::RegisterAsUser(user_info) => {
                    let result = commands::register_as_user_at_server(user_info).await;
                    match result {
                        Ok(()) => println!("Registered sucessfully!"),
                        Err(e) => user_interface::handle_invalid_input(e),
                    }
                }
                
                commands::CommandType::Quit => {
                    let _ = quit();
                    break;
                }
                _ => {
                    println!("Please enter a proper command")
                    
                }
            }

            println!();
        }
    })
}

/// Parses a vector of command fields and returns a command enum. See [`crate::commands::CommandType`]
fn parse_command(fields : Vec<&str>) -> commands::CommandType<'_> {
    match fields.as_slice() {
        ["send", message, "to", username, "using", server_ip] => {
            commands::CommandType::SendToUserUsingServer(
                commands::SendCommand {message, username,server_ip}
            )
        },
        ["register", "as", username, "at", server_ip] => {
            commands::CommandType::RegisterAsUser(
                commands::RegisterCommand { username, server_ip }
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

/// Gets a command from the user, and parses it into a `CommandType`.
/// See [`crate::commands::CommandType`]
/// 
/// # Input Usage
/// - `send {message} to {username} using {server_ip}`
/// - `QUIT`
pub fn get_command<'a>(input : &mut String) -> commands::CommandType<'_> {
    write_input("Enter: ", input);

    let fields : Vec<&str> = input.trim()
        .split_whitespace()
        .collect();

    parse_command(fields)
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


/// Writes user input to a mutable string, taking in a prompt 
pub fn write_input(prompt : &str, result : &mut String) {
    print!("{prompt}");
    io::stdout().flush().expect("flush failed");
    io::stdin().read_line(result).expect("input failed");
}
