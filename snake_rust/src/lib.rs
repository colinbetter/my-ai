// ===================================================================
// Snake Game - Rust + WebAssembly Implementation
// ===================================================================
//
// This file contains the core game logic for a Snake game compiled to WebAssembly.
// The game runs in the browser and provides a classic Snake experience with modern
// arcade aesthetics.
//
// Key Features:
// - WebAssembly compilation for high performance in the browser
// - Classic Snake gameplay with wrapping walls
// - Score tracking and collision detection
// - Responsive controls for keyboard input
//
// Rust Concepts Used:
// - Structs and Enums for game state management
// - Trait implementations for game logic
// - Mutable references for state updates
// - Pattern matching for direction handling
// - Collections (VecDeque) for efficient snake movement
//
// Frameworks/Libraries:
// - wasm-bindgen: Rust to JavaScript interoperability
// - rand: Random number generation for food placement
// - std::collections: Standard library collections

use rand::seq::SliceRandom;
use std::collections::VecDeque;
use wasm_bindgen::prelude::*;

// =============================================================================
// Direction Enum - Game Movement Controls
// =============================================================================
//
// Rust Enum: A type that can be one of several variants.
// #[wasm_bindgen] exposes this enum to JavaScript.
// #[derive(Clone, Copy, PartialEq)] automatically implements:
// - Clone: Can be copied (important for passing between JS and Rust)
// - Copy: When Clone is derived, Copy is also derived for Copy types
// - PartialEq: Equality comparison (can check if directions are the same)
//
// The Direction enum represents the four possible movement directions in the game.
// This ensures type safety - we can't accidentally use an invalid direction.

#[wasm_bindgen]
#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Up,      // Move upward (decrease Y coordinate)
    Down,    // Move downward (increase Y coordinate)
    Left,    // Move left (decrease X coordinate)
    Right,   // Move right (increase X coordinate)
}

// =============================================================================
// Position Struct - 2D Coordinate System
// =============================================================================
//
// Rust Struct: A custom data type that groups related fields together.
// #[wasm_bindgen] exposes this struct to JavaScript with public fields.
// #[derive(Clone, Copy, PartialEq)] as above - makes it easy to work with.
//
// Position represents a point on the game grid using X and Y coordinates.
// Using usize (unsigned size) because:
// - Grid coordinates are always non-negative
// - usize matches array/index sizes in Rust
// - More efficient for array access than signed integers

#[wasm_bindgen]
#[derive(Clone, Copy, PartialEq)]
pub struct Position {
    pub x: usize,  // Horizontal position (column index)
    pub y: usize,  // Vertical position (row index)
}

// =============================================================================
// SnakeGame Struct - Main Game State Container
// =============================================================================
//
// This struct holds all the game state and implements the game logic.
// It's exposed to JavaScript via #[wasm_bindgen] so the web frontend can call its methods.
//
// Fields:
// - width/height: Game board dimensions
// - snake: Collection of positions representing the snake's body
// - food: Position where food is currently located
// - direction/next_direction: Current and requested movement directions
// - score: Player's current score
// - game_over: Flag indicating if the game has ended
// - just_started: Flag to handle initial game state

#[wasm_bindgen]
pub struct SnakeGame {
    width: usize,              // Game board width in cells
    height: usize,             // Game board height in cells
    snake: VecDeque<Position>, // Snake body (head at front, tail at back)
    food: Position,           // Current food position
    direction: Direction,     // Current movement direction
    next_direction: Direction, // Requested next direction (prevents 180-degree turns)
    score: usize,             // Current score (10 points per food)
    game_over: bool,          // Game over flag
    just_started: bool,       // Special state for initial rendering
}

// =============================================================================
// SnakeGame Implementation Block
// =============================================================================
//
// This block implements methods for the SnakeGame struct.
// #[wasm_bindgen] makes these methods callable from JavaScript.
//
// Key Concepts:
// - impl blocks group methods for a type
// - pub methods are public (callable from JS)
// - &self means "borrow self immutably" (read-only access)
// - &mut self means "borrow self mutably" (can modify the struct)
// - Self refers to the current struct type (SnakeGame)

#[wasm_bindgen]
impl SnakeGame {
    // =========================================================================
    // Constructor - Create New Game Instance
    // =========================================================================
    //
    // #[wasm_bindgen(constructor)] marks this as the JavaScript constructor.
    // When called with `new SnakeGame(width, height)` from JavaScript.
    //
    // Rust Concepts:
    // - let mut snake: Create mutable variable for VecDeque
    // - snake.push_back(): Add element to the end of the deque
    // - struct initialization with field shorthand syntax
    // - method chaining: game.spawn_food() returns Self, so we can return game

