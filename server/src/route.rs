use crate::request::Message;
use crate::user_store::UserStore;

pub fn route_msg(msg: Message, user_store : &UserStore) {
    println!("{} {}", msg.without_quotes(), msg.user);
}
