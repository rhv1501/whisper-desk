use anyhow::Result;
use futures_util::StreamExt;
use zbus::{proxy, Connection};

#[proxy(
    interface = "org.whisperdesk.GnomeBridge",
    default_service = "org.whisperdesk.GnomeBridge",
    default_path = "/org/whisperdesk/GnomeBridge"
)]
trait GnomeBridge {
    fn ping(&self) -> zbus::Result<String>;

    #[zbus(signal)]
    fn shortcut_triggered(&self, action: &str) -> zbus::Result<()>;
}

#[tokio::main]
async fn main() -> Result<()> {
    let conn = Connection::session().await?;
    let proxy = GnomeBridgeProxy::new(&conn).await?;

    match proxy.ping().await {
        Ok(reply) => println!("Connected to GNOME extension: {}", reply),
        Err(e) => {
            eprintln!("Warning: Could not Ping extension yet ({}). Make sure it is enabled.", e);
        }
    }

    let mut stream = proxy.receive_shortcut_triggered().await?;
    println!("Listening for <Super><Alt>d shortcut events... Press Ctrl+C to exit.");

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                println!("Exiting.");
                break;
            }
            Some(signal) = stream.next() => {
                let args = signal.args()?;
                println!("ShortcutTriggered received! action={}", args.action());
            }
        }
    }
    Ok(())
}

