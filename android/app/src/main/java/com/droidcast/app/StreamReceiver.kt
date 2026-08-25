package com.droidcast.app

import android.view.Surface

/**
 * Receives the video stream from the Linux daemon and decodes it onto
 * [surface]. Not implemented yet — deliberately left as a stub because the
 * transport/decoding approach is still an open decision, not something to
 * guess at:
 *
 *  - Option A: daemon muxes to MPEG-TS over UDP (`mpegtsmux ! udpsink`);
 *    this side reads the UDP socket and feeds an androidx.media3
 *    ExoPlayer instance pointed at the local stream. Less custom code,
 *    but adds the media3 dependency (Apache-2.0, still open source).
 *  - Option B: daemon stays on bare RTP/H.264 (current `daemon/` pipeline);
 *    this side depacketizes RTP manually and feeds frames to a raw
 *    MediaCodec decoder. No extra dependency, more code to write and test.
 *
 * Whichever we pick, the daemon's `pipeline.rs` and this class need to
 * agree on the wire format before either side is implemented for real.
 */
class StreamReceiver(private val surface: Surface) {

    fun start() {
        // TODO: implement once the transport decision above is made.
    }

    fun stop() {
        // TODO: tear down socket/decoder once start() does something.
    }
}
