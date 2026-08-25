# droid-cast

Turn an Android device into a second monitor for Linux — mirror, duplicate, or
extend your desktop over USB-C (wired first) or Wi-Fi, at full resolution and
at least 30 fps. Fully open source, with only open-source dependencies.

## Status

Early scaffolding. Wired (USB-C) mirror mode is the first milestone.

## How it works

- **Transport (v1): USB tethering.** Enabling "USB tethering" in Android's
  settings brings up a real network interface on both the phone (e.g. `usb0`
  on the Android side) and the Linux host (e.g. `usb0`/`enxXXXXXXXXXXXX`).
  Once that link exists it's just IP, so the daemon runs the same
  capture → encode → stream pipeline over it as it will later over Wi-Fi.
  No developer mode / USB debugging is ever required.
- **Linux daemon** (`daemon/`, Rust): detects the USB network link, captures
  the screen (or a virtual monitor, for extend mode) via GStreamer, encodes
  with VAAPI (hardware) or x264 (software fallback), and streams RTP/H.264
  over UDP to the paired Android device. Also receives touch/pointer events
  back from Android and injects them via `uinput`.
- **Android companion app** (`android/`, Kotlin): receives the RTP/H.264
  stream and renders it fullscreen, and sends touch input back to the
  daemon over the same link.

## Modes

- **Mirror** — Android shows exactly what the Linux screen shows.
- **Duplicate** — same as mirror, semantically distinct in the UI (kept as
  an alias for now).
- **Extend** — Linux creates a virtual monitor (`xrandr --setmonitor` on
  X11) and streams only that region, so the Android device behaves like a
  real second display, including touch input back to the desktop.

## Roadmap

1. USB-C mirror mode on X11 (this milestone)
2. Extend mode via virtual monitor + input forwarding
3. Wi-Fi transport (mDNS discovery, same pipeline)
4. Wayland support (PipeWire capture; extend mode limited to wlroots
   compositors initially)

## License

GPLv3 — see [LICENSE](LICENSE).
