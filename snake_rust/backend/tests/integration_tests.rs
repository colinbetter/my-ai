//! Snake Rust 后端集成测试
//! 测试所有API端点和业务逻辑

use actix_web::{test, web, App};
use bcrypt::{hash, DEFAULT_COST};
use chrono::Utc;
use serde_json::json;
use snake_backend::{
    config::Settings,
    database::{create_pool, run_migrations},
    handlers::{auth, scores},
    middleware::auth::AuthMiddlewareFactory,
    models::{RegisterRequest, SubmitScoreRequest},
};
use sqlx::SqlitePool;
use std::sync::Arc;

// 测试配置
struct TestConfig {
    pool: SqlitePool,
    settings: Settings,
}

impl TestConfig {
    async fn new() -> Self {
        let settings = Settings::new().expect("Failed to load test configuration");

        // 使用内存数据库进行测试
        let mut test_settings = settings.clone();
        test_settings.database.url = "sqlite::memory:".to_string();

        let pool = create_pool(&test_settings)
            .await
            .expect("Failed to create test database pool");

        // 运行迁移
        run_migrations(&pool)
            .await
            .expect("Failed to run test migrations");

        Self { pool, settings: test_settings }
    }
}

// 测试用户数据
struct TestUser {
    username: String,
    email: String,
    password: String,
    id: i64,
    token: String,
}

impl TestUser {
    async fn create(pool: &SqlitePool, settings: &Settings) -> Self {
        let username = format!("testuser_{}", Utc::now().timestamp());
        let email = format!("test_{}@example.com", Utc::now().timestamp());
        let password = "TestPassword123!".to_string();

        // 哈希密码
        let password_hash = hash(&password, DEFAULT_COST).expect("Failed to hash password");

        // 插入用户
        let user_id = sqlx::query(
            "INSERT INTO users (username, email, password_hash) VALUES (?, ?, ?)"
        )
        .bind(&username)
        .bind(&email)
        .bind(&password_hash)
        .execute(pool)
        .await
        .expect("Failed to insert test user")
        .last_insert_rowid();

        // 创建JWT令牌
        let auth_service = auth::AuthService::new(pool.clone(), settings);
        let user = sqlx::query_as::<_, snake_backend::models::User>(
            "SELECT * FROM users WHERE id = ?"
        )
        .bind(user_id)
        .fetch_one(pool)
        .await
        .expect("Failed to fetch test user");

        let token = auth_service.generate_token(&user).expect("Failed to generate token");

        Self {
            username,
            email,
            password,
            id: user_id,
            token,
        }
    }
}

#[actix_web::test]
async fn test_health_check() {
    let config = TestConfig::new().await;

    let app = test::init_service(
        App::new()
            .route("/health", web::get().to(|| async { "OK" }))
    ).await;

    let req = test::TestRequest::get().uri("/health").to_request();
    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
    let body = test::read_body(resp).await;
    assert_eq!(body, "OK");
}

#[actix_web::test]
async fn test_register_user() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .service(
                web::scope("/api/auth")
                    .route("/register", web::post().to(auth::register_handler))
            )
    ).await;

    let register_data = RegisterRequest {
        username: format!("newuser_{}", Utc::now().timestamp()),
        email: format!("newuser_{}@example.com", Utc::now().timestamp()),
        password: "ValidPassword123!".to_string(),
    };

    let req = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(&register_data)
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body.get("user").is_some());
    assert!(body.get("token").is_some());
    assert_eq!(body["user"]["username"], register_data.username);
    assert_eq!(body["user"]["email"], register_data.email);
}

#[actix_web::test]
async fn test_register_duplicate_user() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .service(
                web::scope("/api/auth")
                    .route("/register", web::post().to(auth::register_handler))
            )
    ).await;

    // 第一次注册
    let register_data = RegisterRequest {
        username: "duplicate_user".to_string(),
        email: "duplicate@example.com".to_string(),
        password: "Password123!".to_string(),
    };

    let req = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(&register_data)
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());

    // 第二次注册相同用户（应该失败）
    let req = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(&register_data)
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 400);
}

#[actix_web::test]
async fn test_login_user() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);

    // 先创建测试用户
    let test_user = TestUser::create(&config.pool, &config.settings).await;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .service(
                web::scope("/api/auth")
                    .route("/login", web::post().to(auth::login_handler))
            )
    ).await;

    let login_data = json!({
        "email": test_user.email,
        "password": test_user.password
    });

    let req = test::TestRequest::post()
        .uri("/api/auth/login")
        .set_json(&login_data)
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body.get("user").is_some());
    assert!(body.get("token").is_some());
    assert_eq!(body["user"]["username"], test_user.username);
}

