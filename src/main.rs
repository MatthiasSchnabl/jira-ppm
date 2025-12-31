mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use application::{
    calendar_assignment_service::CalendarAssignmentService,
    capacity_service::CapacityService,
    holiday_service::HolidayService,
    user_service::UserService,
    work_calendar_service::WorkCalendarService,
};
use infrastructure::{
    config::Config,
    db::{
        calendar_assignment_repository::SqlxCalendarAssignmentRepository,
        holiday_repository::SqlxHolidayRepository,
        user_repository::{SqlxUserRepository, create_pool},
        work_calendar_repository::SqlxWorkCalendarRepository,
    },
    jira::client::JiraClient,
};
use presentation::http::{self, AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = Config::from_env()?;

    let pool = create_pool(&cfg.supabase.database_url).await?;
    
    // Repositories
    let user_repo = SqlxUserRepository::new(pool.clone());
    let work_calendar_repo = SqlxWorkCalendarRepository::new(pool.clone());
    let holiday_repo = SqlxHolidayRepository::new(pool.clone());
    let assignment_repo = SqlxCalendarAssignmentRepository::new(pool.clone());

    // Services
    let jira_client = JiraClient::new(&cfg.jira)?;
    let user_service = Arc::new(UserService::new(user_repo, jira_client));
    let work_calendar_service = Arc::new(WorkCalendarService::new(work_calendar_repo));
    let holiday_service = Arc::new(HolidayService::new(holiday_repo));
    let assignment_service = Arc::new(CalendarAssignmentService::new(assignment_repo));
    
    // Capacity Service benötigt eigene Repository-Instanzen (PgPool ist Clone)
    let capacity_work_calendar_repo = SqlxWorkCalendarRepository::new(pool.clone());
    let capacity_assignment_repo = SqlxCalendarAssignmentRepository::new(pool.clone());
    let capacity_holiday_repo = SqlxHolidayRepository::new(pool.clone());
    let capacity_service = Arc::new(CapacityService::new(
        capacity_work_calendar_repo,
        capacity_assignment_repo,
        capacity_holiday_repo,
    ));

    let state = Arc::new(AppState {
        user_service,
        work_calendar_service,
        holiday_service,
        assignment_service,
        capacity_service,
    });

    let app = http::router(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("HTTP-API läuft auf http://0.0.0.0:3000");

    axum::serve(listener, app).await?;
    Ok(())
}
