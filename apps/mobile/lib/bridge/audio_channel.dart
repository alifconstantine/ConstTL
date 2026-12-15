import 'dart:async';
import 'dart:typed_data';

import 'package:flutter/services.dart';

/// Native low-latency audio bridge for Android (`AudioRecord`/`AudioTrack`)
/// and iOS (`AVAudioEngine`/`AVAudioSession`).
///
/// Always captures canonical `16 kHz` mono PCM16 LE 20 ms (`640`-byte) frames
/// and plays `24 kHz` mono PCM16 LE translated speech chunks.
class NativeAudioChannel {
  static const MethodChannel _method = MethodChannel('com.consttl.app/audio');
  static const EventChannel _frames = EventChannel('com.consttl.app/audio_frames');

  Stream<Uint8List>? _frameStream;

  Stream<Uint8List> get pcm16Frames {
    _frameStream ??= _frames
        .receiveBroadcastStream()
        .where((event) => event is Uint8List)
        .cast<Uint8List>();
    return _frameStream!;
  }

  Future<void> startMicrophone() async {
    await _method.invokeMethod<void>('startMicrophone');
  }

  Future<void> stopMicrophone() async {
    await _method.invokeMethod<void>('stopMicrophone');
  }

  Future<void> enqueueTtsPcm24k(Uint8List pcm16Le) async {
    await _method.invokeMethod<void>('enqueueTtsPcm24k', <String, Object>{
      'pcm': pcm16Le,
    });
  }

  Future<void> setPlaybackRate(double rate) async {
    await _method.invokeMethod<void>('setPlaybackRate', <String, Object>{
      'rate': rate.clamp(0.75, 1.5),
    });
  }

  Future<void> setMuted(bool muted) async {
    await _method.invokeMethod<void>('setMuted', <String, Object>{
      'muted': muted,
    });
  }
}
