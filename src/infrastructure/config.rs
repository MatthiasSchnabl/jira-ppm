use anyhow::Context;

#[derive(Clone, Debug)]
pub struct Config {
    pub supabase: SupabaseConfig,
    pub jira: JiraConfig,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        Ok(Self {
            supabase: SupabaseConfig::from_env()?,
            jira: JiraConfig::from_env()?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct JiraConfig {
    pub jira_api_token: String,
    pub jira_email: String,
    pub jira_base_url: String,
}

impl JiraConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        Ok(Self {
            jira_api_token: std::env::var("JIRA_API_TOKEN").context("JIRA_API_TOKEN fehlt")?,
            jira_email: std::env::var("JIRA_EMAIL").context("JIRA_EMAIL fehlt")?,
            jira_base_url: std::env::var("JIRA_BASE_URL").context("JIRA_BASE_URL fehlt")?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct SupabaseConfig {
    pub database_url: String,
    pub supabase_url: String,
    pub service_role_key: String,
}

impl SupabaseConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        Ok(Self {
            database_url: std::env::var("SUPABASE_DB_URL").context("Database URL fehlt")?,
            supabase_url: std::env::var("SUPABASE_URL").context("Supabase URL fehlt")?,
            service_role_key: std::env::var("SERVICE_ROLE_KEY")
                .context("Supabase service role key fehlt")?,
        })
    }
}
