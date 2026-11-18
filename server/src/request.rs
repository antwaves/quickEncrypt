/// Contains any information needed to route a request
#[derive(Debug)]
pub struct Message<'a> {
    pub recv_user: &'a str,
    pub message: &'a str,
    pub send_user: &'a str
}

impl Message<'_> {
    /// Returns a version of the message without surrounding quotes
    /// (the quotes are there in the first place to prevent accidental trimming)
    pub fn without_quotes(self: &Self) -> &str {
        let mut chars = self.message.chars();
        chars.next();
        chars.next_back();
        chars.as_str()
    }
}

/// Describes actions the server can take in response to a client's request.
#[derive(Debug)]
pub enum Action<'a> {
    RegisterUser(&'a str),
    UpdateUser(&'a str),
    SendMessageToUser(Message<'a>),
    Error(ServerErrors),
    None,
}

#[derive(Debug)]
pub enum ServerErrors {
    BadCommand,
    FailedToSend, // do not tell whether or not a user failed to exist
    NeedToRegister,
}

/// Parses a client's request, and takes an action in response
pub fn get_action_from_request<'a>(buffer: &'a Vec<&'a str>) -> Action<'a> {
    match buffer.as_slice() {
        ["SEND", recv_user, message, "FROM", send_user] => Action::SendMessageToUser(Message { recv_user, message, send_user }),
        ["REGISTER", username] => Action::RegisterUser(*username),
        _ => Action::None,
    }
}
