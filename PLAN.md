# droid-cast — design log & plan

## Goal

Cast a Linux screen to an Android device and use it as a second monitor,
with mirror/duplicate/extend modes, at least 30 fps, at full resolution.
USB-C wired mode first, Wi-Fi wireless mode later. Open source project,
open-source dependencies only, as far as possible.

## Decisions made so far (Q&A log)

1. **Extend mode is implemented on the Linux side, not the Android
   side.** Android has no concept of "become a monitor for a remote OS."
   What we build is a virtual monitor on Linux (`xrandr --setmonitor` on
   X11, or a wlroots virtual-output protocol on Wayland); the Android app
   just renders whatever region of the desktop gets streamed to it,
   fullscreen, like a video receiver.

2. **X11 first, Wayland later.** X11's `xrandr` gives us virtual
   monitors and screen capture with mature, well-understood APIs. Wayland
   screen capture works via `xdg-desktop-portal` + PipeWire, but a
   third-party app creating a *virtual output* for extend mode only works
   cleanly on wlroots-based compositors (e.g. Sway) — GNOME/KDE Wayland
   don't expose that to third-party apps. Mirror mode only needs capture;
   extend mode needs the virtual output, so X11 is the tractable starting
   point for both.

3. **Transport phasing: USB-C first, Wi-Fi later, same pipeline either
   way.** Wi-Fi needs mDNS discovery; USB-C needs USB link detection —
   but once a link exists, both are just IP, so the daemon's
   capture → encode → stream pipeline doesn't change between them.
   Starting with USB-C doesn't cost us anything architecturally.

4. **USB-C transport: Android's USB-tethering toggle, not ADB or AOA.**
   Three options were considered:
   - **USB tethering (RNDIS/NCM)** — chosen. Toggling "USB tethering" in
     Android settings brings up a real network interface on both ends
     (no developer mode, no root). We just point the existing
     network-based pipeline at that interface instead of Wi-Fi.
   - ADB port forwarding — simpler to build, fully open source, but
     requires USB debugging / developer mode enabled. Ruled out because
     the user wants developer mode **never** required, even in v1.
   - AOA (Android Open Accessory) — no developer mode needed, most
     "native" wired solution, but requires hand-rolled `libusb` framing
     on Linux and a `UsbAccessory` service on Android. Noted as a
     possible future upgrade once the core product works, not for v1.

5. **Daemon language: Rust, using `gstreamer-rs`.** Chosen over C++ for
   memory safety and tooling; GStreamer's plugin architecture (capture,
   encode, RTP, network elements) means we're not losing much by not
   using GStreamer's native C API directly.

6. **License: GPLv3** for the whole project. Chosen for simplicity
   alongside GPL-licensed GStreamer plugins (e.g. `x264enc`) and to keep
   derivatives open source.

## Architecture (as scaffolded)

- **`daemon/`** (Rust binary, `droidcast-daemon`):
  - `usb.rs` — scans `/sys/class/net` for a USB-backed network interface
    (the tethering link).
  - `pipeline.rs` — builds a GStreamer pipeline:
    `ximagesrc → videoconvert → (vaapih264enc | x264enc) → h264parse →
    rtph264pay → udpsink`. Prefers VAAPI hardware encoding, falls back to
    software `x264enc` if no VAAPI encoder is registered on the system.
  - `main.rs` — wires the two together: find the USB link, discover the
    peer's IP, build and run the mirror pipeline, watch the GStreamer bus
    for EOS/errors.

- **`android/`** (Kotlin app, `com.droidcast.app`):
  - `MainActivity` — fullscreen `SurfaceView`, hands the surface to
    `StreamReceiver` once it's ready.
  - `StreamReceiver` — stub. Receiving/decoding isn't implemented yet
    (see open decisions below).

## Open decisions / TODOs (flagged, not guessed at)

- **USB peer-IP discovery** (`daemon/src/usb.rs::discover_peer_ip`):
  Android's DHCP server on the tethering subnet doesn't guarantee a fixed
  peer address we can hardcode. Plan is to broadcast-ping the /24 and
  read the resulting ARP entry via `ip neigh`, but this needs a real
  device to test against and isn't implemented yet.

- **Android video transport/decoding** (`StreamReceiver.kt`): two
  viable approaches, not yet chosen — needs to be decided before both
  the daemon's `pipeline.rs` and the Android receiver are implemented
  for real, since they have to agree on wire format:
  - Daemon muxes to **MPEG-TS over UDP**; Android reads the UDP socket
    and feeds it to an androidx `media3`/ExoPlayer instance. Less custom
    code, adds one dependency (Apache-2.0, still open source).
  - Daemon stays on **bare RTP/H.264** (what's currently scaffolded);
    Android hand-rolls RTP depacketization and feeds a raw `MediaCodec`
    decoder. No extra dependency, more code to write and test.

- **Input forwarding** (touch on Android → `uinput` on Linux) — needed
  for extend mode to be interactive. Not started; deferred to milestone 2
  below.

## Roadmap

1. USB-C mirror mode on X11 (current milestone — daemon/Android skeleton
   exist; peer discovery and Android decoding still need implementing).
2. Extend mode: virtual monitor via `xrandr`, capture that region, add
   input forwarding.
3. Wi-Fi transport (mDNS discovery, same pipeline).
4. Wayland support (PipeWire capture; extend mode limited to wlroots
   compositors initially).

## Toolchain

`cargo`/`rustc`, `gradle`, and GStreamer are not installed in this
environment. The user will install these themselves.
