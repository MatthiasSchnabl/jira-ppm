use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, sqlx::Type)]
#[sqlx(type_name = "Abteilung", rename_all = "lowercase")]
pub enum Abteilung {
    IT,
    Ecommerce,
    Wholesale,
    Retail,
}

impl FromStr for Abteilung {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let normalized = raw.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            anyhow::bail!("Abteilung ist leer: {raw}");
        }

        match normalized.as_str() {
            "it" => Ok(Abteilung::IT),
            "ecommerce" => Ok(Abteilung::Ecommerce),
            "wholesale" => Ok(Abteilung::Wholesale),
            "retail" => Ok(Abteilung::Retail),
            _ => anyhow::bail!("Keine Abteilung gefunden"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
pub enum UserRole {
    Admin,
    User,
}

impl FromStr for UserRole {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let normalized = raw.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            anyhow::bail!("User-Rolle ist leer: {raw}");
        }

        match normalized.as_str() {
            "admin" => Ok(UserRole::Admin),
            "user" => Ok(UserRole::User),
            _ => anyhow::bail!("Keine passende Rolle gefunden"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct JiraUser {
    pub email: String,
    pub display_name: Option<String>,
    pub department: Abteilung,
    pub jira_status: Option<bool>,
    pub jira_user_id: Option<String>,
    pub user_app_status: bool,
    pub user_role: UserRole,
    pub jira_sync: bool,
}

impl JiraUser {
    pub fn new(email: &str, department: &str, user_role: &str) -> anyhow::Result<Self> {
        Ok(Self {
            email: email.to_string(),
            display_name: None,
            department: Abteilung::from_str(department)?,
            jira_status: None,
            jira_user_id: None,
            user_app_status: true,
            user_role: UserRole::from_str(user_role)?,
            jira_sync: false,
        })
    }

    pub fn deactivate(mut self) -> Self {
        self.user_app_status = false;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_user() -> anyhow::Result<JiraUser> {
        JiraUser::new("m.schnabl@thomassabo.com", "IT", "admin")
    }

    #[test]
    fn test_create_jira_user() {
        let expected = JiraUser {
            email: "m.schnabl@thomassabo.com".to_string(),
            display_name: None,
            department: Abteilung::IT,
            jira_status: None,
            jira_user_id: None,
            user_app_status: true,
            user_role: UserRole::Admin,
            jira_sync: false,
        };
        let created = sample_user().unwrap();

        assert_eq!(created, expected);
    }

    #[test]
    fn test_deactivate_jira_user() {
        let expected = JiraUser {
            email: "m.schnabl@thomassabo.com".to_string(),
            display_name: None,
            department: Abteilung::IT,
            jira_status: None,
            jira_user_id: None,
            user_app_status: false,
            user_role: UserRole::Admin,
            jira_sync: false,
        };
        let deactivated = sample_user().unwrap().deactivate();

        assert_eq!(deactivated, expected);
    }
}
