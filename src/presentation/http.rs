use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post, put, delete},
};
use chrono::NaiveDate;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tower_http::cors::{CorsLayer, Any};
use uuid::Uuid;

use crate::{
    application::{
        calendar_assignment_service::CalendarAssignmentService,
        capacity_service::CapacityService,
        holiday_service::HolidayService,
        user_service::UserService,
        work_calendar_service::WorkCalendarService,
    },
    domain::user::{Abteilung, JiraUser, UserRole},
    infrastructure::{
        db::{
            calendar_assignment_repository::SqlxCalendarAssignmentRepository,
            holiday_repository::SqlxHolidayRepository,
            user_repository::SqlxUserRepository,
            work_calendar_repository::SqlxWorkCalendarRepository,
        },
        jira::client::JiraClient,
    },
};

#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService<SqlxUserRepository, JiraClient>>,
    pub work_calendar_service: Arc<WorkCalendarService<SqlxWorkCalendarRepository>>,
    pub holiday_service: Arc<HolidayService<SqlxHolidayRepository>>,
    pub assignment_service: Arc<CalendarAssignmentService<SqlxCalendarAssignmentRepository>>,
    pub capacity_service: Arc<CapacityService<SqlxWorkCalendarRepository, SqlxCalendarAssignmentRepository, SqlxHolidayRepository>>,
}

type SharedState = Arc<AppState>;
type ApiResult<T> = Result<T, ApiError>;

