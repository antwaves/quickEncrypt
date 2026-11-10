use client::{commands::{self, quit}, user_interface};


#[tokio::main]
async fn main() {
    loop {
        match user_interface::get_command() {
            commands::CommandType::SendToUserUsingServer(command_message) => {
                let result = commands::send_to_user_using_server(command_message).await;
                match result {
                    Ok(()) => println!("Sent sucessfully!"),
                    Err(e) => user_interface::handle_invalid_input(e),
                }

            },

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
}

