// The CLI runs the bridge until it exits or Ctrl+C cancels it. The callback
// prints the URL only after the bridge has checked both HCU tools.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if windows_skydive::indicators::renderer_mode() {
        return Ok(());
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    let network = match args.as_slice() {
        [] => "local".into(),
        [flag] if flag == "--local" => "local".into(),
        [flag] if flag == "--list-adapters" => {
            for a in windows_skydive::network::adapters()? {
                println!("{}  {}  {}", a.id, a.name, a.ip);
            }
            return Ok(());
        }
        [flag, id] if flag == "--adapter" => id.clone(),
        [flag, address] if flag == "--listen" => format!("custom:{address}"),
        _ => anyhow::bail!(
            "Usage: windows-skydive [--local | --list-adapters | --adapter <ID> | --listen <IPv4-or-hostname>]"
        ),
    };
    tokio::select! {
    r=windows_skydive::run(network, |url, hosts|println!("Listening at {url}. Press Escape to stop.\nAccepted hosts: {hosts}"))=>r,
    _=tokio::signal::ctrl_c()=>Ok(())
    }
}
