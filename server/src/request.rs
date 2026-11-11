#[derive(Debug)]
pub struct Message<'a> {
    pub user : &'a str,
    pub message : &'a str
}


impl Message<'_> { 
    pub fn without_quotes(self : &Self) -> &str {
        let mut chars = self.message.chars();
        chars.next();
        chars.next_back();
        chars.as_str()
    }

}

#[derive(Debug)]
pub enum Action<'a> { 
    RegisterUser,
    SendMessageToUser(Message<'a>),
    Error,
    None
}

pub fn get_action_from_request<'a>(buffer : &'a Vec<&'a str>) -> Action<'a> {
    match buffer.as_slice() {
        ["SEND", user, message] => {
            Action::SendMessageToUser(Message {user, message})
        },
        _ => Action::None
    }
}
