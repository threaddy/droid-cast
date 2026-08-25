//! Detection of a USB-tethered Android device.
//!
//! Android's "USB tethering" toggle brings up a network interface on both
//! sides with no developer mode required. We only need to find that
//! interface on the Linux side; the phone's IP on the link still needs a
//! discovery step (see `discover_peer_ip`).

use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct UsbLink {
    pub iface: String,
    pub local_ip: String,
}

/// Scan /sys/class/net for an interface whose backing device is USB.
/// RNDIS/NCM tethering links typically show up as usbN, enxNNNNNNNNNNNN,
/// or rndisN depending on kernel/udev naming.
pub fn find_usb_iface() -> anyhow::Result<Option<UsbLink>> {
    let net_dir = Path::new("/sys/class/net");
    if !net_dir.exists() {
        return Ok(None);
    }

    for entry in fs::read_dir(net_dir)? {
        let entry = entry?;
        let iface = entry.file_name().to_string_lossy().to_string();
        if iface == "lo" {
            continue;
        }

        let device_link = entry.path().join("device");
        let subsystem_link = device_link.join("subsystem");
        let is_usb = fs::read_link(&subsystem_link)
            .map(|p| p.to_string_lossy().contains("usb"))
            .unwrap_or(false);

        if is_usb {
            if let Some(local_ip) = local_ipv4_of(&iface) {
                return Ok(Some(UsbLink { iface, local_ip }));
            }
        }
    }

    Ok(None)
}

fn local_ipv4_of(iface: &str) -> Option<String> {
    // TODO: replace with a real getifaddrs() call (e.g. via the `nix` crate)
    // once we wire this up for real. Parsing `ip -4 addr show <iface>` output
    // is a stopgap for the skeleton.
    let output = std::process::Command::new("ip")
        .args(["-4", "-o", "addr", "show", iface])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    text.split_whitespace()
        .find(|tok| tok.contains('/'))
        .map(|tok| tok.split('/').next().unwrap_or(tok).to_string())
}

/// TODO: find the Android device's IP on the tethering link.
///
/// Android's DHCP server on the tethering subnet doesn't guarantee a fixed
/// gateway/peer address we can rely on. Plan: broadcast-ping the /24, then
/// read `ip neigh` for the ARP entry that appeared, or query the interface's
/// route table for a directly-connected peer. Left unimplemented until we
/// have a real device to test discovery against.
pub fn discover_peer_ip(_link: &UsbLink) -> anyhow::Result<Option<String>> {
    Ok(None)
}
