use std::collections::HashMap;
use crate::request;

/// the store of user information minimally needed to route requests
#[derive(Debug)]
pub struct UserStore { // should eventually become a database
    users : HashMap<String, String>
}


impl UserStore{ 
    pub fn new() -> UserStore {
        UserStore { users : HashMap::new() }
    }

    pub fn register_user(self : &mut Self, user_info : request::UserInfo) -> Result<(), String> {
        self.users.insert(user_info.username.to_string(), user_info.ip_addr.to_string());
        Ok(())
    }

    pub fn get_user_ip(self : &Self, username : &str) -> Option<&String> {
        self.users.get(username)
    }
}
