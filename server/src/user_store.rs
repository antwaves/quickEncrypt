use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// the store of user information minimally needed to route requests
#[derive(Debug, Clone)]
pub struct UserStore {
    // should eventually become a database
    users: Arc<std::sync::Mutex<HashMap<String, Arc<tokio::sync::mpsc::Sender<String>>>>>,
}

impl UserStore {
    pub fn new() -> Self {
        Self {
            users: Arc::new(Mutex::new(HashMap::<
                String,
                Arc<tokio::sync::mpsc::Sender<String>>,
            >::new())),
        }
    }

    pub fn register_user(
        self,
        username: &str,
        message_sender: &tokio::sync::mpsc::Sender<String>,
    ) -> Result<(), String> {
        let mut user_map = self.users.lock().unwrap();
        user_map.insert(username.to_string(), Arc::new(message_sender.clone()));
        println!("Connected message sender to {username}");
        println!("{:?}", user_map);
        Ok(())
    }

    pub async fn get_user_channel(
        &self,
        username: &str,
    ) -> Option<Arc<tokio::sync::mpsc::Sender<String>>> {
        let user_map = self.users.lock().unwrap();
        user_map.get(username).cloned()
    }
}

impl Default for UserStore {
    fn default() -> Self {
         Self::new()
    }
}
