use anyhow::{Result, anyhow};

use crate::domain::user::JiraUser;

#[derive(Debug, Clone)]
pub struct JiraAccount {
    pub display_name: String,
    pub jira_user_id: String,
    pub jira_status: bool,
}

/// Port für die Datenbank.
#[async_trait::async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_email(&self, email: &str) -> Result<Option<JiraUser>>;
    async fn create(&self, user: JiraUser) -> Result<()>;
    async fn delete(&self, email: &str) -> Result<()>;
    async fn update(&self, user: JiraUser) -> Result<()>;
    async fn list_all(&self) -> Result<Vec<JiraUser>>;
}

/// Port für Jira-HTTP.
#[async_trait::async_trait]
pub trait JiraGateway: Send + Sync {
    async fn fetch_account(&self, email: &str) -> Result<JiraAccount>;
}

pub struct UserService<R: UserRepository, J: JiraGateway> {
    repo: R,
    jira: J,
}

impl<R: UserRepository, J: JiraGateway> UserService<R, J> {
    pub fn new(repo: R, jira: J) -> Self {
        Self { repo, jira }
    }

    pub async fn create_user(&self, email: &str, department: &str, role: &str) -> Result<()> {
        let user = JiraUser::new(email, department, role)?;
        self.repo.create(user).await
    }

    pub async fn delete_user(&self, email: &str) -> Result<()> {
        self.repo.delete(email).await
    }

    pub async fn get_all_users(&self) -> Result<Vec<JiraUser>> {
        self.repo.list_all().await
    }

    pub async fn get_user_by_email(&self, email: &str) -> Result<JiraUser> {
        self.repo
            .find_by_email(email)
            .await?
            .ok_or_else(|| anyhow!("User not found: {email}"))
    }

    pub async fn sync_user_with_jira(&self, email: &str) -> Result<JiraUser> {
        let mut user = self
            .repo
            .find_by_email(email)
            .await?
            .ok_or_else(|| anyhow!("User not found: {email}"))?;

        let dto = self.jira.fetch_account(&user.email).await?;

        user.display_name = Some(dto.display_name);
        user.jira_user_id = Some(dto.jira_user_id);
        user.jira_status = Some(dto.jira_status);
        user.jira_sync = true;

        self.repo.update(user.clone()).await?;
        Ok(user)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct InMemoryRepo {
        users: Vec<JiraUser>,
    }

    #[async_trait::async_trait]
    impl UserRepository for InMemoryRepo {
        async fn find_by_email(&self, _email: &str) -> Result<Option<JiraUser>> {
            Ok(self.users.iter().find(|u| u.email == _email).cloned())
        }

        async fn create(&self, _user: JiraUser) -> Result<()> {
            Ok(())
        }

        async fn delete(&self, _email: &str) -> Result<()> {
            Ok(())
        }

        async fn update(&self, _user: JiraUser) -> Result<()> {
            Ok(())
        }

        async fn list_all(&self) -> Result<Vec<JiraUser>> {
            Ok(self.users.clone())
        }
    }

    struct FakeJira;

    #[async_trait::async_trait]
    impl JiraGateway for FakeJira {
        async fn fetch_account(&self, _email: &str) -> Result<JiraAccount> {
            Ok(JiraAccount {
                display_name: "Display".into(),
                jira_user_id: "abc123".into(),
                jira_status: true,
            })
        }
    }

    #[tokio::test]
    async fn sync_user_sets_jira_fields() {
        let user = JiraUser {
            email: "t@example.com".into(),
            display_name: None,
            department: crate::domain::user::Abteilung::IT,
            jira_status: None,
            jira_user_id: None,
            user_app_status: true,
            user_role: crate::domain::user::UserRole::User,
            jira_sync: false,
        };
        let repo = InMemoryRepo { users: vec![user] };
        let service = UserService::new(repo, FakeJira);

        let synced = service.sync_user_with_jira("t@example.com").await.unwrap();

        assert_eq!(synced.display_name.as_deref(), Some("Display"));
        assert_eq!(synced.jira_user_id.as_deref(), Some("abc123"));
        assert_eq!(synced.jira_status, Some(true));
        assert!(synced.jira_sync);
    }

    #[tokio::test]
    async fn get_all_users_returns_list() {
        let users = vec![
            JiraUser::new("a@example.com", "it", "user").unwrap(),
            JiraUser::new("b@example.com", "retail", "user").unwrap(),
        ];
        let repo = InMemoryRepo {
            users: users.clone(),
        };
        let service = UserService::new(repo, FakeJira);

        let all = service.get_all_users().await.unwrap();
        assert_eq!(all, users);
    }
}
