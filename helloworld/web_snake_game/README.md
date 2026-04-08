# Snake Game in Rust + Yew

A classic Snake game built with Rust and Yew framework, compiled to WebAssembly.

## Features

- Classic Snake gameplay with keyboard controls
- Responsive SVG-based rendering
- Score tracking and speed increases
- Game over detection and restart
- Bootstrap-styled UI

## How to Run

### Prerequisites

- Rust toolchain (stable)
- `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- Trunk: `cargo install trunk`

### Development

1. Clone the repository
2. Install dependencies: `cargo build`
3. Start development server: `trunk serve`
4. Open browser to `http://localhost:8080`

### Build for Production

```bash
trunk build --release
```

The output will be in the `dist` directory.

## Controls

- **Arrow Keys** or **WASD**: Control snake direction
- **Space**: Restart game when game over

## Game Rules

1. Control the snake to eat the red food
2. Each food gives 10 points
3. Avoid colliding with yourself
4. The snake wraps around the edges
5. Speed increases every 50 points

## Technology Stack

- **Rust**: Systems programming language
- **Yew**: Rust/WASM framework for web apps
- **WebAssembly**: High-performance web binary format
- **Bootstrap**: CSS framework for styling
- **Trunk**: WASM web application bundler

## Project Structure

```
src/
  main.rs          # Main application and game logic
Cargo.toml         # Rust dependencies
Trunk.toml         # Build configuration
index.html         # HTML entry point
```

## License

MIT