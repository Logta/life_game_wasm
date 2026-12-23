# Claude Code Instructions for Life Game WASM

## Project Overview
This is a high-performance Conway's Game of Life implementation using Rust/WebAssembly and TypeScript.

## Build Commands
- `bun run build` - Build the entire project (WASM + TypeScript + Vite)
- `bun run build:wasm` - Build only the WASM module
- `bun run build:ts` - Compile TypeScript
- `bun run dev` - Start development server

## Code Quality Commands
Always run these before considering a task complete:
- `bun run typecheck` - Check TypeScript types
- `bun run lint` - Run oxlint
- `cargo clippy -- -D warnings` - Run Rust linter
- `cargo fmt -- --check` - Check Rust formatting

## Test Commands
- `cargo test` - Run Rust tests (does not run `tests/integration_test.rs`, which is browser-only)
- `wasm-pack test --headless --firefox` - Run the browser tests in `tests/` (canvas rendering etc.).
  CI runs them with `--chrome`
- `bun run test:ts` - Run TypeScript unit tests
- `bun run test` - Run all tests (Rust + WASM + TypeScript)
- `mise run mutants` - Mutation testing (cargo-mutants for Rust core logic, Stryker + `bun test` for TS core logic).
  Heavy; run manually, not in CI. Config: `.cargo/mutants.toml`, `stryker.config.mjs`
- `mise run audit:rust` - Scan the repo-root `Cargo.lock` with cargo-audit 0.23.0
  (`mise exec cargo:cargo-audit@0.23.0 -- cargo audit --file Cargo.lock`).
  Manual report: needs network for the RustSec DB. Not part of `mise run check`.
  A non-zero exit is an advisory finding. CI's Security Audit job runs this same task.

## Project Structure
- `/src` - TypeScript frontend code
- `/src/*.rs` - Rust/WASM source files
- `/pkg` - Generated WASM output (do not edit)
- `/dist` - Built application (do not edit)

## Important Notes
- The WASM module name is `life_game_wasm` (not `rust_webpack_template`)
- Always use proper error handling in Rust (Result types)
- Write comments in Japanese for implementation code (`src/*.rs`, `src/*.ts`),
  matching the existing style. Test files (`tests/*.rs`, `src/*.test.ts`) may
  use English comments, following their existing convention.
- Follow existing code patterns and conventions