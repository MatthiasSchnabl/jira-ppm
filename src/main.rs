mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use application::user_service::UserService;
use infrastructure::{
    config::Config,
    db::user_repository::{SqlxUserRepository, create_pool},
    jira::client::JiraClient,
};
use presentation::http::{self, AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = Config::from_env()?;

    let pool = create_pool(&cfg.supabase.database_url).await?;
    let repo = SqlxUserRepository::new(pool);

    let jira_client = JiraClient::new(&cfg.jira)?;

    let user_service = Arc::new(UserService::new(repo, jira_client));
    let state = Arc::new(AppState { user_service });

    let app = http::router(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("HTTP-API läuft auf http://0.0.0.0:3000");

    axum::serve(listener, app).await?;
    Ok(())
}
