use tokio::io::{AsyncBufReadExt, BufReader};

use crate::request;
use crate::route;

/// takes a stream, reads it, and runs the necessary action based on the request
pub async fn respond_to_stream<'a>(reader : &mut tokio::net::tcp::ReadHalf<'a>) -> std::io::Result<()>  {
    let mut str_buf = String::new();
    
    let buffer = accept_sock_stream(&mut str_buf, reader).await;
    let buf_as_vec : &Vec<&str> = &(
        buffer.iter()
        .map(|s| s.as_str())
        .collect()
    );

    println!("{buffer:?}");

    let a = request::get_action_from_request(buf_as_vec);

    println!("{a:?}");
    match a {
        request::Action::SendMessageToUser(msg) => {
            println!("{msg:?}");
            route::route_msg(msg);
        },
        _ => {
            ()
        }
    }

    Ok(())
}


/// Takes a buffer string, consumes a socket stream and returns the buffer as a split vector
async fn accept_sock_stream<'a>(input_buf : &'_ mut String, reader :  &mut tokio::net::tcp::ReadHalf<'a>) -> Vec<String> {
    let mut reader = BufReader::new(reader); 
    let mut out_buf = Vec::new();


    while let Ok(b_read) = reader.read_line(input_buf).await {
        if input_buf.trim().is_empty() || b_read == 0 { 
            break;
        }

        out_buf.push(input_buf.trim().to_string()); // is this slow? yes. I don't care
        input_buf.clear();
    }

    out_buf
}
