use actix_web::{web, HttpResponse, HttpMessage};
use sqlx::SqlitePool;
use validator::Validate;

use crate::{
    error::{AppError, Result},
    models::{ApiResponse, GameRecord, LeaderboardEntry, ScoreResponse, SubmitScoreRequest, UserStats},
};

#[derive(Clone)]
pub struct ScoresService {
    pool: SqlitePool,
}

impl ScoresService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn submit_score(
        &self,
        user_id: i64,
        req: SubmitScoreRequest,
    ) -> Result<ScoreResponse> {
        // Validate request
        req.validate().map_err(|e| {
            AppError::ValidationError(e.to_string())
        })?;

        // For now, set snake_length based on score (10 points per food)
        let snake_length = (req.score / 10).max(1);

        // Insert game record
        let record_id = sqlx::query(
            r#"
            INSERT INTO game_records (user_id, score, snake_length)
            VALUES (?, ?, ?)
            "#,
        )
        .bind(user_id)
        .bind(req.score)
        .bind(snake_length)
        .execute(&self.pool)
        .await?
        .last_insert_rowid();

        // Get created record
        let record = sqlx::query_as::<_, GameRecord>(
            "SELECT * FROM game_records WHERE id = ?",
        )
        .bind(record_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(record.into())
    }

    pub async fn get_personal_best(&self, user_id: i64) -> Result<Option<ScoreResponse>> {
        let record = sqlx::query_as::<_, GameRecord>(
            r#"
            SELECT * FROM game_records
            WHERE user_id = ?
            ORDER BY score DESC
            LIMIT 1
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.map(|r| r.into()))
    }

    pub async fn get_game_history(
        &self,
        user_id: i64,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<ScoreResponse>> {
        let limit = limit.unwrap_or(10);
        let offset = offset.unwrap_or(0);

        let records = sqlx::query_as::<_, GameRecord>(
            r#"
            SELECT * FROM game_records
            WHERE user_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(records.into_iter().map(|r| r.into()).collect())
    }

    pub async fn get_leaderboard(
        &self,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<LeaderboardEntry>> {
        let limit = limit.unwrap_or(10);
        let offset = offset.unwrap_or(0);

        let entries = sqlx::query_as::<_, LeaderboardEntry>(
            r#"
            SELECT
                ROW_NUMBER() OVER (ORDER BY gr.score DESC, gr.created_at) as rank,
                u.username,
                gr.score,
                gr.snake_length,
                gr.created_at
            FROM game_records gr
            JOIN users u ON gr.user_id = u.id
            ORDER BY gr.score DESC, gr.created_at
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(entries)
    }

    pub async fn get_user_stats(&self, user_id: i64) -> Result<UserStats> {
        let stats = sqlx::query_as::<_, UserStats>(
            r#"
            SELECT
                COUNT(*) as total_games,
                COALESCE(MAX(score), 0) as highest_score,
                COALESCE(AVG(score), 0) as average_score,
                COALESCE(SUM(score), 0) as total_score
            FROM game_records
            WHERE user_id = ?
            "#,
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(stats)
    }
}

// Actix-web handlers
pub async fn submit_score_handler(
    service: web::Data<ScoresService>,
    req: actix_web::HttpRequest,
    body: web::Json<SubmitScoreRequest>,
) -> Result<HttpResponse> {
    let user_id = req.extensions()
        .get::<i64>()
        .copied()
        .ok_or_else(|| AppError::AuthError("User not authenticated".to_string()))?;

    let response = service.submit_score(user_id, body.into_inner()).await?;
    let api_response = ApiResponse::success(response, "分数提交成功");
    Ok(HttpResponse::Created().json(api_response))
}

pub async fn get_personal_best_handler(
    service: web::Data<ScoresService>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse> {
    let user_id = req.extensions()
        .get::<i64>()
        .copied()
        .ok_or_else(|| AppError::AuthError("User not authenticated".to_string()))?;

    let best_score = service.get_personal_best(user_id).await?;
    let api_response = ApiResponse::success(best_score, "获取个人最佳分数成功");
    Ok(HttpResponse::Ok().json(api_response))
}

pub async fn get_game_history_handler(
    service: web::Data<ScoresService>,
    req: actix_web::HttpRequest,
    query: web::Query<GameHistoryQuery>,
) -> Result<HttpResponse> {
    let user_id = req.extensions()
        .get::<i64>()
        .copied()
        .ok_or_else(|| AppError::AuthError("User not authenticated".to_string()))?;

    let history = service
        .get_game_history(user_id, query.limit, query.offset)
        .await?;
    let api_response = ApiResponse::success(history, "获取游戏历史成功");
    Ok(HttpResponse::Ok().json(api_response))
}

pub async fn get_leaderboard_handler(
    service: web::Data<ScoresService>,
    query: web::Query<LeaderboardQuery>,
) -> Result<HttpResponse> {
    let leaderboard = service.get_leaderboard(query.limit, query.offset).await?;
    let api_response = ApiResponse::success(leaderboard, "获取排行榜成功");
    Ok(HttpResponse::Ok().json(api_response))
}

pub async fn get_user_stats_handler(
    service: web::Data<ScoresService>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse> {
    let user_id = req.extensions()
        .get::<i64>()
        .copied()
        .ok_or_else(|| AppError::AuthError("User not authenticated".to_string()))?;

    let stats = service.get_user_stats(user_id).await?;
    let api_response = ApiResponse::success(stats, "获取用户统计信息成功");
    Ok(HttpResponse::Ok().json(api_response))
}

// Query parameters
#[derive(Debug, serde::Deserialize)]
pub struct GameHistoryQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, serde::Deserialize)]
pub struct LeaderboardQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}