    /// Creates a new Snake game instance
    ///
    /// # Arguments
    /// * `width` - Game board width (number of cells)
    /// * `height` - Game board height (number of cells)
    ///
    /// # Returns
    /// A new SnakeGame instance with initial state
    ///
    /// # Example
    /// ```javascript
    /// const game = new SnakeGame(20, 20);
    /// ```
    #[wasm_bindgen(constructor)]
    pub fn new(width: usize, height: usize) -> SnakeGame {
        // Create snake with initial position at center of board
        let mut snake = VecDeque::new();
        snake.push_back(Position {
            x: width / 2,  // Center X position
            y: height / 2, // Center Y position
        });

        // Initialize game state
        let mut game = SnakeGame {
            width,
            height,
            snake,
            food: Position { x: 0, y: 0 }, // Will be set by spawn_food()
            direction: Direction::Right,    // Start moving right
            next_direction: Direction::Right, // Initial direction request
            score: 0,                       // Start with 0 points
            game_over: false,              // Game is active
            just_started: true,            // Special rendering state
        };

        // Place first food item
        game.spawn_food();
        game // Return the initialized game
    }

    // =========================================================================
    // spawn_food - Place Food at Random Valid Position
    // =========================================================================
    //
    // This method finds a random empty position on the grid and places food there.
    // Food cannot be placed on the snake's body.
    //
    // Rust Concepts Used:
    // - &mut self: Takes mutable reference to modify game state
    // - rand::thread_rng(): Gets thread-local random number generator
    // - Iterator methods: flat_map, map, collect, filter, choose
    // - Option<&T>: Using if let Some() for safe value extraction
    // - Vec: Dynamic array for collecting positions
    //
    // Performance Notes:
    // - This creates a vector of all positions - could be optimized for large grids
    // - VecDeque.contains() is O(n) - could use HashSet for O(1) lookup

    /// Places food at a random position not occupied by the snake
    ///
    /// This method:
    /// 1. Generates all possible positions on the grid
    /// 2. Filters out positions occupied by the snake
    /// 3. Randomly selects from available positions
    /// 4. Places food at the selected position
    fn spawn_food(&mut self) {
        // Get thread-local random number generator
        let mut rng = rand::thread_rng();

        // Create vector of all positions on the grid
        // flat_map: For each X, generate all Y positions
        // map: Convert (x, y) tuples to Position structs
        let all_positions: Vec<Position> = (0..self.width)
            .flat_map(|x| (0..self.height).map(move |y| Position { x, y }))
            .collect();

        // Filter out positions occupied by the snake
        // into_iter(): Convert Vec into an iterator that consumes the Vec
        // filter(): Keep only positions where snake doesn't exist
        let available: Vec<Position> = all_positions
            .into_iter()
            .filter(|pos| !self.snake.contains(pos))
            .collect();

        // Choose random position from available spots
        // available.choose() returns Option<&Position> because vector might be empty
        if let Some(&pos) = available.choose(&mut rng) {
            self.food = pos; // Place food at selected position
        }
    }

    // =========================================================================
    // set_direction - Update Movement Direction
    // =========================================================================
    //
    // Sets the requested direction for the snake, preventing 180-degree turns
    // which would cause the snake to immediately collide with itself.
    //
    // Game Design:
    // - next_direction stores the requested direction change
    // - update() applies the direction on the next game tick
    // - This allows multiple direction inputs before they're processed
    //
    // Safety Feature:
    // - Snake cannot reverse into itself (e.g., can't go right then immediately left)

    /// Sets the snake's movement direction
    ///
    /// Prevents the snake from reversing into itself by checking for
    /// 180-degree turns. Direction change is stored and applied on
    /// the next game update.
    ///
    /// # Arguments
    /// * `direction` - The new direction to move in
    pub fn set_direction(&mut self, direction: Direction) {
        // Prevent 180-degree turns that would cause immediate death
        // This pattern checking ensures the snake can't:
        // - Go Right when currently moving Left
        // - Go Left when currently moving Right
        // - Go Down when currently moving Up
        // - Go Up when currently moving Down
        if (self.direction == Direction::Left && direction != Direction::Right)
            || (self.direction == Direction::Right && direction != Direction::Left)
            || (self.direction == Direction::Up && direction != Direction::Down)
            || (self.direction == Direction::Down && direction != Direction::Up)
        {
            self.next_direction = direction; // Store valid direction change
        }
    }

    // =========================================================================
    // update - Main Game Tick Logic
    // =========================================================================
    //
    // This is the core game loop method that advances the game state by one step.
    // It's called on each game tick (e.g., every 200ms) to update the snake's position,
    // check for collisions, and handle food consumption.
    //
    // Game Flow:
    // - Check if game is over (return early if true)
    // - Update direction from requested next direction
    // - Calculate new head position
    // - Check for self-collision
    // - Add new head
    // - Check if food is eaten
    // - Either grow snake (food eaten) or remove tail (no food)
    //
    // Rust Concepts:
    // - Pattern matching with match for direction handling
    // - Modulo arithmetic (%) for wrapping around edges
    // - Early returns with `return` to exit function early
    // - VecDeque operations: push_front() (add head), pop_back() (remove tail)
    // - Option handling with if let Some()

