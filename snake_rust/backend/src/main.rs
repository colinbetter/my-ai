// =============================================================================
// Snake Game Backend API - Rust + Actix-web
// =============================================================================
//
// This file implements the backend API for the Snake game, providing:
// - User authentication (JWT-based)
// - Score persistence and leaderboard
// - User statistics and game history
//
// Architecture Overview:
// - Actix-web: Async web framework for Rust
// - SQLx: Type-safe SQL query builder for SQLite
// - JWT (JSON Web Tokens): Stateless authentication
// - BCrypt: Password hashing for security
// - Tracing: Structured logging for debugging and monitoring
//
// API Endpoints:
// - /api/register - User registration
// - /api/login - User login (returns JWT)
// - /api/validate - Validate JWT token
// - /api/refresh - Refresh JWT token
// - /api/scores - Submit game score
// - /api/leaderboard - Get leaderboard
// - /api/scores/user - Get user's game history
// - /api/stats - Get user statistics
// - /health - Health check endpoint
//
// Security Features:
// - CORS protection for cross-origin requests
// - JWT authentication with refresh tokens
// - Password hashing with bcrypt
// - Input validation and sanitization

// Module imports - each file contains related functionality
mod config;      // Configuration and environment variables
mod database;    // Database connection and migrations
mod error;       // Custom error types
mod handlers;    // Request handlers (API endpoints)
mod middleware;  // Middleware (authentication, CORS, etc.)
mod models;      // Data models and schemas

use std::io;

// Web framework imports
use actix_cors::Cors;                  // Cross-Origin Resource Sharing middleware
use actix_web::{
    middleware::{Logger, NormalizePath},  // Built-in middleware
    web, App, HttpServer,              // Web server components
};

// Utility imports
use dotenv::dotenv;                    // Environment variable loading
use tracing::{info, Level};            // Logging utilities
use tracing_subscriber::FmtSubscriber; // Structured logging

// Local module imports
use crate::{
    config::Settings,                   // Application configuration
    database::{create_pool, run_migrations},  // Database utilities
    handlers::{auth, scores},          // API endpoint handlers
    middleware::auth::AuthMiddlewareFactory, // Authentication middleware
};

// =============================================================================
// Main Function - Application Entry Point
// =============================================================================
//
// The main function sets up and runs the web server. This is where:
// - Environment variables are loaded
// - Logging is initialized
// - Database connection is established
// - API routes are configured
// - Server is started and runs until shutdown
//
// Async/Await in Rust:
// - #[actix_web::main] enables async main function
// - Functions marked async can use await for non-blocking operations
// - All I/O operations are asynchronous for high performance
//
// Error Handling:
// - ? operator propagates errors up the call stack
// - expect() converts Result to panic (used here for setup failures)
// - In production, would use proper error handling and recovery

