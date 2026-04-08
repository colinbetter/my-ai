# 🐍 Snake Game · Arcade Edition

A retro-inspired Snake game built with **Rust** and compiled to **WebAssembly** for the web.

## Features

- **Rust Game Logic** - Fast, reliable snake mechanics compiled to WebAssembly
- **Classic Gameplay** - Grow your snake, avoid walls and yourself
- **Arcade Aesthetics** - Neon glow, scanlines, and pixel-perfect rendering
- **Responsive Controls** - Arrow keys, WASD, or buttons
- **Score Tracking** - Real-time score and snake length display

## Project Structure

```
├── src/
│   └── lib.rs              # Rust game logic (compiles to WASM)
├── Cargo.toml              # Rust dependencies
├── index.html              # Game interface & frontend
├── build.sh                # Build script
└── README.md               # This file
```

## Setup & Build

### Prerequisites

You'll need:
- **Rust** - [Install Rust](https://rustup.rs/)
- **wasm-pack** - Will be installed automatically by the build script

### Building

1. Clone/download this project
2. Navigate to the project directory
3. Run the build script:

```bash
chmod +x build.sh
./build.sh
```

Or manually build with:

```bash
wasm-pack build --target web --release
```

### Running

After building, start a local web server:

**Python 3:**
```bash
python3 -m http.server 8080
```

**Node.js (npx):**
```bash
npx http-server -p 8080
```

Then open `http://localhost:8080` in your browser.

## Controls

| Input | Action |
|-------|--------|
| `↑↓←→` or `WASD` | Move snake |
| `SPACE` | Start/Resume game |
| **Start Button** | Begin new game |
| **Reset Button** | Restart game |

## How to Play

1. Click **Start** or press **SPACE** to begin
2. Navigate the snake to eat the pink food pellet
3. Each food eaten grows your snake and increases your score
4. Avoid hitting walls (wraps around) and your own tail
5. Game over when you collide with yourself
6. Click **Reset** to play again

## Game Mechanics

- **Wrapping Walls** - Moving off one edge wraps you to the opposite side
- **Self-Collision** - Game ends if the snake hits itself
- **Score System** - Gain 10 points per food eaten
- **Progressive Difficulty** - Snake moves faster as it grows (more segments = same speed)

## Technical Details

### Rust/WebAssembly (`src/lib.rs`)
- `SnakeGame` struct manages game state
- `Direction` enum handles movement
- `Position` struct represents grid coordinates
- Uses `rand` crate for random food placement
- Compiled to WASM with `wasm-bindgen` for JS interop

### Frontend (`index.html`)
- Canvas-based 2D rendering
- 320x320 grid (20x20 cells)
- Real-time score/length display
- Arcade-inspired neon aesthetic with CSS animations
- Responsive keyboard controls with debouncing

## Customization

### Change Grid Size
Edit `index.html`:
```javascript
const GRID_SIZE = 20; // Change to desired grid size
```

### Adjust Game Speed
Edit `index.html`:
```javascript
}, 100); // Change 100ms to your desired tick rate
```

### Modify Colors
Edit CSS variables in `index.html`:
- `#00ff88` - Primary neon green
- `#ff006e` - Accent pink
- `#0a0e27` - Dark background

## Building for Production

For optimized builds, the `Cargo.toml` already includes release profile settings:
```toml
[profile.release]
opt-level = "z"      # Optimize for size
lto = true           # Link-time optimization
codegen-units = 1    # Better optimization (slower compile)
```

The compiled WASM file will be in `pkg/snake_game_bg.wasm` (~60-80KB after optimization).

## Browser Compatibility

Works on all modern browsers with WebAssembly support:
- Chrome/Edge 57+
- Firefox 52+
- Safari 11+

## License

Feel free to use, modify, and distribute this project.

## Credits

- Built with [Rust](https://www.rust-lang.org/)
- WebAssembly via [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen)
- Inspired by classic arcade games

Enjoy the game! 🎮
