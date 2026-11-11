use crate::request::{Message};


pub fn route_msg(msg : Message) {
    println!("{} {}", msg.without_quotes(), msg.user);
}
