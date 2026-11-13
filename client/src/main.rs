use client::{commands::{self, quit}, user_interface};
use fibre::spsc;


#[tokio::main]
async fn main() {
    tokio::runtime::Runtime::new().unwrap().block_on(run());
}

async fn run(){
    let input_thread =  user_interface::get_input_thread();
    input_thread.await.unwrap();
}
