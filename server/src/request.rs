pub enum Action { 
    RegisterUser,
    SendMessageToUser,
    Error,
    None
}

pub fn get_action_from_request(buffer : &Vec<&str>) -> Action {
    match buffer.as_slice() {
        _ => Action::None
    }
}
