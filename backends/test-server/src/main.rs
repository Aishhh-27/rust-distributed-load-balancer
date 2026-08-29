use std::env;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = env::var("PORT").unwrap_or_else(|_| "8001".to_string());
    let name = env::var("BACKEND_NAME").unwrap_or_else(|_| "backend".to_string());

    let delay_ms: u64 = env::var("DELAY_MS")
        .unwrap_or_else(|_| "0".to_string())
        .parse()
        .unwrap_or(0);

    let address = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&address).await?;

    println!("{name} listening on {address}");

    if delay_ms > 0 {
        println!("{name} artificial delay: {delay_ms}ms");
    }

    loop {
        let (mut socket, peer) = listener.accept().await?;
        let name = name.clone();

        tokio::spawn(async move {
            let mut buffer = [0u8; 1024];

            match socket.read(&mut buffer).await {
                Ok(0) => {}

                Ok(_) => {
                    if delay_ms > 0 {
                        sleep(Duration::from_millis(delay_ms)).await;
                    }

                    let response = format!("Hello from {name}\n");

                    if let Err(error) =
                        socket.write_all(response.as_bytes()).await
                    {
                        eprintln!(
                            "Failed to send response to {peer}: {error}"
                        );
                    }
                }

                Err(error) => {
                    eprintln!(
                        "Connection error from {peer}: {error}"
                    );
                }
            }
        });
    }
}
