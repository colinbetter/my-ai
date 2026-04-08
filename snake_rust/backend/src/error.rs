// =============================================================================
// Error Handling - Custom Error Types
// =============================================================================
//
// Implements comprehensive error handling for the API:
// - Custom error types for different failure scenarios
// - Automatic HTTP status code mapping
// - Structured error responses for clients
// - Logging for debugging
//
// Error Handling Pattern:
// 1. Define error enum with all possible error types
// 2. Implement Display for human-readable messages
// 3. Implement ResponseError for HTTP status mapping
// 4. Use Result<T, AppError> for error propagation
//
// Key Concepts:
// - enum: Define multiple related error types
// - trait: Implement behavior for types
// - From: Automatic type conversion
// - match: Pattern matching for error handling

use actix_web::{HttpResponse, ResponseError};  // HTTP error response traits
use sqlx::Error as SqlxError;              // SQLx database errors
use std::fmt;                              // Formatting traits

use crate::models::{ApiError, ErrorResponse};  // Error response structures

// =============================================================================
// AppError Enum - Centralized Error Types
// =============================================================================
//
// Defines all possible error types in the application.
// Each variant represents a specific failure scenario.
//
// Debug Derive:
// - Enables debugging output with {:?} formatter
// - Required for tracing and logging
//
// Error Categories:
// - DatabaseError: SQL/Database failures
// - AuthError: Authentication/authorization failures
// - ValidationError: Input validation failures
// - NotFound: Resource not found
// - InternalError: Unexpected server errors
// - BadRequest: Invalid client requests

/// Application error types
#[derive(Debug)]
pub enum AppError {
    DatabaseError(SqlxError),      // Database operation failed
    AuthError(String),            // Authentication/authorization failed
    ValidationError(String),      // Input validation failed
    NotFound(String),             // Requested resource not found
    InternalError,                // Unexpected internal error
    BadRequest(String),          // Invalid request format/data
}

// =============================================================================
// Type Conversions and Formatting
// =============================================================================

// From Trait: Automatic Error Conversion
// =======================================
//
// From trait allows automatic conversion between error types.
// When ? operator is used, Rust automatically calls from() if needed.
//
// Example: sqlx::Error -> AppError
// let result: Result<User, AppError> = user.get().await?; // calls from() automatically

impl From<SqlxError> for AppError {
    /// Convert SQLx errors to AppError
    fn from(err: SqlxError) -> Self {
        AppError::DatabaseError(err)
    }
}

// Display Trait: Human-Readable Error Messages
// ===========================================
//
// Display trait provides string representation for errors.
// Used with {} formatter and in error logging.
//
// Pattern Matching:
// - match expression checks each error variant
// - write! macro writes formatted output to formatter
// -> fmt::Result indicates success/failure of formatting

impl fmt::Display for AppError {
    /// Format error message for humans and logs
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::DatabaseError(e) => write!(f, "Database error: {}", e),
            AppError::AuthError(msg) => write!(f, "Authentication error: {}", msg),
            AppError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            AppError::NotFound(msg) => write!(f, "Not found: {}", msg),
            AppError::InternalError => write!(f, "Internal server error"),
            AppError::BadRequest(msg) => write!(f, "Bad request: {}", msg),
        }
    }
}

// =============================================================================
// ResponseError Trait - HTTP Error Response Mapping
// =============================================================================
//
// ResponseError trait converts AppError to HTTP responses.
// This is automatically called by Actix-web when an error occurs.
//
// Features:
// - Maps error types to appropriate HTTP status codes
// - Creates structured JSON responses for clients
// - Logs errors for debugging
// - Hides internal details from clients
//
// HTTP Status Codes:
// - 400 Bad Request: Invalid input format
// - 401 Unauthorized: Authentication failed
// - 404 Not Found: Resource not found
// - 500 Internal Server Error: Server errors

impl ResponseError for AppError {
    /// Convert error to HTTP response
    ///
    /// This method:
    /// 1. Matches on the error type
    /// 2. Logs the error for debugging
    /// 3. Returns appropriate HTTP status code
    /// 4. Creates structured JSON error response
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::DatabaseError(err) => {
                // Log detailed error for debugging
                tracing::error!("Database error: {}", err);
                // Return generic message to client
                HttpResponse::InternalServerError().json(ErrorResponse {
                    success: false,
                    error: ApiError {
                        code: "DATABASE_ERROR".to_string(),
                        message: "An internal database error occurred".to_string(),
                    },
                })
            }
            AppError::AuthError(msg) => {
                // Return authentication error with 401 status
                HttpResponse::Unauthorized().json(ErrorResponse {
                    success: false,
                    error: ApiError {
                        code: "AUTH_ERROR".to_string(),
                        message: msg.to_string(),
                    },
                })
            }
            AppError::ValidationError(msg) => {
                // Return validation error with 400 status
                HttpResponse::BadRequest().json(ErrorResponse {
                    success: false,
                    error: ApiError {
                        code: "VALIDATION_ERROR".to_string(),
                        message: msg.to_string(),
                    },
                })
            }
            AppError::NotFound(msg) => {
                // Return not found error with 404 status
                HttpResponse::NotFound().json(ErrorResponse {
                    success: false,
                    error: ApiError {
                        code: "NOT_FOUND".to_string(),
                        message: msg.to_string(),
                    },
                })
            }
            AppError::InternalError => {
                // Return generic internal server error
                HttpResponse::InternalServerError().json(ErrorResponse {
                    success: false,
                    error: ApiError {
                        code: "INTERNAL_SERVER_ERROR".to_string(),
                        message: "An internal server error occurred".to_string(),
                    },
                })
            }
            AppError::BadRequest(msg) => {
                // Return bad request error with 400 status
                HttpResponse::BadRequest().json(ErrorResponse {
                    success: false,
                    error: ApiError {
                        code: "BAD_REQUEST".to_string(),
                        message: msg.to_string(),
                    },
                })
            }
        }
    }
}

// =============================================================================
// Type Alias for Result
// =============================================================================

/// Result type alias for API handlers
///
/// Uses AppError as the error type consistently across the application.
/// This reduces boilerplate and ensures consistent error handling.
///
/// Example usage:
/// pub async fn register_user(
///     req: web::Json<RegisterRequest>
/// ) -> Result<ApiResponse<AuthResponse>, AppError> {
///     // Handler implementation
/// }
pub type Result<T> = std::result::Result<T, AppError>;

pub type Result<T> = std::result::Result<T, AppError>;