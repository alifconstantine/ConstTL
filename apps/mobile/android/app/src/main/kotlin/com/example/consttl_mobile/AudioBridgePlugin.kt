package com.example.consttl_mobile

import android.annotation.SuppressLint
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.AudioTrack
import android.media.MediaRecorder
import android.os.Handler
import android.os.Looper
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.EventChannel
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Native Android low-latency audio bridge (`AudioRecord` 16 kHz mono PCM16 LE -> 640-byte frames,
 * `AudioTrack` 24 kHz mono PCM16 LE playback). Adapted from Luna-Translator's audio core patterns.
 */
class AudioBridgePlugin : MethodChannel.MethodCallHandler, EventChannel.StreamHandler {
    companion object {
        private const val METHOD_CHANNEL = "com.consttl.app/audio"
        private const val EVENT_CHANNEL = "com.consttl.app/audio_frames"
        private const val INPUT_RATE = 16_000
        private const val OUTPUT_RATE = 24_000
        private const val FRAME_BYTES = 640 // 20 ms @ 16 kHz mono PCM16

        fun register(messenger: BinaryMessenger) {
            val plugin = AudioBridgePlugin()
            MethodChannel(messenger, METHOD_CHANNEL).setMethodCallHandler(plugin)
            EventChannel(messenger, EVENT_CHANNEL).setStreamHandler(plugin)
        }
    }

    private val mainHandler = Handler(Looper.getMainLooper())
    private val capturing = AtomicBoolean(false)
    @Volatile private var eventSink: EventChannel.EventSink? = null
    @Volatile private var muted: Boolean = false
    private var captureThread: Thread? = null
    private var audioTrack: AudioTrack? = null

    override fun onListen(arguments: Any?, events: EventChannel.EventSink?) {
        eventSink = events
    }

    override fun onCancel(arguments: Any?) {
        eventSink = null
    }

    override fun onMethodCall(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "startMicrophone" -> {
                startCapture()
                result.success(null)
            }
            "stopMicrophone" -> {
                stopCapture()
                result.success(null)
            }
            "setMuted" -> {
                muted = call.argument<Boolean>("muted") ?: false
                result.success(null)
            }
            "enqueueTtsPcm24k" -> {
                val pcm = call.argument<ByteArray>("pcm")
                if (!muted && pcm != null && pcm.isNotEmpty()) {
                    writeTts(pcm)
                }
                result.success(null)
            }
            else -> result.notImplemented()
        }
    }

    @SuppressLint("MissingPermission")
    private fun startCapture() {
        if (!capturing.compareAndSet(false, true)) return
        val minBuf = AudioRecord.getMinBufferSize(
            INPUT_RATE,
            AudioFormat.CHANNEL_IN_MONO,
            AudioFormat.ENCODING_PCM_16BIT,
        ).coerceAtLeast(FRAME_BYTES * 8)

        captureThread = Thread({
            val recorder = AudioRecord(
                MediaRecorder.AudioSource.VOICE_COMMUNICATION,
                INPUT_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
                minBuf,
            )
            if (recorder.state != AudioRecord.STATE_INITIALIZED) {
                capturing.set(false)
                recorder.release()
                return@Thread
            }
            val buf = ByteArray(FRAME_BYTES)
            recorder.startRecording()
            try {
                while (capturing.get()) {
                    val read = recorder.read(buf, 0, buf.size)
                    if (read > 0) {
                        val copy = buf.copyOf(read)
                        mainHandler.post { eventSink?.success(copy) }
                    }
                }
            } finally {
                try {
                    recorder.stop()
                } catch (_: Throwable) {
                }
                recorder.release()
            }
        }, "consttl-android-mic").also { it.start() }
    }

    private fun stopCapture() {
        capturing.set(false)
        captureThread?.join(500)
        captureThread = null
        audioTrack?.let {
            try {
                it.stop()
            } catch (_: Throwable) {
            }
            it.release()
        }
        audioTrack = null
    }

    private fun writeTts(pcm: ByteArray) {
        val track = audioTrack ?: run {
            val minBuf = AudioTrack.getMinBufferSize(
                OUTPUT_RATE,
                AudioFormat.CHANNEL_OUT_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            ).coerceAtLeast(4_096)
            AudioTrack.Builder()
                .setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                        .build()
                )
                .setAudioFormat(
                    AudioFormat.Builder()
                        .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                        .setSampleRate(OUTPUT_RATE)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                        .build()
                )
                .setBufferSizeInBytes(minBuf * 2)
                .setTransferMode(AudioTrack.MODE_STREAM)
                .build()
                .also {
                    it.play()
                    audioTrack = it
                }
        }
        track.write(pcm, 0, pcm.size)
    }
}