pub fn router(state: SharedState) -> Router {
    // CORS-Konfiguration für Next.js Frontend
    let cors = CorsLayer::new()
        .allow_origin(Any) // In Produktion sollte hier die spezifische Frontend-URL stehen
        .allow_methods(Any)
        .allow_headers(Any)
        .expose_headers(Any);

    Router::new()
        .route("/health", get(health_check))
        // User endpoints
        .route("/users", get(list_users))
        .route(
            "/user/{email}",
            post(create_user).get(get_user).delete(delete_user),
        )
        .route("/user/{email}/sync", post(sync_user))
        // Work Calendar endpoints
        .route("/work-calendars", get(list_work_calendars).post(create_work_calendar))
        .route(
            "/work-calendars/{id}",
            get(get_work_calendar).put(update_work_calendar).delete(deactivate_work_calendar),
        )
        // Holiday Calendar endpoints
        .route("/holiday-calendars", get(list_holiday_calendars).post(create_holiday_calendar))
        .route("/holiday-calendars/{id}", get(get_holiday_calendar))
        .route("/holiday-calendars/{id}/holidays", post(create_holiday))
        .route("/holidays/{id}", delete(delete_holiday))
        // User Assignment endpoints
        .route("/users/{email}/work-calendar", get(get_work_calendar_assignments).post(assign_work_calendar))
        .route("/work-calendar-assignments/{assignment_id}/end", put(end_work_calendar_assignment))
        .route("/users/{email}/holiday-calendar", get(get_holiday_calendar_assignments).post(assign_holiday_calendar))
        // Capacity endpoints
        .route("/users/{email}/capacity", get(get_capacity))
        .route("/users/{email}/capacity/daily", get(get_daily_capacity))
        .layer(cors)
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

// ============================================================================
// Work Calendar Endpoints
// ============================================================================

#[derive(Debug, Deserialize)]
struct CreateWorkCalendarRequest {
    name: String,
    mon_hours: f64,
    tue_hours: f64,
    wed_hours: f64,
    thu_hours: f64,
    fri_hours: f64,
    #[serde(default)]
    sat_hours: f64,
    #[serde(default)]
    sun_hours: f64,
}

#[derive(Debug, Deserialize)]
struct UpdateWorkCalendarRequest {
    name: Option<String>,
    mon_hours: Option<f64>,
    tue_hours: Option<f64>,
    wed_hours: Option<f64>,
    thu_hours: Option<f64>,
    fri_hours: Option<f64>,
    sat_hours: Option<f64>,
    sun_hours: Option<f64>,
    is_active: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct WorkCalendarResponse {
    id: Uuid,
    name: String,
    mon_hours: f64,
    tue_hours: f64,
    wed_hours: f64,
    thu_hours: f64,
    fri_hours: f64,
    sat_hours: f64,
    sun_hours: f64,
    is_active: bool,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::domain::work_calendar::WorkCalendar> for WorkCalendarResponse {
    fn from(cal: crate::domain::work_calendar::WorkCalendar) -> Self {
        Self {
            id: cal.id,
            name: cal.name,
            mon_hours: cal.mon_hours.to_f64().unwrap_or(0.0),
            tue_hours: cal.tue_hours.to_f64().unwrap_or(0.0),
            wed_hours: cal.wed_hours.to_f64().unwrap_or(0.0),
            thu_hours: cal.thu_hours.to_f64().unwrap_or(0.0),
            fri_hours: cal.fri_hours.to_f64().unwrap_or(0.0),
            sat_hours: cal.sat_hours.to_f64().unwrap_or(0.0),
            sun_hours: cal.sun_hours.to_f64().unwrap_or(0.0),
            is_active: cal.is_active,
            created_at: cal.created_at,
            updated_at: cal.updated_at,
        }
    }
}

async fn list_work_calendars(
    State(state): State<SharedState>,
) -> ApiResult<Json<Vec<WorkCalendarResponse>>> {
    let calendars = state.work_calendar_service.list_all().await?;
    Ok(Json(calendars.into_iter().map(WorkCalendarResponse::from).collect()))
}

async fn get_work_calendar(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<WorkCalendarResponse>> {
    let calendar = state.work_calendar_service.get_by_id(id).await?;
    Ok(Json(calendar.into()))
}

async fn create_work_calendar(
    State(state): State<SharedState>,
    Json(body): Json<CreateWorkCalendarRequest>,
) -> ApiResult<impl IntoResponse> {
    let calendar = crate::infrastructure::db::work_calendar_repository::CreateWorkCalendar {
        name: body.name,
        mon_hours: FromPrimitive::from_f64(body.mon_hours).unwrap_or(Decimal::ZERO),
        tue_hours: FromPrimitive::from_f64(body.tue_hours).unwrap_or(Decimal::ZERO),
        wed_hours: FromPrimitive::from_f64(body.wed_hours).unwrap_or(Decimal::ZERO),
        thu_hours: FromPrimitive::from_f64(body.thu_hours).unwrap_or(Decimal::ZERO),
        fri_hours: FromPrimitive::from_f64(body.fri_hours).unwrap_or(Decimal::ZERO),
        sat_hours: FromPrimitive::from_f64(body.sat_hours).unwrap_or(Decimal::ZERO),
        sun_hours: FromPrimitive::from_f64(body.sun_hours).unwrap_or(Decimal::ZERO),
    };
    let created = state.work_calendar_service.create(calendar).await?;
    Ok((StatusCode::CREATED, Json(WorkCalendarResponse::from(created))))
}

async fn update_work_calendar(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateWorkCalendarRequest>,
) -> ApiResult<Json<WorkCalendarResponse>> {
    let update = crate::infrastructure::db::work_calendar_repository::UpdateWorkCalendar {
        name: body.name,
        mon_hours: body.mon_hours.and_then(|h| FromPrimitive::from_f64(h)),
        tue_hours: body.tue_hours.and_then(|h| FromPrimitive::from_f64(h)),
        wed_hours: body.wed_hours.and_then(|h| FromPrimitive::from_f64(h)),
        thu_hours: body.thu_hours.and_then(|h| FromPrimitive::from_f64(h)),
        fri_hours: body.fri_hours.and_then(|h| FromPrimitive::from_f64(h)),
        sat_hours: body.sat_hours.and_then(|h| FromPrimitive::from_f64(h)),
        sun_hours: body.sun_hours.and_then(|h| FromPrimitive::from_f64(h)),
        is_active: body.is_active,
    };
    let updated = state.work_calendar_service.update(id, update).await?;
    Ok(Json(updated.into()))
}

async fn deactivate_work_calendar(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    state.work_calendar_service.deactivate(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Holiday Calendar Endpoints
// ============================================================================

#[derive(Debug, Deserialize)]
struct CreateHolidayCalendarRequest {
    code: String,
    name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HolidayCalendarResponse {
    id: Uuid,
    code: String,
    name: String,
    is_active: bool,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::domain::holiday::HolidayCalendar> for HolidayCalendarResponse {
    fn from(cal: crate::domain::holiday::HolidayCalendar) -> Self {
        Self {
            id: cal.id,
            code: cal.code,
            name: cal.name,
            is_active: cal.is_active,
            created_at: cal.created_at,
            updated_at: cal.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HolidayCalendarWithHolidaysResponse {
    calendar: HolidayCalendarResponse,
    holidays: Vec<HolidayResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HolidayResponse {
    id: Uuid,
    date: NaiveDate,
    name: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::domain::holiday::Holiday> for HolidayResponse {
    fn from(h: crate::domain::holiday::Holiday) -> Self {
        Self {
            id: h.id,
            date: h.date,
            name: h.name,
            created_at: h.created_at,
        }
    }
}

async fn list_holiday_calendars(
    State(state): State<SharedState>,
) -> ApiResult<Json<Vec<HolidayCalendarResponse>>> {
    let calendars = state.holiday_service.list_calendars().await?;
    Ok(Json(calendars.into_iter().map(HolidayCalendarResponse::from).collect()))
}

async fn get_holiday_calendar(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<HolidayCalendarWithHolidaysResponse>> {
    let calendar = state.holiday_service.get_calendar_by_id(id).await?;
    // Hole Feiertage für die nächsten 2 Jahre
    let today = chrono::Utc::now().date_naive();
    let end_date = today + chrono::Duration::days(730);
    let holidays = state.holiday_service.list_holidays(calendar.id, today, end_date).await?;
    
    Ok(Json(HolidayCalendarWithHolidaysResponse {
        calendar: calendar.into(),
        holidays: holidays.into_iter().map(HolidayResponse::from).collect(),
    }))
}

async fn create_holiday_calendar(
    State(state): State<SharedState>,
    Json(body): Json<CreateHolidayCalendarRequest>,
) -> ApiResult<impl IntoResponse> {
    let calendar = state.holiday_service.create_calendar(body.code, body.name).await?;
    Ok((StatusCode::CREATED, Json(HolidayCalendarResponse::from(calendar))))
}

#[derive(Debug, Deserialize)]
struct CreateHolidayRequest {
    date: NaiveDate,
    name: String,
}

async fn create_holiday(
    State(state): State<SharedState>,
    Path(calendar_id): Path<Uuid>,
    Json(body): Json<CreateHolidayRequest>,
) -> ApiResult<impl IntoResponse> {
    let holiday = state.holiday_service.create_holiday(calendar_id, body.date, body.name).await?;
    Ok((StatusCode::CREATED, Json(HolidayResponse::from(holiday))))
}

async fn delete_holiday(
    State(state): State<SharedState>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    state.holiday_service.delete_holiday(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// User Assignment Endpoints
// ============================================================================

#[derive(Debug, Deserialize)]
struct AssignCalendarRequest {
    calendar_id: Uuid,
    valid_from: NaiveDate,
    valid_to: Option<NaiveDate>,
    note: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct WorkCalendarAssignmentResponse {
    id: Uuid,
    user_email: String,
    work_calendar_id: Uuid,
    valid_from: NaiveDate,
    valid_to: Option<NaiveDate>,
    note: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::domain::calendar_assignment::WorkCalendarAssignment> for WorkCalendarAssignmentResponse {
    fn from(a: crate::domain::calendar_assignment::WorkCalendarAssignment) -> Self {
        Self {
            id: a.id,
            user_email: a.user_email,
            work_calendar_id: a.work_calendar_id,
            valid_from: a.valid_from,
            valid_to: a.valid_to,
            note: a.note,
            created_at: a.created_at,
            updated_at: a.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HolidayCalendarAssignmentResponse {
    id: Uuid,
    user_email: String,
    holiday_calendar_id: Uuid,
    valid_from: NaiveDate,
    valid_to: Option<NaiveDate>,
    note: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::domain::calendar_assignment::HolidayCalendarAssignment> for HolidayCalendarAssignmentResponse {
    fn from(a: crate::domain::calendar_assignment::HolidayCalendarAssignment) -> Self {
        Self {
            id: a.id,
            user_email: a.user_email,
            holiday_calendar_id: a.holiday_calendar_id,
            valid_from: a.valid_from,
            valid_to: a.valid_to,
            note: a.note,
            created_at: a.created_at,
            updated_at: a.updated_at,
        }
    }
}

async fn get_work_calendar_assignments(
    State(state): State<SharedState>,
    Path(email): Path<String>,
) -> ApiResult<Json<Vec<WorkCalendarAssignmentResponse>>> {
    let assignments = state.assignment_service.get_work_calendar_assignments(&email).await?;
    Ok(Json(assignments.into_iter().map(WorkCalendarAssignmentResponse::from).collect()))
}

async fn assign_work_calendar(
    State(state): State<SharedState>,
    Path(email): Path<String>,
    Json(body): Json<AssignCalendarRequest>,
) -> ApiResult<impl IntoResponse> {
    let assignment = state.assignment_service
        .assign_work_calendar(&email, body.calendar_id, body.valid_from, body.valid_to, body.note)
        .await?;
    Ok((StatusCode::CREATED, Json(WorkCalendarAssignmentResponse::from(assignment))))
}

#[derive(Debug, Deserialize)]
struct EndAssignmentRequest {
    end_date: NaiveDate,
}

async fn end_work_calendar_assignment(
    State(state): State<SharedState>,
    Path(assignment_id): Path<Uuid>,
    Json(body): Json<EndAssignmentRequest>,
) -> ApiResult<impl IntoResponse> {
    state.assignment_service.end_work_calendar_assignment(assignment_id, body.end_date).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_holiday_calendar_assignments(
    State(state): State<SharedState>,
    Path(email): Path<String>,
) -> ApiResult<Json<Vec<HolidayCalendarAssignmentResponse>>> {
    let assignments = state.assignment_service.get_holiday_calendar_assignments(&email).await?;
    Ok(Json(assignments.into_iter().map(HolidayCalendarAssignmentResponse::from).collect()))
}

async fn assign_holiday_calendar(
    State(state): State<SharedState>,
    Path(email): Path<String>,
    Json(body): Json<AssignCalendarRequest>,
) -> ApiResult<impl IntoResponse> {
    let assignment = state.assignment_service
        .assign_holiday_calendar(&email, body.calendar_id, body.valid_from, body.valid_to, body.note)
        .await?;
    Ok((StatusCode::CREATED, Json(HolidayCalendarAssignmentResponse::from(assignment))))
}

// ============================================================================
// Capacity Endpoints
// ============================================================================

#[derive(Debug, Deserialize)]
struct CapacityQuery {
    from: NaiveDate,
    to: NaiveDate,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CapacityResponse {
    user_email: String,
    from_date: NaiveDate,
    to_date: NaiveDate,
    total_scheduled_hours: f64,
    holiday_hours: f64,
    available_hours: f64,
    working_days: u32,
    holiday_days: u32,
}

impl From<crate::domain::capacity::PeriodCapacity> for CapacityResponse {
    fn from(cap: crate::domain::capacity::PeriodCapacity) -> Self {
        Self {
            user_email: cap.user_email,
            from_date: cap.from_date,
            to_date: cap.to_date,
            total_scheduled_hours: cap.total_scheduled_hours.to_f64().unwrap_or(0.0),
            holiday_hours: cap.holiday_hours.to_f64().unwrap_or(0.0),
            available_hours: cap.available_hours.to_f64().unwrap_or(0.0),
            working_days: cap.working_days,
            holiday_days: cap.holiday_days,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DailyCapacityResponse {
    date: NaiveDate,
    scheduled_hours: f64,
    is_holiday: bool,
    holiday_name: Option<String>,
    available_hours: f64,
}

impl From<crate::domain::capacity::DailyCapacity> for DailyCapacityResponse {
    fn from(dc: crate::domain::capacity::DailyCapacity) -> Self {
        Self {
            date: dc.date,
            scheduled_hours: dc.scheduled_hours.to_f64().unwrap_or(0.0),
            is_holiday: dc.is_holiday,
            holiday_name: dc.holiday_name,
            available_hours: dc.available_hours.to_f64().unwrap_or(0.0),
        }
    }
}

async fn get_capacity(
    State(state): State<SharedState>,
    Path(email): Path<String>,
    Query(params): Query<CapacityQuery>,
) -> ApiResult<Json<CapacityResponse>> {
    let capacity = state.capacity_service
        .calculate_available_hours(&email, params.from, params.to)
        .await?;
    Ok(Json(capacity.into()))
}

async fn get_daily_capacity(
    State(state): State<SharedState>,
    Path(email): Path<String>,
    Query(params): Query<CapacityQuery>,
) -> ApiResult<Json<Vec<DailyCapacityResponse>>> {
    let daily = state.capacity_service
        .get_daily_capacity(&email, params.from, params.to)
        .await?;
    Ok(Json(daily.into_iter().map(DailyCapacityResponse::from).collect()))
}
