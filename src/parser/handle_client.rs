use tokio::{io::AsyncWriteExt, net::TcpStream};

use crate::structure::data::Redis;

pub async fn handle_client(_user_data: String, socket: &mut TcpStream) {
    let mut redis = Redis::new();
    let result = redis.insert_data(String::from("Hellow"), String::from("Heloow"));
    match result {
        Ok(data) => {
            if let Err(e) = socket.write_all(b"Data Inserted Successfully\n").await {
                eprintln!("Socket write error: {}", e);
                return;
            }
            redis.display_hash();
        }
        Err(e) => {
            let message = format!("Error : {}\n", e);
            if let Err(write_error) = socket.write_all(message.as_bytes()).await {
                eprintln!("Socket write error: {}", write_error);
                return;
            }
            eprintln!("Error : {}", e)
        }
    }
}
