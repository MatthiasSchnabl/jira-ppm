use anyhow::{Context, Result, bail};
use sqlx::{PgPool, Row, postgres::PgPoolOptions};
use std::time::Duration;

use crate::application::user_service::UserRepository;
use crate::domain::user::{Abteilung, JiraUser, UserRole};

pub async fn create_pool(database_url: &str) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await
        .context("db connection failed")?;

    Ok(pool)
}

#[derive(Debug, sqlx::FromRow)]
struct JiraUserRow {
    pub email: String,
    pub display_name: Option<String>,
    pub department: Abteilung,
    pub jira_status: Option<bool>,
    pub jira_user_id: Option<String>,
    pub user_app_status: bool,
    pub user_role: UserRole,
    pub jira_sync: bool,
}

impl From<JiraUserRow> for JiraUser {
    fn from(row: JiraUserRow) -> JiraUser {
        JiraUser {
            email: row.email,
            display_name: row.display_name,
            department: row.department,
            jira_status: row.jira_status,
            jira_user_id: row.jira_user_id,
            user_app_status: row.user_app_status,
            user_role: row.user_role,
            jira_sync: row.jira_sync,
        }
    }
}

impl From<JiraUser> for JiraUserRow {
    fn from(user: JiraUser) -> Self {
        Self {
            email: user.email,
            display_name: user.display_name,
            department: user.department,
            jira_status: user.jira_status,
            jira_user_id: user.jira_user_id,
            user_app_status: user.user_app_status,
            user_role: user.user_role,
            jira_sync: user.jira_sync,
        }
    }
}

pub struct SqlxUserRepository {
    pool: PgPool,
}

impl SqlxUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl UserRepository for SqlxUserRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<JiraUser>> {
        let row = sqlx::query(
            r#"
            SELECT *
            FROM users
            WHERE email = $1
        "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let mapped = JiraUser {
            email: row.try_get("email")?,
            display_name: row.try_get("display_name")?,
            department: row.try_get("department")?,
            jira_status: row.try_get("jira_status")?,
            jira_user_id: row.try_get("jira_user_id")?,
            user_app_status: row.try_get("user_app_status")?,
            user_role: row.try_get("user_role")?,
            jira_sync: row.try_get("jira_sync")?,
        };

        Ok(Some(mapped))
    }

    async fn list_all(&self) -> Result<Vec<JiraUser>> {
        let rows = sqlx::query(
            r#"
            SELECT *
            FROM users
        "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let users = rows
            .into_iter()
            .map(|row| -> Result<JiraUser, sqlx::Error> {
                Ok(JiraUser {
                    email: row.try_get("email")?,
                    display_name: row.try_get("display_name")?,
                    department: row.try_get("department")?,
                    jira_status: row.try_get("jira_status")?,
                    jira_user_id: row.try_get("jira_user_id")?,
                    user_app_status: row.try_get("user_app_status")?,
                    user_role: row.try_get("user_role")?,
                    jira_sync: row.try_get("jira_sync")?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(users)
    }

    async fn create(&self, user: JiraUser) -> Result<()> {
        let row: JiraUserRow = user.into();
        sqlx::query(
            r#"
                INSERT INTO users (
                    email, display_name, department,
                    jira_status, jira_user_id,
                    user_app_status, user_role,
                    jira_sync
                )
                VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
            "#,
        )
        .bind(&row.email)
        .bind(&row.display_name)
        .bind(&row.department)
        .bind(row.jira_status)
        .bind(&row.jira_user_id)
        .bind(row.user_app_status)
        .bind(&row.user_role)
        .bind(row.jira_sync)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete(&self, email: &str) -> Result<()> {
        let res = sqlx::query(
            r#"
            DELETE FROM users
            WHERE email = $1
        "#,
        )
        .bind(email)
        .execute(&self.pool)
        .await?;

        if res.rows_affected() == 0 {
            bail!("User not found: {email}");
        }

        Ok(())
    }

    async fn update(&self, user: JiraUser) -> Result<()> {
        let row: JiraUserRow = user.into();
        sqlx::query(
            r#"
                UPDATE users SET (
                    email, display_name, department,
                    jira_status, jira_user_id,
                    user_app_status, user_role,
                    jira_sync
                ) = ($1,$2,$3,$4,$5,$6,$7,$8)
                WHERE email = $1
            "#,
        )
        .bind(&row.email)
        .bind(&row.display_name)
        .bind(&row.department)
        .bind(row.jira_status)
        .bind(&row.jira_user_id)
        .bind(row.user_app_status)
        .bind(&row.user_role)
        .bind(row.jira_sync)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
