// The CLI runs the bridge until it exits or Ctrl+C cancels it. The callback
// prints the URL only after the bridge has checked both HCU tools.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if windows_skydive::indicators::renderer_mode() {
        return Ok(());
    }
    tokio::select! {
    r=windows_skydive::run(|url|println!("Listening at {url}. Press Escape to stop."))=>r,
    _=tokio::signal::ctrl_c()=>Ok(())
    }
}
