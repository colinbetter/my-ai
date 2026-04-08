use actix_web::{
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage,
};
use futures_util::future::LocalBoxFuture;
use std::{
    future::{ready, Ready},
    rc::Rc,
};

use crate::{error::AppError, handlers::auth::AuthService};

pub struct AuthMiddleware<S> {
    service: Rc<S>,
    auth_service: Rc<AuthService>,
}

impl<S, B> Service<ServiceRequest> for AuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(
        &self,
        ctx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();
        let auth_service = self.auth_service.clone();

        Box::pin(async move {
            // Skip authentication for public endpoints
            let path = req.path();
            if path == "/api/register" || path == "/api/login" || path == "/health" {
                return svc.call(req).await;
            }

            // Extract token from Authorization header
            let token = req
                .headers()
                .get("Authorization")
                .and_then(|header| header.to_str().ok())
                .and_then(|auth_header| {
                    if auth_header.starts_with("Bearer ") {
                        Some(auth_header[7..].to_string())
                    } else {
                        None
                    }
                });

            match token {
                Some(token) => {
                    // Verify token
                    match auth_service.verify_token(&token) {
                        Ok(claims) => {
                            // Add user_id to request extensions
                            req.extensions_mut().insert(claims.sub);
                            svc.call(req).await
                        }
                        Err(e) => {
                            Err(actix_web::error::ErrorUnauthorized(e.to_string()))
                        }
                    }
                }
                None => {
                    Err(actix_web::error::ErrorUnauthorized("Missing authorization token".to_string()))
                }
            }
        })
    }
}

#[derive(Clone)]
pub struct AuthMiddlewareFactory {
    auth_service: Rc<AuthService>,
}

impl AuthMiddlewareFactory {
    pub fn new(auth_service: AuthService) -> Self {
        Self {
            auth_service: Rc::new(auth_service),
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for AuthMiddlewareFactory
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = AuthMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddleware {
            service: Rc::new(service),
            auth_service: self.auth_service.clone(),
        }))
    }
}

// Helper to extract user_id from request extensions
pub fn extract_user_id(req: &ServiceRequest) -> Result<i64, AppError> {
    req.extensions()
        .get::<i64>()
        .copied()
        .ok_or_else(|| AppError::AuthError("User not authenticated".to_string()))
}