use std::sync::Arc;
use std::{eprintln, format, println};
use tokio::sync::Mutex;
use tokio::{io::AsyncWriteExt, net::TcpStream};

use crate::structure::data::Redis;

pub async fn handle_client(user_command: String, socket: &mut TcpStream, redis: Arc<Mutex<Redis>>) {
    let user_command: Vec<String> = user_command.trim().split(" ").map(str::to_string).collect();
    println!("User Command : {:?}", user_command);
    match user_command[0].as_str() {
        // KEY MANAGEMENT
        "PING" => {
            if let Err(e) = socket.write_all(b"PONG\n").await {
                eprintln!("Socket write error: {}", e);
            } 
            
        }
        "EXISTS" => println!("PONG"),
        "DEL " => println!("PONG"),
        "EXPIRE" => println!("PONG"),
        "TTL " => println!("PONG"),

        // STRING and NUMBER
        "SET" => {
            let mut redis = redis.lock().await;
            let _result = redis.insert_data(user_command[1].clone(), user_command[2].clone());
            if let Err(result) = socket.write_all(b"Data Inserted Successfully\n").await {
                eprintln!("Socket write error: {}", result);
            }
        },
        "GET" => {
            println!("Inside GEt");
            let mut redis = redis.lock().await;
            let result = redis.get_data(user_command[1].clone());
            match result {
                Ok(value) => {
                    if let Err(result) = socket.write_all(format!( "{}\n",value).as_bytes()).await {
                        eprintln!("Socket write error: {}", result);
                    }
                },
                Err(e) =>{
                    if let Err(result) = socket.write_all(format!("{}\n",e).as_bytes()).await {
                        eprintln!("Socket write error: {}", result);
                    }
                }
            }

        },
        "MGET" => println!("PONG"),
        "INCR" => println!("PONG"),
        "DECR" => println!("PONG"),

        // Hashes
        "HSET" => println!("PONG"),
        "HGET" => println!("PONG"),
        "HGETALL" => println!("PONG"),
        "HDEL" => println!("PONG"),

        // LIST
        "LPUSH" => println!("PONG"),
        "RPUSH" => println!("PONG"),
        "LPOP" => println!("PONG"),
        "RPOP" => println!("PONG"),
        "LRANGE" => println!("PONG"),

        _ => eprintln!("Worng COmmand : {}", user_command[0]),
    }

}
