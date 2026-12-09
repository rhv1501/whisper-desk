# Audio Subsystem Research (`AUDIO_RESEARCH.md`)

**Environment:** PipeWire `1.6.11`, WirePlumber `0.5.19`, Hardware: `sof-hda-dsp` (HDA Analog, DMIC, DMIC16kHz)

---

## 1. Capture Stack: CPAL + PipeWire

- **Crate:** `cpal` (`0.15` / `0.16+`, check latest stable on crates.io; `0.18+` adds native `pipewire` backend feature alongside `alsa`).
- **ALSA via `pipewire-alsa` vs Native PipeWire:**
  - Using ALSA through `pipewire-alsa` works out of the box with `alsa-lib-devel`, though power-of-two period mismatches can occasionally cause xruns.
  - Native PipeWire backend in `cpal` (or `pipewire-rs` directly if needed) aligns directly with PipeWire's quantum and handles hot-plugging/Bluetooth profile switching cleanly.
  - **PoC Plan:** Test `cpal` device enumeration and capture on Fedora 44 first; verify whether `pipewire` feature in `cpal` compiles cleanly with `pipewire-devel` and handles device disconnects.

---

## 2. Format Conversion & Resampling

Whisper (`whisper.cpp`) requires:
- **Sample rate:** `16,000 Hz` (16 kHz)
- **Channels:** `1` (Mono)
- **Sample format:** `f32` normalized `[-1.0, 1.0]` (or `i16` PCM for WAV export)

Hardware microphones typically capture at `44,100 Hz` or `48,000 Hz`, often in `2` channels (stereo).

### Real-Time Threading Rule
- **NEVER** allocate memory, lock mutexes, or run `rubato` inside the CPAL audio callback thread.
- **Pattern:**
  1. CPAL callback converts incoming `i16`/`f32` samples to `f32` and pushes into a lock-free ring buffer or bounded `crossbeam_channel`.
  2. Dedicated `AudioProcessor` worker thread reads blocks, downmixes multi-channel to mono, and resamples from native rate (e.g., `48000 Hz`) to `16000 Hz` using `rubato::SincFixedIn`.
  3. Output 16 kHz `f32` frames are appended to the session buffer (and optionally streamed to `VADService` / WAV writer via `hound`).

---

## 3. Device Disconnection & Permissions

- **Permissions:** On non-sandboxed Fedora desktop sessions, PipeWire grants microphone access to user session apps directly. (If packaged as Flatpak later, `--device=all` or PipeWire portal is used.)
- **Disconnection Handling:** CPAL's `err_fn` callback receives `StreamError::DeviceNotAvailable`. `AudioManager` must transition the session cleanly to `ERROR` (or `PAUSED` with notification) without panicking or leaking streams.

