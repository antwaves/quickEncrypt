pub struct Message {
    pub user : String,
    pub message : String
}

pub enum Action { 
    RegisterUser,
    SendMessageToUser(Message),
    Error,
    None
}

pub fn get_action_from_request(buffer : &Vec<&str>) -> Action {
    match buffer.as_slice() {
        ["SEND", user, message] => {
            Action::SendMessageToUser(
                Message {
                    user : user.to_string(), 
                    message : message.to_string()
                })
        },
        _ => Action::None
    }
}
