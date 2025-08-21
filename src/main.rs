use std::env;
mod client;
mod server;
#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() <= 2 {
        eprintln!("Usage: cargo run -- <server/client>");
        return;
    }
    match args[1].as_str() {
        "client" => client::run().await,
        "server" => server::run().await,
        _ => println!("Usage: cargo run -- <client/server>"),
    }
}
