use std::io::{self, Write};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

fn display_redis_cli_details() {
    println!("Welcome In Redis Client Server");
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let stream = TcpStream::connect("127.0.0.1:3000").await?;
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    let mut input = String::new();
    display_redis_cli_details();
    loop {
        print!("$: ");
        io::stdout().flush()?;
        input.clear();
        io::stdin().read_line(&mut input)?;

        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed == "exit" || trimmed == "quit" {
            break;
        }

        writer
            .write_all(format!("{}\n", trimmed).as_bytes())
            .await?;

        let mut response = String::new();
        reader.read_line(&mut response).await?;
        print!("{}", response);
    }
    Ok(())
}
