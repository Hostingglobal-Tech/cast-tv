// cast-tv - Chromecast / Google Cast sender
//
// Usage:
//   cast-tv discover                       # discover Chromecast devices via mDNS
//   cast-tv url --host 192.168.1.10 --url https://example.com
//   cast-tv image --host 192.168.1.10 --url https://example.com/x.jpg
//   cast-tv stop --host 192.168.1.10
//
// Network notes:
//   - Chromecast must be reachable on the local LAN, usually port 8009.
//   - Tailscale can reach the control host, but Chromecast discovery/playback
//     itself generally needs the same LAN.
//   - If mDNS discovery fails, pass the Cast device IP with --host.

use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use std::time::Duration;

#[derive(Parser)]
#[command(
    name = "cast-tv",
    version = "0.1.0",
    about = "Send URL, image, or video to Chromecast / Google Cast devices"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Discover Chromecast devices with mDNS on the local LAN.
    Discover {
        /// Discovery timeout in seconds.
        #[arg(short, long, default_value_t = 8)]
        timeout: u64,
    },
    /// Cast a web page URL.
    Url {
        #[arg(short, long)]
        host: String,
        #[arg(short, long, default_value_t = 8009)]
        port: u16,
        #[arg(short, long)]
        url: String,
    },
    /// Cast an image URL.
    Image {
        #[arg(short, long)]
        host: String,
        #[arg(short, long, default_value_t = 8009)]
        port: u16,
        #[arg(short, long)]
        url: String,
    },
    /// Cast a video URL.
    Video {
        #[arg(short, long)]
        host: String,
        #[arg(short, long, default_value_t = 8009)]
        port: u16,
        #[arg(short, long)]
        url: String,
        #[arg(long, default_value = "video/mp4")]
        mime: String,
    },
    /// Stop current Cast sessions on the device.
    Stop {
        #[arg(short, long)]
        host: String,
        #[arg(short, long, default_value_t = 8009)]
        port: u16,
    },
}

fn discover(timeout_sec: u64) -> Result<()> {
    use mdns_sd::{ServiceDaemon, ServiceEvent};
    let mdns = ServiceDaemon::new()?;
    let service = "_googlecast._tcp.local.";
    let receiver = mdns.browse(service)?;

    println!("[cast-tv] browsing '{}' for {}s", service, timeout_sec);
    let deadline = std::time::Instant::now() + Duration::from_secs(timeout_sec);
    let mut found = 0;
    while std::time::Instant::now() < deadline {
        match receiver.recv_timeout(Duration::from_secs(1)) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                let host = info.get_hostname();
                let addrs: Vec<_> = info.get_addresses().iter().collect();
                let port = info.get_port();
                let name = info.get_fullname();
                println!(
                    "  {} -> host={} port={} addrs={:?}",
                    name, host, port, addrs
                );
                found += 1;
            }
            Ok(_) => {}
            Err(_) => continue,
        }
    }
    if found == 0 {
        println!("  no Chromecast devices found by mDNS; pass --host manually if needed");
    }
    let _ = mdns.shutdown();
    Ok(())
}

fn cast_media(host: &str, port: u16, url: &str, mime: &str) -> Result<()> {
    use rust_cast::channels::media::{Media, StreamType};
    use rust_cast::channels::receiver::CastDeviceApp;
    use rust_cast::CastDevice;

    println!("[cast-tv] connecting {}:{}", host, port);
    let device = CastDevice::connect_without_host_verification(host.to_string(), port)
        .map_err(|e| anyhow!("connect fail: {:?}", e))?;

    device
        .connection
        .connect("receiver-0")
        .map_err(|e| anyhow!("connection.connect fail: {:?}", e))?;
    device
        .heartbeat
        .ping()
        .map_err(|e| anyhow!("heartbeat fail: {:?}", e))?;

    let app = device
        .receiver
        .launch_app(&CastDeviceApp::DefaultMediaReceiver)
        .map_err(|e| anyhow!("launch fail: {:?}", e))?;
    device
        .connection
        .connect(app.transport_id.clone())
        .map_err(|e| anyhow!("session connect fail: {:?}", e))?;

    let media = Media {
        content_id: url.to_string(),
        content_type: mime.to_string(),
        stream_type: StreamType::Buffered,
        duration: None,
        metadata: None,
    };
    device
        .media
        .load(app.transport_id, app.session_id, &media)
        .map_err(|e| anyhow!("media.load fail: {:?}", e))?;
    println!("[cast-tv] cast loaded: {} ({})", url, mime);
    Ok(())
}

fn cast_stop(host: &str, port: u16) -> Result<()> {
    use rust_cast::CastDevice;
    let device = CastDevice::connect_without_host_verification(host.to_string(), port)
        .map_err(|e| anyhow!("connect fail: {:?}", e))?;
    device.connection.connect("receiver-0").ok();
    let status = device
        .receiver
        .get_status()
        .map_err(|e| anyhow!("get_status fail: {:?}", e))?;
    for app in status.applications {
        device.receiver.stop_app(app.session_id.clone()).ok();
        println!("[cast-tv] stopped session {}", app.session_id);
    }
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Discover { timeout } => discover(timeout),
        Cmd::Url { host, port, url } => cast_media(&host, port, &url, "text/html"),
        Cmd::Image { host, port, url } => cast_media(&host, port, &url, "image/jpeg"),
        Cmd::Video {
            host,
            port,
            url,
            mime,
        } => cast_media(&host, port, &url, &mime),
        Cmd::Stop { host, port } => cast_stop(&host, port),
    }
}
