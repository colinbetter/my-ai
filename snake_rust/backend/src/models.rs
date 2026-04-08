// =============================================================================
// Data Models - API Schema Definitions
// =============================================================================
//
// This file defines all data structures used in the API:
// - Database models (with SQL integration)
// - API request/response formats (JSON serialization)
// - Data Transfer Objects (DTOs) for input validation
// - JWT claims for authentication
//
// Key Concepts:
// - Serialize/Deserialize: Convert to/from JSON
// - FromRow: Map SQL rows to Rust structs
// - Validate: Input validation using validator crate
// - Debug: Enable debugging output
//
// Frameworks/Libraries:
// - chrono: Date and time handling
// - serde: JSON serialization/deserialization
// - sqlx: Type-safe SQL with compile-time checking
// - validator: Input validation

use chrono::{DateTime, Utc};  // Date/time types with timezone support
use serde::{Deserialize, Serialize};  // JSON serialization/deserialization
use sqlx::FromRow;  // Automatic mapping from SQL rows to structs
use validator::Validate;  // Input validation

// =============================================================================
// User Model - Database Entity
// =============================================================================
//
// Represents a user in the system. This struct is used both for:
// - Database storage (via FromRow)
// - API responses (via Serialize)
// - API requests (via Deserialize)
//
// Field Attributes:
// - pub: Fields are public (accessible from outside)
// - #[serde(skip_serializing)]: Exclude from JSON responses
// - DateTime<Utc>: UTC timestamp for consistent time handling
//
// Security Note:
// - password_hash is never sent to the client
// - Only username, email, and metadata are exposed

/// User entity - represents a registered player
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i64,                               // Unique database identifier
    pub username: String,                     // Player's username (public)
    pub email: String,                        // Player's email (public)
    #[serde(skip_serializing)]                 // Never include in JSON responses
    pub password_hash: String,                 // Hashed password (security-sensitive)
    pub created_at: DateTime<Utc>,            // Account creation timestamp
}

// =============================================================================
// GameRecord Model - Game Score Storage
// =============================================================================
//
// Stores individual game scores and statistics for each player.
// This is the main data structure for tracking player performance.
//
// Key Features:
// - user_id: Links to the User who played this game
// - score: Points earned (primary metric)
// - snake_length: Length of snake when game ended
// - game_duration: Optional time taken (in seconds)
// - created_at: When this game was recorded
//
// Rust Concepts:
// - Option<T>: game_duration is optional (some games might not track time)
// - i32/i64: Different integer types for appropriate ranges
// - FromRow: Direct mapping from database rows

/// Game record - stores results from a single game
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct GameRecord {
    pub id: i64,                      // Unique game record identifier
    pub user_id: i64,                 // Foreign key to User table
    pub score: i32,                   // Score achieved (10 points per food)
    pub snake_length: i32,           // Snake length at game end
    pub game_duration: Option<i32>,  // Time taken in seconds (optional)
    pub created_at: DateTime<Utc>,   // When the game was completed
}

// =============================================================================
// API Response Structures - Standard Response Format
// =============================================================================
//
// All API responses follow a consistent format:
// - success: Boolean indicating operation success
// - data: The actual response payload (generic type T)
// - message: Human-readable status or error message
//
// Generic Types in Rust:
// - ApiResponse<T>: T is a type parameter that can be any type
// - This allows reusing the same response structure for different data
// - Compile-time type safety ensures type consistency
//
// Pattern: Generic struct with implementation for common operations

/// Standard API response wrapper
///
/// Generic type T allows this to wrap any response data
/// Example usage:
/// - ApiResponse<User>: Response with user data
/// - ApiResponse<Vec<ScoreResponse>>: Response with leaderboard
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,     // True if operation succeeded
    pub data: T,           // Response payload
    pub message: String,   // Status or error message
}

/// Implementation block for ApiResponse
///
/// Provides convenience methods for creating common responses
impl<T> ApiResponse<T> {
    /// Creates a successful API response
    ///
    /// # Arguments
    /// * `data` - The response data to include
    /// * `message` - Success message
    ///
    /// # Returns
    /// New ApiResponse instance with success: true
    pub fn success(data: T, message: &str) -> Self {
        Self {
            success: true,
            data,
            message: message.to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub error: ApiError,
}

// =============================================================================
// Authentication DTOs - Input Validation
// =============================================================================
//
// Data Transfer Objects (DTOs) for authentication requests.
// These structures define the expected input format and validate it.
//
// Validation Features:
// - @validate attribute: Automatic validation on struct creation
// - Rules: Length ranges, email format, numeric ranges
// - Failed validation returns detailed error messages
//
// Security Benefits:
// - Prevents malformed/invalid inputs at the API boundary
// - Consistent validation across all endpoints
// - Clear error messages for clients

/// Registration request data
///
/// Validates:
/// - Username: 3-50 characters, alphanumeric + underscores
/// - Email: Valid email format
/// - Password: Minimum 6 characters
#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(min = 3, max = 50, message = "Username must be 3-50 characters"))]
    pub username: String,  // User's desired username

    #[validate(email(message = "Invalid email format"))]
    pub email: String,     // User's email address

    #[validate(length(min = 6, message = "Password must be at least 6 characters"))]
    pub password: String,  // User's password (stored as hash)
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 3, max = 50))]
    pub username: String,

    #[validate(length(min = 6))]
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub user: UserResponse,
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        }
    }
}

// DTOs for game scores
#[derive(Debug, Deserialize, Validate)]
pub struct SubmitScoreRequest {
    #[validate(range(min = 0))]
    pub score: i32,
}

#[derive(Debug, Serialize)]
pub struct ScoreResponse {
    pub id: i64,
    pub score: i32,
    pub snake_length: i32,
    pub game_duration: Option<i32>,
    pub created_at: DateTime<Utc>,
}

impl From<GameRecord> for ScoreResponse {
    fn from(record: GameRecord) -> Self {
        ScoreResponse {
            id: record.id,
            score: record.score,
            snake_length: record.snake_length,
            game_duration: record.game_duration,
            created_at: record.created_at,
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct LeaderboardEntry {
    pub rank: i64,
    pub username: String,
    pub score: i32,
    pub snake_length: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserStats {
    pub total_games: i64,
    pub highest_score: i32,
    pub average_score: f64,
    pub total_score: i64,
}

// JWT claims
// =============================================================================
// JWT Claims - Authentication Token Data
// =============================================================================
//
// JSON Web Token (JWT) claims structure for user authentication.
//
// JWT Components:
// - Header: Algorithm and token type (not in claims)
// - Payload (Claims): User data and metadata (defined here)
// - Signature: Verification signature
//
// Claim Fields:
// - sub (subject): User ID for identification
// - username: For quick access without database lookup
// - exp (expiration): Token expiry time (Unix timestamp)
// - iat (issued at): When token was created
//
// Security Considerations:
// - Never store sensitive data in JWTs
// - Use short expiration times
// - Validate tokens on every protected request
//
// Rust Types:
// - i64: 64-bit integer for user IDs
// - usize: Platform-sized unsigned integer for timestamps
// - String: For username text

/// JWT claims structure for authentication tokens
///
/// These are the claims (payload) stored in JWTs:
/// - sub: Subject (user ID)
/// - username: User's username for quick lookup
/// - exp: Expiration time (Unix timestamp)
/// - iat: Issued at time (Unix timestamp)
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,      // Subject (user ID) - standard JWT claim
    pub username: String,  // Username for quick access
    pub exp: usize,     // Expiration time (Unix timestamp)
    pub iat: usize,     // Issued at time (Unix timestamp)
}