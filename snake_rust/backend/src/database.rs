use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use tracing::info;

use crate::{config::Settings, error::Result};

pub type DbPool = SqlitePool;

pub async fn create_pool(settings: &Settings) -> Result<DbPool> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&settings.database.url)
        .await
        .map_err(|e| {
            tracing::error!("Failed to create database pool: {}", e);
            crate::error::AppError::DatabaseError(e)
        })?;

    info!("Database pool created successfully");
    Ok(pool)
}

pub async fn run_migrations(pool: &DbPool) -> Result<()> {
    info!("Running database migrations...");

    // Create users table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT UNIQUE NOT NULL,
            email TEXT UNIQUE NOT NULL,
            password_hash TEXT NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create users table: {}", e);
        crate::error::AppError::DatabaseError(e)
    })?;

    // Create game_records table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS game_records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            score INTEGER NOT NULL,
            snake_length INTEGER NOT NULL,
            game_duration INTEGER,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        )
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create game_records table: {}", e);
        crate::error::AppError::DatabaseError(e)
    })?;

    // Create indexes
    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_game_records_user_id ON game_records(user_id)
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create user_id index: {}", e);
        crate::error::AppError::DatabaseError(e)
    })?;

    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_game_records_score ON game_records(score DESC)
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create score index: {}", e);
        crate::error::AppError::DatabaseError(e)
    })?;

    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_game_records_created_at ON game_records(created_at DESC)
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to create created_at index: {}", e);
        crate::error::AppError::DatabaseError(e)
    })?;

    info!("Database migrations completed successfully");
    Ok(())
}