mod pipeline;
mod usb;

use anyhow::{bail, Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;

const RTP_PORT: u16 = 5000;
const TARGET_FPS: u32 = 30;

fn main() -> Result<()> {
    env_logger::init();
    gst::init().context("failed to initialize GStreamer")?;

    let link = usb::find_usb_iface()?
        .context("no USB-tethered Android device found; enable USB tethering on the phone")?;
    log::info!("found USB link on {} ({})", link.iface, link.local_ip);

    let peer_ip = usb::discover_peer_ip(&link)?
        .context("could not determine the Android device's IP on the tethering link (peer discovery not implemented yet)")?;

    let cfg = pipeline::PipelineConfig {
        peer_ip,
        peer_port: RTP_PORT,
        fps: TARGET_FPS,
    };

    let pipeline = pipeline::build_mirror_pipeline(&cfg)?;
    pipeline.set_state(gst::State::Playing)?;

    let bus = pipeline
        .bus()
        .context("pipeline has no bus")?;
    for msg in bus.iter_timed(gst::ClockTime::NONE) {
        use gst::MessageView;
        match msg.view() {
            MessageView::Eos(_) => break,
            MessageView::Error(err) => {
                pipeline.set_state(gst::State::Null)?;
                bail!(
                    "pipeline error from {:?}: {} ({:?})",
                    err.src().map(|s| s.path_string()),
                    err.error(),
                    err.debug()
                );
            }
            _ => {}
        }
    }

    pipeline.set_state(gst::State::Null)?;
    Ok(())
}
