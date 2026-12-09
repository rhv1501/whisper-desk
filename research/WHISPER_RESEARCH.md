# Whisper & VAD Research (`WHISPER_RESEARCH.md`)

---

## 1. Speech Recognition Engine: `whisper.cpp` via `whisper-rs`

- **Crate:** `whisper-rs` (Rust FFI bindings to `whisper.cpp` via `whisper-rs-sys`).
- **Build Requirements:** `cmake` (>= 3.14), `clang` / `libclang` (for `bindgen`), `gcc-c++`.
- **Acceleration Options:**
  - **CPU (Default):** AVX2 / FMA / OpenMP on x86_64. Works on all Fedora workstations with zero GPU driver dependencies.
  - **Vulkan (`vulkan` feature):** Optional future/build-flag acceleration for AMD/Intel/NVIDIA GPUs on Linux without CUDA dependency.

---

## 2. GGML Model Selection

| Model | Quantization | Download Size | Approx. RAM | Best Use Case |
| :--- | :--- | :--- | :--- | :--- |
| `ggml-tiny` | F16 | ~75 MB | ~273 MB | Ultra-fast testing, low-resource machines |
| `ggml-base` | F16 | ~142 MB | ~388 MB | Fast dictation, English/major languages |
| `ggml-base` | `q5_0` | ~55 MB | ~200 MB | Minimal footprint |
| `ggml-small` | F16 | ~466 MB | ~852 MB | Balanced accuracy & speed on CPU |
| `ggml-small` | `q5_1` | ~181 MB | ~383 MB | **Recommended default** for CPU-only laptops |
| `ggml-large-v3-turbo` | `q5_0` | ~574 MB | ~778 MB–1.5 GB | High accuracy, fast distilled decoder |
| `ggml-large-v3-turbo` | F16 | ~1.5 GB | ~1.9 GB+ | Maximum accuracy on powerful CPUs / GPU |

**Model Hosting & Verification:**
- Official GGML models hosted on Hugging Face (`ggerganov/whisper.cpp`).
- `ModelManager` must stream downloads to a `.part` file, verify **SHA-256 checksum** before atomic rename, and support cancellation.

---

## 3. Voice Activity Detection (VAD)

- **Purpose:** Trim leading/trailing silence before Whisper inference (reduces hallucinations like "Thank you." on silent clips and cuts latency).
- **Options:**
  1. **Energy / ZCR gate (Simple MVP baseline):** Zero external model dependency, fast, deterministic.
  2. **Silero VAD (`ort` ONNX Runtime or `earshot` / `voice-activity-detector` crate):** ~2 MB ONNX model, high accuracy in noisy environments.
- **Decision:** Abstract behind `VADService` trait. Start with energy-based silence trimming in Phase 2/3, then integrate Silero VAD (`voice-activity-detector` / `ort`) once core Whisper inference is benchmarked.

