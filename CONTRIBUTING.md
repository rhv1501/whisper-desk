# Contributing to WhisperDesk

Thank you for your interest in contributing to WhisperDesk!

## Engineering Principles

1. **Research before implementing:** Verify Linux/Wayland APIs against official docs and real Fedora GNOME Wayland behavior before writing production code.
2. **Keep subsystems decoupled:** Never couple `WhisperEngine` or `AudioProcessor` to GNOME/Wayland specifics.
3. **Explicit error handling:** Never suppress errors or leave placeholder implementations disguised as working features.
4. **Privacy first:** Never log dictated text, audio buffers, or portal restore tokens in release logs.

## Development Standards

- **Rust:** Follow [skills/RUST_GUIDELINES.md](skills/RUST_GUIDELINES.md).
- **React / TypeScript:** Follow [skills/REACT_GUIDELINES.md](skills/REACT_GUIDELINES.md).
- **Linux / Wayland:** Follow [skills/LINUX_INTEGRATION.md](skills/LINUX_INTEGRATION.md).
- **Testing:** Follow [skills/TESTING_GUIDELINES.md](skills/TESTING_GUIDELINES.md).

## Workflow

1. Check `memory/NEXT_STEPS.md` and `memory/KNOWN_ISSUES.md`.
2. Build in small, verifiable milestones.
3. Run `cargo test`, `cargo clippy`, and frontend typechecks before committing.
4. Update `memory/DEVELOPMENT_LOG.md` and relevant `docs/` after significant milestones.

