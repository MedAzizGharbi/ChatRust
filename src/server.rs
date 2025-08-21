use futures_util::{SinkExt, StreamExt};
pub use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tungstenite::Message;

pub async fn run() {
    let listener = TcpListener::bind("127.0.0.1:6789").await.unwrap();
    println!("Server started on 127.0.0.1:6789");
    while let Ok((stream, addr)) = listener.accept().await {
        tokio::spawn(async move {
            println!("user connected : {}", addr);
            let ws_stream = accept_async(stream).await.unwrap();
            let (mut write, mut read) = ws_stream.split();
            while let Some(Ok(msg)) = read.next().await {
                println!("Received: {} from addr : {}", msg, addr);
                let m = Message::text("Hello from the server");
                if let Err(e) = write.send(m).await {
                    eprintln!("Failed to send : {}", e);
                    break;
                }
            }
        });
    }
}
