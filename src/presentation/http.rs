use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

use crate::{
    application::user_service::UserService,
    domain::user::{Abteilung, JiraUser, UserRole},
    infrastructure::{db::user_repository::SqlxUserRepository, jira::client::JiraClient},
};

#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService<SqlxUserRepository, JiraClient>>,
}

type SharedState = Arc<AppState>;
type ApiResult<T> = Result<T, ApiError>;

pub fn router(state: SharedState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/users", get(list_users))
        .route(
            "/user/{email}",
            post(create_user).get(get_user).delete(delete_user),
        )
        .route("/user/{email}/sync", post(sync_user))
        .with_state(state)
}

async fn health_check() -> Response {
    (StatusCode::OK, "ok").into_response()
}

#[derive(Debug, Deserialize)]
struct CreateUserRequest {
    department: String,
    role: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct UserResponse {
    email: String,
    display_name: Option<String>,
    department: String,
    jira_status: Option<bool>,
    jira_user_id: Option<String>,
    user_app_status: bool,
    user_role: String,
    jira_sync: bool,
}

impl From<JiraUser> for UserResponse {
    fn from(user: JiraUser) -> Self {
        Self {
            email: user.email,
            display_name: user.display_name,
            department: match user.department {
                Abteilung::IT => "it".into(),
                Abteilung::Ecommerce => "ecommerce".into(),
                Abteilung::Wholesale => "wholesale".into(),
                Abteilung::Retail => "retail".into(),
            },
            jira_status: user.jira_status,
            jira_user_id: user.jira_user_id,
            user_app_status: user.user_app_status,
            user_role: match user.user_role {
                UserRole::Admin => "admin".into(),
                UserRole::User => "user".into(),
            },
            jira_sync: user.jira_sync,
        }
    }
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(err: anyhow::Error) -> Self {
        if err.to_string().to_ascii_lowercase().contains("not found") {
            return Self::new(StatusCode::NOT_FOUND, err.to_string());
        }

        Self::new(StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Json(ErrorBody {
            error: self.message,
        });
        (self.status, body).into_response()
    }
}

async fn list_users(State(state): State<SharedState>) -> ApiResult<Json<Vec<UserResponse>>> {
    let users = state.user_service.get_all_users().await?;
    let payload = users.into_iter().map(UserResponse::from).collect();
    Ok(Json(payload))
}

async fn get_user(
    State(state): State<SharedState>,
    Path(email): Path<String>,
) -> ApiResult<Json<UserResponse>> {
    let user = state.user_service.get_user_by_email(&email).await?;
    Ok(Json(user.into()))
}

async fn create_user(
    State(state): State<SharedState>,
    Path(email): Path<String>,
    Json(body): Json<CreateUserRequest>,
) -> ApiResult<impl IntoResponse> {
    state
        .user_service
        .create_user(&email, &body.department, &body.role)
        .await?;
    Ok((StatusCode::CREATED, Json(UserCreated { email })))
}

#[derive(Debug, Serialize)]
struct UserCreated {
    email: String,
}

async fn delete_user(
    State(state): State<SharedState>,
    Path(email): Path<String>,
) -> ApiResult<impl IntoResponse> {
    state.user_service.delete_user(&email).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn sync_user(
    State(state): State<SharedState>,
    Path(email): Path<String>,
) -> ApiResult<Json<UserResponse>> {
    let user = state.user_service.sync_user_with_jira(&email).await?;
    Ok(Json(user.into()))
}
