#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tokio::select! {
    r=windows_skydive::run(|url|println!("Listening at {url}. Press Escape to stop."))=>r,
    _=tokio::signal::ctrl_c()=>Ok(())
    }
}
