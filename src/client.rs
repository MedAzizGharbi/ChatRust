use futures_util::{SinkExt, StreamExt};
use tokio::io::{self, AsyncBufReadExt};
use tokio::select;
use tokio_tungstenite::connect_async;
pub async fn run() {
    let url = "ws://127.0.0.1:6789";
    let (ws_stream, _) = connect_async(url).await.expect("Failed to connect");
    println!("Connected to server (press <C-c) to quit");
    let (mut write, mut read) = ws_stream.split();
    let stdin_task = tokio::spawn(async move {
        let mut stdin = io::BufReader::new(io::stdin()).lines();
        while let Ok(Some(line)) = stdin.next_line().await {
            if line.trim().is_empty() {
                continue;
            }
            if let Err(e) = write.send(line.into()).await {
                eprintln!("Failed to send the message : {}", e);
            }
        }
    });
    let server_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = read.next().await {
            println!("Received back: {}", msg);
        }
    });
    select! {
        _ = stdin_task => (),
        _ = server_task => (),
    }
}
