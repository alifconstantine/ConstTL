import AVFoundation
import Flutter

/// Native iOS low-latency audio bridge (`AVAudioEngine` + `AVAudioSession`).
/// Captures canonical 16 kHz mono PCM16 LE frames and plays 24 kHz PCM16 TTS audio.
final class AudioBridgePlugin: NSObject, FlutterStreamHandler {
    private static let methodChannelName = "com.consttl.app/audio"
    private static let eventChannelName = "com.consttl.app/audio_frames"

    private let engine = AVAudioEngine()
    private let playerNode = AVAudioPlayerNode()
    private var eventSink: FlutterEventSink?
    private var isCapturing = false
    private var isMuted = false
    private let ttsFormat = AVAudioFormat(
        commonFormat: .pcmFormatInt16,
        sampleRate: 24_000,
        channels: 1,
        interleaved: true
    )!
    private let canonicalInputFormat = AVAudioFormat(
        commonFormat: .pcmFormatInt16,
        sampleRate: 16_000,
        channels: 1,
        interleaved: true
    )!

    static func register(with messenger: FlutterBinaryMessenger) {
        let instance = AudioBridgePlugin()
        let method = FlutterMethodChannel(name: methodChannelName, binaryMessenger: messenger)
        let events = FlutterEventChannel(name: eventChannelName, binaryMessenger: messenger)
        events.setStreamHandler(instance)
        method.setMethodCallHandler(instance.handle)
    }

    func onListen(withArguments arguments: Any?, eventSink events: @escaping FlutterEventSink) -> FlutterError? {
        self.eventSink = events
        return nil
    }

    func onCancel(withArguments arguments: Any?) -> FlutterError? {
        self.eventSink = nil
        return nil
    }

    private func handle(_ call: FlutterMethodCall, result: @escaping FlutterResult) {
        switch call.method {
        case "startMicrophone":
            do {
                try startCapture()
                result(nil)
            } catch {
                result(FlutterError(code: "audio_start_failed", message: error.localizedDescription, details: nil))
            }
        case "stopMicrophone":
            stopCapture()
            result(nil)
        case "setMuted":
            if let args = call.arguments as? [String: Any], let muted = args["muted"] as? Bool {
                isMuted = muted
            }
            result(nil)
        case "enqueueTtsPcm24k":
            if !isMuted,
               let args = call.arguments as? [String: Any],
               let typed = args["pcm"] as? FlutterStandardTypedData {
                enqueuePcm(data: typed.data)
            }
            result(nil)
        default:
            result(FlutterMethodNotImplemented)
        }
    }

    private func startCapture() throws {
        if isCapturing { return }
        let session = AVAudioSession.sharedInstance()
        try session.setCategory(
            .playAndRecord,
            mode: .voiceChat,
            options: [.defaultToSpeaker, .allowBluetooth, .allowBluetoothA2DP]
        )
        try session.setPreferredSampleRate(16_000)
        try session.setActive(true)

        if !engine.attachedNodes.contains(playerNode) {
            engine.attach(playerNode)
            engine.connect(playerNode, to: engine.mainMixerNode, format: ttsFormat)
        }

        let inputNode = engine.inputNode
        let hwFormat = inputNode.outputFormat(forBus: 0)
        guard let converter = AVAudioConverter(from: hwFormat, to: canonicalInputFormat) else {
            throw NSError(domain: "constTL.Audio", code: -1, userInfo: [NSLocalizedDescriptionKey: "Cannot create 16 kHz converter"])
        }

        inputNode.installTap(onBus: 0, bufferSize: 1024, format: hwFormat) { [weak self] buffer, _ in
            guard let self, let sink = self.eventSink else { return }
            let ratio = 16_000.0 / hwFormat.sampleRate
            let outCapacity = AVAudioFrameCount(max(320, Int(Double(buffer.frameLength) * ratio) + 16))
            guard let outBuf = AVAudioPCMBuffer(pcmFormat: self.canonicalInputFormat, frameCapacity: outCapacity) else { return }

            var consumed = false
            var convErr: NSError?
            converter.convert(to: outBuf, error: &convErr) { _, outStatus in
                if consumed {
                    outStatus.pointee = .noDataNow
                    return nil
                }
                consumed = true
                outStatus.pointee = .haveData
                return buffer
            }

            if convErr == nil, let ch = outBuf.int16ChannelData?[0] {
                let byteCount = Int(outBuf.frameLength) * MemoryLayout<Int16>.size
                let data = Data(bytes: ch, count: byteCount)
                DispatchQueue.main.async {
                    sink(FlutterStandardTypedData(bytes: data))
                }
            }
        }

        try engine.start()
        playerNode.play()
        isCapturing = true
    }

    private func stopCapture() {
        if !isCapturing { return }
        engine.inputNode.removeTap(onBus: 0)
        playerNode.stop()
        engine.stop()
        isCapturing = false
    }

    private func enqueuePcm(data: Data) {
        let frames = AVAudioFrameCount(data.count / MemoryLayout<Int16>.size)
        guard frames > 0, let buf = AVAudioPCMBuffer(pcmFormat: ttsFormat, frameCapacity: frames) else { return }
        buf.frameLength = frames
        data.withUnsafeBytes { raw in
            if let src = raw.baseAddress, let dst = buf.int16ChannelData?[0] {
                memcpy(dst, src, data.count)
            }
        }
        playerNode.scheduleBuffer(buf, completionHandler: nil)
    }
}
