use serde::Deserialize;

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct JiraUserDto {
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "accountId")]
    pub jira_user_id: String,
    #[serde(rename = "active")]
    pub jira_status: bool,
}