#[actix_web::test]
async fn test_login_wrong_password() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);

    // 先创建测试用户
    let test_user = TestUser::create(&config.pool, &config.settings).await;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .service(
                web::scope("/api/auth")
                    .route("/login", web::post().to(auth::login_handler))
            )
    ).await;

    let login_data = json!({
        "email": test_user.email,
        "password": "WrongPassword123!"
    });

    let req = test::TestRequest::post()
        .uri("/api/auth/login")
        .set_json(&login_data)
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status().as_u16(), 401);
}

#[actix_web::test]
async fn test_get_current_user() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);
    let auth_middleware = AuthMiddlewareFactory::new(auth_service.clone());

    let test_user = TestUser::create(&config.pool, &config.settings).await;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .wrap(auth_middleware.clone())
            .service(
                web::scope("/api/auth")
                    .route("/me", web::get().to(auth::get_me_handler))
            )
    ).await;

    // 带有效令牌的请求
    let req = test::TestRequest::get()
        .uri("/api/auth/me")
        .insert_header(("Authorization", format!("Bearer {}", test_user.token)))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["username"], test_user.username);
    assert_eq!(body["email"], test_user.email);
}

#[actix_web::test]
async fn test_get_current_user_no_token() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);
    let auth_middleware = AuthMiddlewareFactory::new(auth_service.clone());

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .wrap(auth_middleware.clone())
            .service(
                web::scope("/api/auth")
                    .route("/me", web::get().to(auth::get_me_handler))
            )
    ).await;

    // 不带令牌的请求（应该失败）
    let req = test::TestRequest::get()
        .uri("/api/auth/me")
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status().as_u16(), 401);
}

#[actix_web::test]
async fn test_submit_score() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);
    let scores_service = scores::ScoresService::new(config.pool.clone());
    let auth_middleware = AuthMiddlewareFactory::new(auth_service.clone());

    let test_user = TestUser::create(&config.pool, &config.settings).await;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(scores_service.clone()))
            .wrap(auth_middleware.clone())
            .service(
                web::scope("/api/scores")
                    .route("", web::post().to(scores::submit_score_handler))
            )
    ).await;

    let score_data = SubmitScoreRequest {
        score: 1500,
        snake_length: 15,
        game_duration: Some(120),
    };

    let req = test::TestRequest::post()
        .uri("/api/scores")
        .insert_header(("Authorization", format!("Bearer {}", test_user.token)))
        .set_json(&score_data)
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status().as_u16(), 201);

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["score"], score_data.score);
    assert_eq!(body["snake_length"], score_data.snake_length);
    assert_eq!(body["game_duration"], score_data.game_duration.unwrap());
}

#[actix_web::test]
async fn test_get_personal_best() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);
    let scores_service = scores::ScoresService::new(config.pool.clone());
    let auth_middleware = AuthMiddlewareFactory::new(auth_service.clone());

    let test_user = TestUser::create(&config.pool, &config.settings).await;

    // 提交几个分数
    let scores = vec![500, 800, 1200, 2000];
    for score in scores {
        sqlx::query(
            "INSERT INTO game_records (user_id, score, snake_length, game_duration) VALUES (?, ?, ?, ?)"
        )
        .bind(test_user.id)
        .bind(score)
        .bind(score / 100)
        .bind(Some(score / 10))
        .execute(&config.pool)
        .await
        .expect("Failed to insert test score");
    }

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(scores_service.clone()))
            .wrap(auth_middleware.clone())
            .service(
                web::scope("/api/scores")
                    .route("/me", web::get().to(scores::get_personal_best_handler))
            )
    ).await;

    let req = test::TestRequest::get()
        .uri("/api/scores/me")
        .insert_header(("Authorization", format!("Bearer {}", test_user.token)))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["score"], 2000); // 最高分应该是2000
}

#[actix_web::test]
async fn test_get_game_history() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);
    let scores_service = scores::ScoresService::new(config.pool.clone());
    let auth_middleware = AuthMiddlewareFactory::new(auth_service.clone());

    let test_user = TestUser::create(&config.pool, &config.settings).await;

    // 提交几个分数
    for i in 1..=5 {
        sqlx::query(
            "INSERT INTO game_records (user_id, score, snake_length, game_duration) VALUES (?, ?, ?, ?)"
        )
        .bind(test_user.id)
        .bind(i * 100)
        .bind(i * 10)
        .bind(Some(i * 10))
        .execute(&config.pool)
        .await
        .expect("Failed to insert test score");
    }

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(scores_service.clone()))
            .wrap(auth_middleware.clone())
            .service(
                web::scope("/api/scores")
                    .route("/history", web::get().to(scores::get_game_history_handler))
            )
    ).await;

    let req = test::TestRequest::get()
        .uri("/api/scores/history?limit=3")
        .insert_header(("Authorization", format!("Bearer {}", test_user.token)))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: Vec<serde_json::Value> = test::read_body_json(resp).await;
    assert_eq!(body.len(), 3); // 应该只返回3条记录
}

