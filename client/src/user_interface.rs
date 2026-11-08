use std::io;
use std::io::Write;

use crate::commands;

/// Writes user input to a mutable string, taking in a prompt 
pub fn write_input(prompt : &str, result : &mut String) {
    print!("{prompt}");
    io::stdout().flush().expect("flush failed");
    io::stdin().read_line(result).expect("input failed");
}

/// Parses a vector of command fields and returns a command enum
pub fn parse_command(fields : Vec<&str>) -> commands::CommandType {
    match fields.as_slice() {
            ["send", message, "to", username, "using", server_ip] => {
                commands::CommandType::SendToUserUsingServer(
                    commands::SendCommand {
                        message :message.to_string(), 
                        username : username.to_string(), 
                        server_ip : server_ip.to_string()
                    }
                )
            },
            _ => {
                commands::CommandType::Unknown
            }
    }
}

pub fn get_command<'a>() -> commands::CommandType {
    let input = &mut String::new();
    write_input("Enter", input);

    let fields : Vec<&str> = input.trim()
        .split_whitespace()
        .collect();

    parse_command(fields)
}
