/**
 * Potenziamento della voce con Web Audio, per i podcast registrati male: toglie i bassi che
 * rimbombano, alza le frequenze del parlato e uniforma il volume (compressore e guadagno).
 *
 * Una volta collegato, il lettore passa sempre da qui: per spegnere l'effetto i filtri tornano
 * neutri. Web Audio riproduce silenzio con l'audio di altri siti senza permesso CORS, quindi dopo il
 * collegamento il player usa solo i file scaricati o il ripetitore locale (proxiedSource).
 */
export class VoiceBoost {
  private ctx: AudioContext | null = null;
  private highpass!: BiquadFilterNode;
  private mud!: BiquadFilterNode;
  private presence!: BiquadFilterNode;
  private compressor!: DynamicsCompressorNode;
  private makeup!: GainNode;

  get connected() {
    return this.ctx != null;
  }

  connect(audio: HTMLAudioElement) {
    if (this.ctx) return;
    const ctx = new AudioContext();
    const source = ctx.createMediaElementSource(audio);
    this.highpass = ctx.createBiquadFilter();
    this.highpass.type = "highpass";
    this.highpass.Q.value = 0.7;
    this.mud = ctx.createBiquadFilter();
    this.mud.type = "peaking";
    this.mud.frequency.value = 280;
    this.mud.Q.value = 1;
    this.presence = ctx.createBiquadFilter();
    this.presence.type = "peaking";
    this.presence.frequency.value = 2800;
    this.presence.Q.value = 0.8;
    this.compressor = ctx.createDynamicsCompressor();
    this.compressor.knee.value = 10;
    this.compressor.attack.value = 0.005;
    this.compressor.release.value = 0.2;
    this.makeup = ctx.createGain();
    source.connect(this.highpass).connect(this.mud).connect(this.presence).connect(this.compressor).connect(this.makeup).connect(ctx.destination);
    // Il contesto audio parte sospeso finché non si preme Play.
    audio.addEventListener("play", () => void ctx.resume());
    this.ctx = ctx;
  }

  set(on: boolean) {
    if (!this.ctx) return;
    const t = this.ctx.currentTime;
    this.highpass.frequency.setTargetAtTime(on ? 100 : 10, t, 0.05);
    this.mud.gain.setTargetAtTime(on ? -3 : 0, t, 0.05);
    this.presence.gain.setTargetAtTime(on ? 6 : 0, t, 0.05);
    this.compressor.threshold.setTargetAtTime(on ? -30 : 0, t, 0.05);
    this.compressor.ratio.setTargetAtTime(on ? 4 : 1, t, 0.05);
    this.makeup.gain.setTargetAtTime(on ? 1.8 : 1, t, 0.05);
  }

  resume() {
    void this.ctx?.resume();
  }
}
