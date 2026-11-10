pub enum Action { 
    RegisterUser,
    SendMessageToUser,
    Error,
    None
}

pub fn get_action_from_request(buffer : &Vec<String>) -> Action {
    match buffer {
        _ => Action::None
    }
}