/// Application entry point - starts the web server
///
/// This function:
/// 1. Loads environment variables from .env file
/// 2. Sets up structured logging
/// 3. Loads application configuration
/// 4. Creates database connection pool
/// 5. Runs database migrations
/// 6. Creates service instances
/// 7. Configures and starts the HTTP server
///
/// Returns Result for error handling (io::Result<()> for I/O errors)
#[actix_web::main] // Enables async runtime for Actix-web
async fn main() -> io::Result<()> {
    // ---------------------------------------------------------------------
    // 1. Load Environment Variables
    // ---------------------------------------------------------------------
    // dotenv::ok() loads variables from .env file if it exists
    // .ok() ignores if file doesn't exist (no panic)
    dotenv().ok();

    // ---------------------------------------------------------------------
    // 2. Initialize Tracing (Structured Logging)
    // ---------------------------------------------------------------------
    // Tracing is a framework for structured, event-driven logging
    // FmtSubscriber formats logs for console output
    // with_max_level(Level::INFO) filters to show INFO and above
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();

    // Set global default subscriber (only needs to be done once)
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");

    info!("Starting Snake Game Backend...");

    // ---------------------------------------------------------------------
    // 3. Load Application Configuration
    // ---------------------------------------------------------------------
    // Settings::new() loads configuration from environment variables
    // expect() will panic if configuration fails (fatal error for setup)
    let settings = Settings::new().expect("Failed to load configuration");
    info!("Configuration loaded: {:?}", settings);

    // ---------------------------------------------------------------------
    // 4. Create Database Connection Pool
    // ---------------------------------------------------------------------
    // create_pool() creates a connection pool for database connections
    // Pool manages multiple connections for better performance
    // .await pauses until pool is created
    let pool = create_pool(&settings)
        .await
        .expect("Failed to create database pool");

    // ---------------------------------------------------------------------
    // 5. Run Database Migrations
    // ---------------------------------------------------------------------
    // run_migrations() creates tables and applies schema changes
    // This ensures the database is up-to-date when the app starts
    run_migrations(&pool)
        .await
        .expect("Failed to run database migrations");

    // ---------------------------------------------------------------------
    // 6. Create Services
    // ---------------------------------------------------------------------
    // Services hold shared state (database pool, config)
    // clone() creates owned copies (Arc underneath for cheap cloning)
    let auth_service = auth::AuthService::new(pool.clone(), &settings);
    let scores_service = scores::Service::new(pool.clone());

    info!("Starting server on {}", settings.server_address());

    // Clone settings for use in server closure (each worker needs its own copy)
    let settings_clone = settings.clone();

    // ---------------------------------------------------------------------
    // 7. Configure and Start HTTP Server
    // ---------------------------------------------------------------------
    HttpServer::new(move || {
        // Create service instances for each worker thread
        let auth_service_clone = auth_service.clone();
        let scores_service_clone = scores_service.clone();

        // Create authentication middleware for this worker
        let auth_middleware = AuthMiddlewareFactory::new(auth_service_clone.clone());

        // Configure CORS (Cross-Origin Resource Sharing)
        // Needed because frontend runs on different port (localhost:8080)
        let origins_clone = settings_clone.cors.origins.clone();
        let cors = Cors::default()
            // Allow origins from configuration or localhost development
            .allowed_origin_fn(move |origin, _req_head| {
                let origin_str = origin.to_str().unwrap_or("");
                origins_clone.iter().any(|o| o == origin_str)
                    || origin_str.starts_with("http://localhost")
                    || origin_str.starts_with("http://127.0.0.1")
            })
            // Allowed HTTP methods
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
            // Allowed headers (including Authorization for JWT)
            .allowed_headers(vec![
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::ACCEPT,
                actix_web::http::header::CONTENT_TYPE,
            ])
            // Allow cookies for session management
            .supports_credentials()
            // Cache CORS preflight responses for 1 hour
            .max_age(3600);

        // Configure the application
        App::new()
            // Add services to app data (shared across handlers)
            .app_data(web::Data::new(auth_service_clone))
            .app_data(web::Data::new(scores_service_clone))
            // Add middleware (wraps all requests)
            .wrap(Logger::default()) // Log all requests
            .wrap(NormalizePath::trim()) // Normalize URL paths
            .wrap(cors) // Enable CORS
            .wrap(auth_middleware) // JWT authentication
            // Define routes (endpoints)
            // Health check endpoint (public)
            .route("/health", web::get().to(|| async { "OK" }))
            // Authentication endpoints (public)
            .route("/api/register", web::post().to(auth::register_handler))
            .route("/api/login", web::post().to(auth::login_handler))
            .route("/api/validate", web::get().to(auth::validate_handler))
            .route("/api/refresh", web::post().to(auth::refresh_handler))
            .route("/api/me", web::get().to(auth::get_me_handler))
            // Score endpoints (require authentication)
            .route("/api/scores", web::post().to(scores::submit_score_handler))
            .route("/api/leaderboard", web::get().to(scores::get_leaderboard_handler))
            .route("/api/scores/user", web::get().to(scores::get_game_history_handler))
            .route("/api/stats", web::get().to(scores::get_user_stats_handler))
    })
    // Bind to the configured address
    .bind(settings.server_address())?
    // Run the server (awaits shutdown signal)
    .run()
    .await
}

