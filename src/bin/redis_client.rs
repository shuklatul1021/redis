use Redis::parser;
use std::io;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Server Is listening On PORT : {}", 3000);

    loop {
        let (mut socket, addr) = listener.accept().await?;
        println!("Client Connected : {:?}", addr);

        tokio::spawn(async move {
            let mut buffer = [0u8; 1024];
            loop {
                match socket.read(&mut buffer).await {
                    Ok(0) => {
                        println!("Client disconnected: {:?}", addr);
                        break;
                    }
                    Ok(n) => {
                        println!("Number Of Byte Recived : {}", n);
                        println!("{:?}", &buffer[..n]);

                        let client_message = String::from_utf8_lossy(&buffer[..n]).into_owned();
                        print!("The Real Message : {}", client_message);
                        parser::handle_client::handle_client(client_message, &mut socket).await;
                    }
                    Err(e) => {
                        println!("Error : {}", e);
                        break;
                    }
                }
            }
        });
    }
}
