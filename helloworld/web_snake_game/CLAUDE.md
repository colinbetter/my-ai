# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A classic Snake game built with Rust and Yew framework, compiled to WebAssembly. The application runs in the browser using WebAssembly for high performance. The UI is rendered with SVG and styled with Bootstrap CSS.

## Development Setup

### Prerequisites
- Rust toolchain (stable): `rustup install stable`
- WebAssembly target: `rustup target add wasm32-unknown-unknown`
- Trunk (WASM web bundler): `cargo install trunk`

### Common Commands

**Development server:**
```bash
trunk serve
```
Starts a local development server at `http://localhost:8080` with hot reload.

**Production build:**
```bash
trunk build --release
```
Outputs optimized WebAssembly bundle to `dist/` directory.

**Run tests:**
```bash
cargo test
```
The project uses Rust's built-in test framework. Tests can be added using `#[cfg(test)]` modules within source files.

**Check compilation:**
```bash
cargo check
```
Fast syntax and type checking without full compilation.

**Format code:**
```bash
cargo fmt
```
Formats Rust code according to standard conventions.

**Lint code:**
```bash
cargo clippy
```
Runs the Clippy linter for additional code quality checks.

## Architecture

The application is contained within a single `src/main.rs` file with the following structure:

### Core Data Types
- `Position`: Grid coordinates (x, y)
- `Direction`: Enum for snake movement (Up, Down, Left, Right)
- `Snake`: Contains body segments, current direction, and next direction. Handles movement, growth, collision detection, and direction changes with 180-degree turn prevention.
- `Food`: Randomly positioned with respawn logic that avoids snake collisions.
- `Game`: Main game state combining snake, food, score, game-over flag, and speed. Handles game updates, scoring, speed increases, and keyboard input.

### Yew Components
- `GameComponent`: Main UI component that renders the game grid, snake, food, and score display. Manages keyboard event handling and the game loop interval.
- `App`: Root component that initializes the game state.

### Key Constants
- `GRID_SIZE`: 20x20 game grid
- `CELL_SIZE`: 20 pixels per grid cell
- `INITIAL_SPEED`: 150ms per move (decreases as score increases)

### Game Loop
The game uses `gloo_timers::callback::Interval` to trigger updates at the current speed. Keyboard events are captured via `web_sys` and processed by `Game::handle_key()`.

### Rendering
The game grid is rendered as an SVG with:
- Gray grid background
- Blue head and green body segments for the snake
- Red circle for food
- Bootstrap-styled UI components for score, status, and controls

## Build Configuration

### Trunk.toml
- Build target: `wasm32-unknown-unknown`
- Development server port: 8080
- Release builds enabled by default
- Incremental compilation enabled

### Cargo.toml Dependencies
- `yew`: Rust/WASM web framework with Client-Side Rendering (CSR) feature
- `wasm-bindgen`, `web-sys`, `js-sys`: WebAssembly/JavaScript interop
- `rand`: Random number generation for food placement
- `gloo-timers`: Timer utilities for game loop
- `wasm-logger`, `log`: Console logging in WebAssembly
- `console_error_panic_hook`: Better panic messages in browser console

## File Structure
```
web_snake_game/
├── src/main.rs          # All game logic and UI components
├── Cargo.toml          # Rust dependencies
├── Trunk.toml          # Build configuration
├── index.html          # HTML entry point with Bootstrap CSS
└── dist/               # Compiled output (generated)
```

## Testing
Tests can be added using Rust's `#[cfg(test)]` attribute within source files. Run tests with `cargo test`. The project currently has no test coverage but follows patterns compatible with Rust's testing framework.

## Development Notes
- The snake wraps around grid edges using modulo arithmetic
- Speed increases every 50 points (speed decreases by 20ms, minimum 50ms)
- Space bar restarts the game when game over
- Bootstrap classes are used for responsive styling
- All game state is managed within the `Game` struct and updated immutably via Yew's `UseStateHandle`