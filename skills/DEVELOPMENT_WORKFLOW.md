# Development Workflow (`DEVELOPMENT_WORKFLOW.md`)

1. **Session Startup:** Read `PROJECT.md`, `memory/PROJECT_MEMORY.md`, `memory/ARCHITECTURE_DECISIONS.md`, `memory/DEVELOPMENT_LOG.md`, and `memory/NEXT_STEPS.md`.
2. **Research First:** Never implement a new Linux/Wayland/Tauri API without verifying official docs or running a minimal PoC.
3. **Small Verifiable Milestones:** Build one service or feature at a time, test it immediately, and keep the app runnable.
4. **Documentation Sync:** Update `memory/DEVELOPMENT_LOG.md`, `memory/KNOWN_ISSUES.md`, and `docs/` after every milestone.
5. **Pre-Commit Checks:**
   - `cargo fmt --check`
   - `cargo clippy -- -D warnings`
   - `cargo test`
   - `pnpm tsc --noEmit` / `pnpm build`