#[actix_web::test]
async fn test_get_leaderboard() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);
    let scores_service = scores::ScoresService::new(config.pool.clone());

    // 创建多个用户并提交分数
    let mut users = Vec::new();
    for i in 1..=3 {
        let user = TestUser::create(&config.pool, &config.settings).await;

        // 每个用户提交不同分数
        sqlx::query(
            "INSERT INTO game_records (user_id, score, snake_length, game_duration) VALUES (?, ?, ?, ?)"
        )
        .bind(user.id)
        .bind(i * 1000) // 1000, 2000, 3000
        .bind(i * 10)
        .bind(Some(i * 100))
        .execute(&config.pool)
        .await
        .expect("Failed to insert test score");

        users.push(user);
    }

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(scores_service.clone()))
            .service(
                web::scope("/api/scores")
                    .route("/leaderboard", web::get().to(scores::get_leaderboard_handler))
            )
    ).await;

    let req = test::TestRequest::get()
        .uri("/api/scores/leaderboard?limit=5")
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: Vec<serde_json::Value> = test::read_body_json(resp).await;
    assert!(!body.is_empty());

    // 检查排行榜是否按分数降序排列
    let mut prev_score = i32::MAX;
    for entry in &body {
        let score = entry["score"].as_i64().unwrap() as i32;
        assert!(score <= prev_score, "排行榜未按分数降序排列");
        prev_score = score;
    }
}

#[actix_web::test]
async fn test_get_user_stats() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);
    let scores_service = scores::ScoresService::new(config.pool.clone());
    let auth_middleware = AuthMiddlewareFactory::new(auth_service.clone());

    let test_user = TestUser::create(&config.pool, &config.settings).await;

    // 提交几个分数
    let scores = vec![100, 200, 300, 400, 500];
    for score in &scores {
        sqlx::query(
            "INSERT INTO game_records (user_id, score, snake_length, game_duration) VALUES (?, ?, ?, ?)"
        )
        .bind(test_user.id)
        .bind(score)
        .bind(score / 10)
        .bind(Some(score / 5))
        .execute(&config.pool)
        .await
        .expect("Failed to insert test score");
    }

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(scores_service.clone()))
            .wrap(auth_middleware.clone())
            .service(
                web::scope("/api/scores")
                    .route("/stats", web::get().to(scores::get_user_stats_handler))
            )
    ).await;

    let req = test::TestRequest::get()
        .uri("/api/scores/stats")
        .insert_header(("Authorization", format!("Bearer {}", test_user.token)))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["total_games"], 5);
    assert_eq!(body["highest_score"], 500);
    assert_eq!(body["total_score"], 1500); // 100+200+300+400+500
}

#[actix_web::test]
async fn test_score_validation() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);
    let scores_service = scores::ScoresService::new(config.pool.clone());
    let auth_middleware = AuthMiddlewareFactory::new(auth_service.clone());

    let test_user = TestUser::create(&config.pool, &config.settings).await;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(scores_service.clone()))
            .wrap(auth_middleware.clone())
            .service(
                web::scope("/api/scores")
                    .route("", web::post().to(scores::submit_score_handler))
            )
    ).await;

    // 测试无效分数（负数）
    let invalid_score_data = json!({
        "score": -100,
        "snake_length": 10,
        "game_duration": 60
    });

    let req = test::TestRequest::post()
        .uri("/api/scores")
        .insert_header(("Authorization", format!("Bearer {}", test_user.token)))
        .set_json(&invalid_score_data)
        .to_request();

    let resp = test::call_service(&app, req).await;

    // 应该返回400错误
    assert_eq!(resp.status().as_u16(), 400);
}

#[actix_web::test]
async fn test_user_validation() {
    let config = TestConfig::new().await;
    let auth_service = auth::AuthService::new(config.pool.clone(), &config.settings);

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .service(
                web::scope("/api/auth")
                    .route("/register", web::post().to(auth::register_handler))
            )
    ).await;

    // 测试无效邮箱
    let invalid_user_data = json!({
        "username": "testuser",
        "email": "invalid-email",
        "password": "short"
    });

    let req = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(&invalid_user_data)
        .to_request();

    let resp = test::call_service(&app, req).await;

    // 应该返回400错误
    assert_eq!(resp.status().as_u16(), 400);
}