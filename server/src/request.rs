/// Contains any information needed to route a request
#[derive(Debug)]
pub struct Message<'a> {
    pub user: &'a str,
    pub message: &'a str,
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

/// Contains any information needed to register / update a user
#[derive(Debug)]
pub struct UserInfo<'a> {
    pub username: &'a str,
    pub sock_addr: &'a std::net::SocketAddr,
}

/// Describes actions the server can take in response to a client's request.
#[derive(Debug)]
pub enum Action<'a> {
    RegisterUser(UserInfo<'a>),
    UpdateUser(UserInfo<'a>),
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
pub fn get_action_from_request<'a>(
    buffer: &'a Vec<&'a str>,
    sock_addr: &'a std::net::SocketAddr,
) -> Action<'a> {
    match buffer.as_slice() {
        ["SEND", user, message] => Action::SendMessageToUser(Message { user, message }),
        ["REGISTER", username] => Action::RegisterUser(UserInfo {
            username: *username,
            sock_addr,
        }),
        _ => Action::None,
    }
}
