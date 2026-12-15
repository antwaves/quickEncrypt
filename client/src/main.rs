use client::{request_handler, user_interface};
use fibre::{spsc, mpsc};


fn main() {
    tokio::runtime::Runtime::new().unwrap().block_on(run());
}

async fn run() {
    let (command_producer, command_consumer) = spsc::bounded_async(3);
    let (log_producer, log_consumer) = mpsc::bounded_async(3);

    let conn_thread = request_handler::get_connect_thread(command_consumer, log_producer.clone());
    let input_thread = user_interface::get_input_thread(command_producer, log_producer, log_consumer);

    conn_thread.await.unwrap();
    input_thread.await.unwrap();
}
