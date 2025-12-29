mod application;
mod domain;
mod infrastructure;
mod presentation;

use application::user_service::UserService;
use infrastructure::{
    config::Config,
    db::user_repository::{SqlxUserRepository, create_pool},
    jira::client::JiraClient,
};

#[tokio::main]
async fn main() {
    let cfg = Config::from_env().expect("Config laden fehlgeschlagen");

    let pool = create_pool(&cfg.supabase.database_url)
        .await
        .expect("DB-Verbindung fehlgeschlagen");
    let repo = SqlxUserRepository::new(pool);

    let jira_client = JiraClient::new(&cfg.jira).expect("Jira-Client Setup fehlgeschlagen");

    let user_service = UserService::new(repo, jira_client);

    // Beispiel-Aufrufe. In der späteren HTTP-Schicht werden hier Routen auf den Service zeigen.

    if let Err(e) = user_service.delete_user("test@example.com").await {
        eprintln!("Konnte User nicht löschen: {e:?}");
    }

    if let Err(e) = user_service
        .create_user("test@example.com", "it", "user")
        .await
    {
        eprintln!("Konnte User nicht anlegen: {e:?}");
    }

    if let Err(e) = user_service
        .sync_user_with_jira("m.schnabl@thomassabo.com")
        .await
    {
        eprintln!("Konnte User nicht mit Jira synchronisieren: {e:?}");
    }

    if let Err(e) = user_service.get_all_users().await {
        eprintln!("Konnte User nicht abrufen: {e:?}");
    }
}
