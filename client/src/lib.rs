//! # Client
//! This crate contains everything needed to connect to a quickEncrypt server.
//!
//! Usage
//! ```
//! use client::{request_handler, user_interface};
//! use fibre::spsc;
//!
//! async fn run() {
//!     let (producer, consumer) = spsc::bounded_async(3);
//!
//!     // will wait on parsed user input, pass it to a webserver, and listen for responses
//!     // will attempt to reconnect to disconnected servers, and currently can't connect to more than one at a time
//!     let conn_thread = request_handler::get_connect_thread(consumer);
//!
//!     // will asynchronously listen for user input (to avoid blocking the websocket)
//!     // parse it, and send it to the connection thread
//!     let input_thread = user_interface::get_input_thread(producer);
//!
//!     conn_thread.await.unwrap();
//!     input_thread.await.unwrap();
//! }
//! // run with tokio::runtime::Runtime::new().unwrap().block_on(run());
//! // can only communicate with anyone with a quickEncrypt server also running
//! ```

pub mod commands;
pub mod request_handler;
pub mod user_interface;
pub mod user_read;  