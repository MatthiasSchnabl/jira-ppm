use anyhow::Context;
use reqwest::{
    Client,
    header::{ACCEPT, CONTENT_TYPE, HeaderMap, HeaderValue},
};

use crate::application::user_service::{JiraAccount, JiraGateway};
use crate::infrastructure::config::JiraConfig;
use crate::infrastructure::jira::dto::JiraUserDto;

pub struct JiraClient {
    http: Client,
    base_url: String,
    auth_email: String,
    token: String,
}

impl JiraClient {
    pub fn new(cfg: &JiraConfig) -> anyhow::Result<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let http = Client::builder()
            .default_headers(headers)
            .user_agent("jira-ppm/0.1")
            .build()
            .context("reqwest Client build failed")?;

        Ok(Self {
            http,
            base_url: cfg.jira_base_url.clone(),
            auth_email: cfg.jira_email.clone(),
            token: cfg.jira_api_token.clone(),
        })
    }
}

#[async_trait::async_trait]
impl JiraGateway for JiraClient {
    async fn fetch_account(&self, email: &str) -> anyhow::Result<JiraAccount> {
        let url = format!("{}/rest/api/3/user/search?query={}", self.base_url, email);

        let users = self
            .http
            .get(url)
            .basic_auth(&self.auth_email, Some(&self.token))
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<JiraUserDto>>()
            .await?;

        let user = users.into_iter().next().context("No user found")?;
        Ok(JiraAccount {
            display_name: user.display_name,
            jira_user_id: user.jira_user_id,
            jira_status: user.jira_status,
        })
    }
}
