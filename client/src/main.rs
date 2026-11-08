use client::{commands, user_interface};

fn main() {
    match user_interface::get_command() {
        commands::CommandType::SendToUserUsingServer(command_message) => commands::send_to_user_using_server(command_message),
        _ => println!("Please enter a proper command")
    }
}
