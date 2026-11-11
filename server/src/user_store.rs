use std::collections::HashMap;
use crate::request;

/// the store of user information minimally needed to route requests
#[derive(Debug)]
pub struct UserStore { // should eventually become a database
    users : HashMap<String, String>
}


impl UserStore{ 
    pub fn register_user(self : &Self, user_info : request::UserInfo) {
        
    }
}