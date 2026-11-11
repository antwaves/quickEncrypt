use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::request;

/// the store of user information minimally needed to route requests
#[derive(Debug, Clone)]
pub struct UserStore {
    // should eventually become a database
    users: Arc<std::sync::Mutex<HashMap<String, String>>>,
}

impl UserStore {
    pub fn new() -> Self {
        Self {
            users: Arc::new(Mutex::new(HashMap::<String, String>::new())),
        }
    }

    pub fn register_user(self: &Self, user_info: request::UserInfo) -> Result<(), String> {
        let mut user_map = self.users.lock().unwrap();
        user_map.insert(
            user_info.username.to_string(),
            user_info.sock_addr.to_string(),
        );
        println!(
            "Registered {} as {}",
            user_info.sock_addr.to_string(),
            user_info.username
        );
        println!("{:?}", user_map);
        Ok(())
    }

    pub fn get_user_socket(self: &Self, username: &str) -> Option<String> {
        let user_map = self.users.lock().unwrap();
        user_map.get(username).cloned()
    }
}
