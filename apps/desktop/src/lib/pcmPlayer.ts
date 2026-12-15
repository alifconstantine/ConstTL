/**
 * Gapless Web Audio PCM16 LE streaming TTS player with live Mute & Playback Speed (0.75x - 1.5x).
 */
export class PcmStreamPlayer {
  private ctx: AudioContext | null = null;
  private nextStartTime = 0;
  private sampleRate = 24_000;
  private muted = false;
  private playbackRate = 1.0;

  setSampleRate(rate: number) {
    if (rate >= 8_000 && rate <= 96_000) {
      this.sampleRate = rate;
    }
  }

  setMuted(muted: boolean) {
    this.muted = muted;
  }

  setPlaybackRate(rate: number) {
    this.playbackRate = Math.max(0.5, Math.min(2.0, rate));
  }

  enqueueBase64Pcm16(pcmBase64: string) {
    if (this.muted || !pcmBase64) return;
    if (!this.ctx) {
      this.ctx = new AudioContext();
      this.nextStartTime = this.ctx.currentTime;
    }
    if (this.ctx.state === "suspended") {
      void this.ctx.resume();
    }

    const binary = atob(pcmBase64);
    const sampleCount = Math.floor(binary.length / 2);
    if (sampleCount === 0) return;

    const floatData = new Float32Array(sampleCount);
    for (let i = 0; i < sampleCount; i++) {
      const lo = binary.charCodeAt(i * 2);
      const hi = binary.charCodeAt(i * 2 + 1);
      const val = (hi << 8) | lo;
      const signed = val >= 0x8000 ? val - 0x10000 : val;
      floatData[i] = signed / 32768;
    }

    const buffer = this.ctx.createBuffer(1, sampleCount, this.sampleRate);
    buffer.copyToChannel(floatData, 0);

    const src = this.ctx.createBufferSource();
    src.buffer = buffer;
    src.playbackRate.value = this.playbackRate;
    src.connect(this.ctx.destination);

    const now = this.ctx.currentTime;
    const startAt = Math.max(now + 0.015, this.nextStartTime);
    src.start(startAt);
    this.nextStartTime = startAt + buffer.duration / this.playbackRate;
  }

  reset() {
    if (this.ctx) {
      void this.ctx.close();
      this.ctx = null;
    }
    this.nextStartTime = 0;
  }
}
