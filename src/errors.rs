#![allow(dead_code)]
use actix_web::{HttpResponse, ResponseError, http::StatusCode};
// use std::fmt;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Task not found")]
    NotFound,

    #[error("Invalid request data: {0}")]
    BadRequest(String),

    #[error("Internal server error")]
    InternalError,
}

// Helper to create BadRequest from &str
impl ApiError {
    pub fn bad_request(msg: impl Into<String>) -> Self {
        ApiError::BadRequest(msg.into())
    }
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse<actix_web::body::BoxBody> {
        let status_code = self.status_code();
        let error_message = self.to_string();

        HttpResponse::build(status_code).json(serde_json::json!({
            "error": error_message
        }))
    }

    fn status_code(&self) -> StatusCode {
        match self {
            ApiError::NotFound => StatusCode::NOT_FOUND, // 404
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST, // 400
            ApiError::InternalError => StatusCode::INTERNAL_SERVER_ERROR, // 500
        }
    }
}
