//! Builds the capture -> encode -> RTP -> UDP pipeline for mirror mode.
//!
//! X11 only for now (`ximagesrc`). Wayland capture (PipeWire) is a later
//! milestone. Prefers VAAPI hardware encoding, falls back to software x264
//! if no VAAPI encoder is available on the system.

use anyhow::{Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;

pub struct PipelineConfig {
    pub peer_ip: String,
    pub peer_port: u16,
    pub fps: u32,
}

pub fn build_mirror_pipeline(cfg: &PipelineConfig) -> Result<gst::Pipeline> {
    let encoder = pick_encoder()?;

    let description = format!(
        "ximagesrc use-damage=0 ! video/x-raw,framerate={fps}/1 ! \
         videoconvert ! {encoder} ! h264parse ! rtph264pay config-interval=1 pt=96 ! \
         udpsink host={ip} port={port}",
        fps = cfg.fps,
        encoder = encoder,
        ip = cfg.peer_ip,
        port = cfg.peer_port,
    );

    log::info!("building pipeline: {description}");

    let pipeline = gst::parse::launch(&description)
        .context("failed to build GStreamer pipeline")?
        .downcast::<gst::Pipeline>()
        .expect("parse::launch with no sink/src bins returns a Pipeline");

    Ok(pipeline)
}

/// Picks vaapih264enc if the element is registered, otherwise falls back to
/// x264enc (software, GPL, always available with a standard gst-plugins-ugly
/// install).
fn pick_encoder() -> Result<&'static str> {
    if gst::ElementFactory::find("vaapih264enc").is_some() {
        Ok("vaapih264enc")
    } else if gst::ElementFactory::find("x264enc").is_some() {
        Ok("x264enc tune=zerolatency speed-preset=ultrafast")
    } else {
        anyhow::bail!(
            "no H.264 encoder found (need gstreamer-vaapi or gst-plugins-ugly's x264enc)"
        )
    }
}
