use client::{commands::{self, quit}, user_interface};


#[tokio::main]
async fn main() {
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
}


