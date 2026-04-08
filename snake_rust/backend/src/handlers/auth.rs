use actix_web::{web, HttpResponse, HttpMessage};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use sqlx::SqlitePool;
use validator::Validate;

use crate::{
    config::Settings,
    error::{AppError, Result},
    models::{
        ApiResponse, AuthResponse, Claims, LoginRequest, RegisterRequest, User, UserResponse,
    },
};

#[derive(Clone)]
pub struct AuthService {
    pool: SqlitePool,
    jwt_secret: String,
}

impl AuthService {
    pub fn new(pool: SqlitePool, settings: &Settings) -> Self {
        Self {
            pool,
            jwt_secret: settings.jwt_secret().to_string(),
        }
    }

    pub async fn register(&self, req: RegisterRequest) -> Result<AuthResponse> {
        // Validate request
        req.validate().map_err(|e| {
            AppError::ValidationError(e.to_string())
        })?;

        // Check if user already exists
        let existing_user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE email = ? OR username = ?"
        )
            .bind(&req.email)
            .bind(&req.username)
            .fetch_optional(&self.pool)
            .await?;

        if existing_user.is_some() {
            return Err(AppError::ValidationError(
                "User with this email or username already exists".to_string()
            ));
        }

        // Hash password
        let password_hash = hash(&req.password, DEFAULT_COST)
            .map_err(|e| AppError::InternalError)?;

        // Insert user
        let user_id = sqlx::query(
            "INSERT INTO users (username, email, password_hash) VALUES (?, ?, ?)"
        )
            .bind(&req.username)
            .bind(&req.email)
            .bind(&password_hash)
            .execute(&self.pool)
            .await?
            .last_insert_rowid();

        // Get created user
        let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_one(&self.pool)
            .await?;

        // Generate JWT token
        let token = self.generate_token(&user)?;

        Ok(AuthResponse {
            user: user.into(),
            token,
        })
    }

    pub async fn login(&self, req: LoginRequest) -> Result<AuthResponse> {
        // Validate request
        req.validate().map_err(|e| {
            AppError::ValidationError(e.to_string())
        })?;

        // Find user by username
        let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = ?")
            .bind(&req.username)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| AppError::AuthError("Invalid username or password".to_string()))?;

        // Verify password
        let valid = verify(&req.password, &user.password_hash)
            .map_err(|_| AppError::AuthError("Invalid username or password".to_string()))?;

        if !valid {
            return Err(AppError::AuthError("Invalid username or password".to_string()));
        }

        // Generate JWT token
        let token = self.generate_token(&user)?;

        Ok(AuthResponse {
            user: user.into(),
            token,
        })
    }

    pub async fn get_current_user(&self, user_id: i64) -> Result<UserResponse> {
        let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_one(&self.pool)
            .await?;

        Ok(user.into())
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_ref()),
            &Validation::default(),
        )
        .map_err(|_| AppError::AuthError("Invalid token".to_string()))?;

        Ok(token_data.claims)
    }

    fn generate_token(&self, user: &User) -> Result<String> {
        let now = Utc::now();
        let exp = (now + Duration::hours(24)).timestamp() as usize;
        let iat = now.timestamp() as usize;

        let claims = Claims {
            sub: user.id,
            username: user.username.clone(),
            exp,
            iat,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_ref()),
        )
        .map_err(|_| AppError::InternalError)
    }
}

// Actix-web handlers
pub async fn register_handler(
    service: web::Data<AuthService>,
    req: web::Json<RegisterRequest>,
) -> Result<HttpResponse> {
    let response = service.register(req.into_inner()).await?;
    let api_response = ApiResponse::success(response, "注册成功");
    Ok(HttpResponse::Created().json(api_response))
}

pub async fn login_handler(
    service: web::Data<AuthService>,
    req: web::Json<LoginRequest>,
) -> Result<HttpResponse> {
    let response = service.login(req.into_inner()).await?;
    let api_response = ApiResponse::success(response, "登录成功");
    Ok(HttpResponse::Ok().json(api_response))
}

pub async fn get_me_handler(
    service: web::Data<AuthService>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse> {
    let user_id = req.extensions()
        .get::<i64>()
        .copied()
        .ok_or_else(|| AppError::AuthError("User not authenticated".to_string()))?;

    let user = service.get_current_user(user_id).await?;
    let api_response = ApiResponse::success(user, "获取用户信息成功");
    Ok(HttpResponse::Ok().json(api_response))
}

pub async fn validate_handler(
    service: web::Data<AuthService>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse> {
    // Extract token from Authorization header
    let auth_header = req.headers().get("Authorization")
        .ok_or_else(|| AppError::AuthError("Missing Authorization header".to_string()))?;

    let auth_str = auth_header.to_str()
        .map_err(|_| AppError::AuthError("Invalid Authorization header".to_string()))?;

    if !auth_str.starts_with("Bearer ") {
        return Err(AppError::AuthError("Invalid token format".to_string()));
    }

    let token = &auth_str[7..]; // Skip "Bearer "

    // Verify token
    let claims = service.verify_token(token)?;

    // Get user info
    let user = service.get_current_user(claims.sub).await?;
    let api_response = ApiResponse::success(user, "Token验证成功");
    Ok(HttpResponse::Ok().json(api_response))
}

pub async fn refresh_handler(
    service: web::Data<AuthService>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse> {
    // Extract token from Authorization header
    let auth_header = req.headers().get("Authorization")
        .ok_or_else(|| AppError::AuthError("Missing Authorization header".to_string()))?;

    let auth_str = auth_header.to_str()
        .map_err(|_| AppError::AuthError("Invalid Authorization header".to_string()))?;

    if !auth_str.starts_with("Bearer ") {
        return Err(AppError::AuthError("Invalid token format".to_string()));
    }

    let old_token = &auth_str[7..]; // Skip "Bearer "

    // Verify old token (allow expired tokens for refresh)
    let mut validation = Validation::default();
    validation.validate_exp = false; // Don't validate expiration for refresh

    let token_data = decode::<Claims>(
        old_token,
        &DecodingKey::from_secret(service.jwt_secret.as_ref()),
        &validation,
    ).map_err(|_| AppError::AuthError("Invalid token".to_string()))?;

    let claims = token_data.claims;

    // Get user to generate new token
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
        .bind(claims.sub)
        .fetch_one(&service.pool)
        .await?;

    // Generate new token
    let new_token = service.generate_token(&user)?;

    let response = AuthResponse {
        user: user.into(),
        token: new_token,
    };

    let api_response = ApiResponse::success(response, "Token刷新成功");
    Ok(HttpResponse::Ok().json(api_response))
}