use client::{request_handler, user_interface};
use fibre::spsc;


fn main() {
    tokio::runtime::Runtime::new().unwrap().block_on(run());
}

async fn run(){
    let (producer, consumer) = spsc::bounded_async(3);

    let conn_thread = request_handler::get_connect_thread(consumer);
    let input_thread = user_interface::get_input_thread(producer);
    
    conn_thread.await.unwrap();
    input_thread.await.unwrap();
}
