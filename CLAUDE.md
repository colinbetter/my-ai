# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This repository contains multiple Snake game implementations built with different technologies:

1. **snake_rust/** - Rust/WebAssembly Snake game with backend API (main project)
2. **snake_java/** - Java web-based Snake game
3. **helloworld/web_snake_game/** - Rust/Yew framework Snake game

The primary focus is the `snake_rust` project, which includes both a frontend game and a backend API for authentication and score persistence.

## snake_rust Project

### Architecture

The project consists of two main components:

#### Frontend (Rust + WebAssembly)
- **Location**: `snake_rust/`
- **Game Logic**: `src/lib.rs` - Contains the `SnakeGame` struct with methods for game state management
- **Rendering**: `index.html` - Canvas-based frontend with arcade aesthetics
- **Build Tool**: Uses `wasm-pack` to compile Rust code to WebAssembly

#### Backend (Actix-web API)
- **Location**: `snake_rust/backend/`
- **Framework**: Actix-web with async runtime
- **Database**: SQLite with sqlx for database operations
- **Authentication**: JWT-based with bcrypt password hashing
- **Features**: User registration, login, score submission, leaderboard

### Common Commands

#### Frontend Development
```bash
# Build WebAssembly
cd snake_rust
wasm-pack build --target web --release

# Start local web server (Python)
python3 -m http.server 8080

# Start local web server (Node.js)
npx http-server -p 8080
```

#### Backend Development
```bash
# Install dependencies
cd snake_rust/backend
cargo build

# Run development server
cargo run

# Run tests
cargo test

# Check code
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy
```

### Database Setup

The backend uses SQLite. The database will be automatically created with migrations on first run. The database file is stored in the project root as `snake_game.db`.

### API Endpoints

- `POST /api/register` - User registration
- `POST /api/login` - User login (returns JWT token)
- `POST /api/scores` - Submit game score (requires auth)
- `GET /api/leaderboard` - Get leaderboard
- `GET /api/scores/user` - Get user's scores
- `GET /api/stats` - Get game statistics
- `POST /api/validate` - Validate JWT token
- `POST /api/refresh` - Refresh JWT token

### Frontend Integration

The frontend expects the backend to be running on `http://localhost:3000`. Key frontend components:
- `AuthManager` - Handles authentication state
- `ApiService` - Manages API calls with JWT tokens
- Game automatically submits score on game over

### Team Coordination

The project uses a team-based approach with the following members:
- `backend-dev` - Responsible for backend API development
- `frontend-dev` - Responsible for frontend API integration
- `tester` - Responsible for integration testing

Current tasks are tracked in the team system. Backend development must be completed before frontend integration and testing can proceed.

### Testing

Integration tests are located in `snake_rust/tests/`:
- `test_plan.md` - Overall testing strategy
- `test_cases.md` - Specific test cases
- `test_checklist.md` - Testing checklist
- `test_data.json` and `test_data.sql` - Test data

### Environment Variables

Create `.env` file in the backend directory:
```
DATABASE_URL=sqlite:./snake_game.db
JWT_SECRET=your_jwt_secret_here
CORS_ORIGIN=http://localhost:8080
```

## snake_java Project

Simple Java-based Snake game:
- **Run**: `start index.html` (Windows) or open directly in browser
- **Files**: `index.html`, `style.css`, `script.js`
- **Controls**: Arrow keys or WASD, Space to pause

## helloworld/web_snake_game Project

Rust + Yew framework implementation:
- **Build**: `trunk build --release`
- **Dev Server**: `trunk serve`
- **Output**: `dist/` directory
- **Framework**: Yew with SVG rendering
- **Styling**: Bootstrap CSS

### Project-Specific Commands
```bash
# Add WebAssembly target
rustup target add wasm32-unknown-unknown

# Install Trunk
cargo install trunk

# Run tests
cargo test
```

## Development Notes

1. **snake_rust** is the primary project with authentication and backend integration
2. All games use wrapping walls (snake appears on opposite side when hitting edges)
3. Frontend games score 10 points per food item
4. Backend API handles JWT authentication with refresh tokens
5. Database migrations are run automatically on server startup