    /// Updates the game state by one tick
    ///
    /// This method:
    /// - Updates snake position based on current direction
    /// - Handles wrapping around screen edges
    /// - Checks for collisions with self
    /// - Handles food consumption and growth
    /// - Updates score and game over state
    pub fn update(&mut self) {
        // Don't update if game is over
        if self.game_over {
            return;
        }

        // Apply requested direction (prevents 180-degree turns)
        self.just_started = false;
        self.direction = self.next_direction;

        // Get current head position or end game if snake is empty
        let head = if let Some(head) = self.snake.front() {
            head
        } else {
            self.game_over = true; // Snake has no body - game over
            return;
        };

        // Calculate new head position based on direction
        // Pattern matching is a powerful Rust feature for handling different enum cases
        let new_head = match self.direction {
            // Move up: decrease Y coordinate, wrap around top edge
            Direction::Up => Position {
                x: head.x, // X stays the same
                y: if head.y == 0 {
                    self.height - 1 // Wrap to bottom
                } else {
                    head.y - 1 // Move up one cell
                },
            },
            // Move down: increase Y coordinate, wrap around bottom edge
            Direction::Down => Position {
                x: head.x, // X stays the same
                y: (head.y + 1) % self.height, // Wrap using modulo
            },
            // Move left: decrease X coordinate, wrap around left edge
            Direction::Left => Position {
                x: if head.x == 0 {
                    self.width - 1 // Wrap to right
                } else {
                    head.x - 1 // Move left one cell
                },
                y: head.y, // Y stays the same
            },
            // Move right: increase X coordinate, wrap around right edge
            Direction::Right => Position {
                x: (head.x + 1) % self.width, // Wrap using modulo
                y: head.y, // Y stays the same
            },
        };

        // Check if snake collides with itself
        // VecDeque.contains() checks if any body segment matches the new head
        if self.snake.contains(&new_head) {
            self.game_over = true; // Collision detected - game over
            return;
        }

        // Add new head to snake (grows snake)
        self.snake.push_front(new_head);

        // Check if snake ate the food
        if new_head == self.food {
            // Increase score by 10 points
            self.score += 10;
            // Spawn new food at random position
            self.spawn_food();
        } else {
            // No food eaten - remove tail to keep snake same length
            self.snake.pop_back();
        }
    }

    // =========================================================================
    // reset - Restart Game with Fresh State
    // =========================================================================
    //
    // Resets the game to its initial state while preserving the board dimensions.
    // This method is called when the player wants to start a new game.
    //
    // Reset Steps:
    // 1. Clear snake body
    // 2. Place snake at center position
    // 3. Reset direction to right
    // 4. Reset score to 0
    // 5. Reset game state flags
    // 6. Spawn new food
    //
    // Rust Concepts:
    // - clear(): Empties the VecDeque
    // - push_back(): Adds element to the end
    // - Field assignment to reset values
    // - Method chaining for spawn_food()

    /// Resets the game to initial state
    ///
    /// This method:
    /// - Clears the snake body and repositions it at center
    /// - Resets score to 0
    /// - Sets game over flag to false
    /// - Spawns new food at random position
    /// - Prepares game for fresh start
    pub fn reset(&mut self) {
        // Clear snake and place at center
        self.snake.clear();
        self.snake.push_back(Position {
            x: self.width / 2, // Center X
            y: self.height / 2, // Center Y
        });

        // Reset game state
        self.direction = Direction::Right; // Start moving right
        self.next_direction = Direction::Right; // Initial direction request
        self.score = 0; // Reset score
        self.game_over = false; // Game is active
        self.just_started = true; // Initial rendering state

        // Place new food item
        self.spawn_food();
    }

    // Getters for rendering
    pub fn get_snake_length(&self) -> usize {
        self.snake.len()
    }

    pub fn get_snake_x(&self, index: usize) -> Option<usize> {
        self.snake.get(index).map(|p| p.x)
    }

    pub fn get_snake_y(&self, index: usize) -> Option<usize> {
        self.snake.get(index).map(|p| p.y)
    }

    pub fn get_food_x(&self) -> usize {
        self.food.x
    }

    pub fn get_food_y(&self) -> usize {
        self.food.y
    }

    pub fn get_score(&self) -> usize {
        self.score
    }

    pub fn is_game_over(&self) -> bool {
        self.game_over
    }

    pub fn is_just_started(&self) -> bool {
        self.just_started
    }

    pub fn get_width(&self) -> usize {
        self.width
    }

    pub fn get_height(&self) -> usize {
        self.height
    }
}
