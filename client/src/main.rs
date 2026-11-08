use client::{commands, user_interface};

#[tokio::main]
async fn main() {
    match user_interface::get_command() {
        commands::CommandType::SendToUserUsingServer(command_message) => {
            let result = commands::send_to_user_using_server(command_message).await;
            match result {
                Ok(()) => println!("Sent sucessfully!"),
                Err(e) => println!("Exited with err {e}")
            }

        },
        _ => {
            println!("Please enter a proper command")
            
        }
    }
}
