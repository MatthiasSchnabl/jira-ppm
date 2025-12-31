use anyhow::{Result, bail};
use async_trait::async_trait;
use chrono::Utc;
use rust_decimal::Decimal;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::domain::work_calendar::WorkCalendar;

#[async_trait]
pub trait WorkCalendarRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<WorkCalendar>>;
    async fn find_by_name(&self, name: &str) -> Result<Option<WorkCalendar>>;
    async fn list_all(&self) -> Result<Vec<WorkCalendar>>;
    async fn list_active(&self) -> Result<Vec<WorkCalendar>>;
    async fn create(&self, calendar: &CreateWorkCalendar) -> Result<WorkCalendar>;
    async fn update(&self, id: Uuid, calendar: &UpdateWorkCalendar) -> Result<WorkCalendar>;
    async fn deactivate(&self, id: Uuid) -> Result<()>;
}

pub struct CreateWorkCalendar {
    pub name: String,
    pub mon_hours: Decimal,
    pub tue_hours: Decimal,
    pub wed_hours: Decimal,
    pub thu_hours: Decimal,
    pub fri_hours: Decimal,
    pub sat_hours: Decimal,
    pub sun_hours: Decimal,
}

pub struct UpdateWorkCalendar {
    pub name: Option<String>,
    pub mon_hours: Option<Decimal>,
    pub tue_hours: Option<Decimal>,
    pub wed_hours: Option<Decimal>,
    pub thu_hours: Option<Decimal>,
    pub fri_hours: Option<Decimal>,
    pub sat_hours: Option<Decimal>,
    pub sun_hours: Option<Decimal>,
    pub is_active: Option<bool>,
}

pub struct SqlxWorkCalendarRepository {
    pool: PgPool,
}

impl SqlxWorkCalendarRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl WorkCalendarRepository for SqlxWorkCalendarRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<WorkCalendar>> {
        let row = sqlx::query(
            r#"
            SELECT id, name, mon_hours, tue_hours, wed_hours, thu_hours, fri_hours, sat_hours, sun_hours,
                   is_active, created_at, updated_at
            FROM work_calendars
            WHERE id = $1
        "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        Ok(Some(WorkCalendar {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            mon_hours: row.try_get("mon_hours")?,
            tue_hours: row.try_get("tue_hours")?,
            wed_hours: row.try_get("wed_hours")?,
            thu_hours: row.try_get("thu_hours")?,
            fri_hours: row.try_get("fri_hours")?,
            sat_hours: row.try_get("sat_hours")?,
            sun_hours: row.try_get("sun_hours")?,
            is_active: row.try_get("is_active")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        }))
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<WorkCalendar>> {
        let row = sqlx::query(
            r#"
            SELECT id, name, mon_hours, tue_hours, wed_hours, thu_hours, fri_hours, sat_hours, sun_hours,
                   is_active, created_at, updated_at
            FROM work_calendars
            WHERE name = $1
        "#,
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        Ok(Some(WorkCalendar {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            mon_hours: row.try_get("mon_hours")?,
            tue_hours: row.try_get("tue_hours")?,
            wed_hours: row.try_get("wed_hours")?,
            thu_hours: row.try_get("thu_hours")?,
            fri_hours: row.try_get("fri_hours")?,
            sat_hours: row.try_get("sat_hours")?,
            sun_hours: row.try_get("sun_hours")?,
            is_active: row.try_get("is_active")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        }))
    }

    async fn list_all(&self) -> Result<Vec<WorkCalendar>> {
        let rows = sqlx::query(
            r#"
            SELECT id, name, mon_hours, tue_hours, wed_hours, thu_hours, fri_hours, sat_hours, sun_hours,
                   is_active, created_at, updated_at
            FROM work_calendars
            ORDER BY name
        "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let calendars = rows
            .into_iter()
            .map(|row| -> Result<WorkCalendar, sqlx::Error> {
                Ok(WorkCalendar {
                    id: row.try_get("id")?,
                    name: row.try_get("name")?,
                    mon_hours: row.try_get("mon_hours")?,
                    tue_hours: row.try_get("tue_hours")?,
                    wed_hours: row.try_get("wed_hours")?,
                    thu_hours: row.try_get("thu_hours")?,
                    fri_hours: row.try_get("fri_hours")?,
                    sat_hours: row.try_get("sat_hours")?,
                    sun_hours: row.try_get("sun_hours")?,
                    is_active: row.try_get("is_active")?,
                    created_at: row.try_get("created_at")?,
                    updated_at: row.try_get("updated_at")?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(calendars)
    }

    async fn list_active(&self) -> Result<Vec<WorkCalendar>> {
        let rows = sqlx::query(
            r#"
            SELECT id, name, mon_hours, tue_hours, wed_hours, thu_hours, fri_hours, sat_hours, sun_hours,
                   is_active, created_at, updated_at
            FROM work_calendars
            WHERE is_active = TRUE
            ORDER BY name
        "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let calendars = rows
            .into_iter()
            .map(|row| -> Result<WorkCalendar, sqlx::Error> {
                Ok(WorkCalendar {
                    id: row.try_get("id")?,
                    name: row.try_get("name")?,
                    mon_hours: row.try_get("mon_hours")?,
                    tue_hours: row.try_get("tue_hours")?,
                    wed_hours: row.try_get("wed_hours")?,
                    thu_hours: row.try_get("thu_hours")?,
                    fri_hours: row.try_get("fri_hours")?,
                    sat_hours: row.try_get("sat_hours")?,
                    sun_hours: row.try_get("sun_hours")?,
                    is_active: row.try_get("is_active")?,
                    created_at: row.try_get("created_at")?,
                    updated_at: row.try_get("updated_at")?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(calendars)
    }

    async fn create(&self, calendar: &CreateWorkCalendar) -> Result<WorkCalendar> {
        let id = Uuid::new_v4();
        let now = Utc::now();
        
        sqlx::query(
            r#"
            INSERT INTO work_calendars (
                id, name, mon_hours, tue_hours, wed_hours, thu_hours, fri_hours, sat_hours, sun_hours,
                is_active, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        "#,
        )
        .bind(id)
        .bind(&calendar.name)
        .bind(calendar.mon_hours)
        .bind(calendar.tue_hours)
        .bind(calendar.wed_hours)
        .bind(calendar.thu_hours)
        .bind(calendar.fri_hours)
        .bind(calendar.sat_hours)
        .bind(calendar.sun_hours)
        .bind(true)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(WorkCalendar {
            id,
            name: calendar.name.clone(),
            mon_hours: calendar.mon_hours,
            tue_hours: calendar.tue_hours,
            wed_hours: calendar.wed_hours,
            thu_hours: calendar.thu_hours,
            fri_hours: calendar.fri_hours,
            sat_hours: calendar.sat_hours,
            sun_hours: calendar.sun_hours,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    async fn update(&self, id: Uuid, calendar: &UpdateWorkCalendar) -> Result<WorkCalendar> {
        // Prüfe ob Calendar existiert
        let _current = self.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("Work calendar not found: {}", id))?;

        let now = Utc::now();

        // Verwende COALESCE für optionale Updates
        sqlx::query(
            r#"
            UPDATE work_calendars SET
                name = COALESCE($2, name),
                mon_hours = COALESCE($3, mon_hours),
                tue_hours = COALESCE($4, tue_hours),
                wed_hours = COALESCE($5, wed_hours),
                thu_hours = COALESCE($6, thu_hours),
                fri_hours = COALESCE($7, fri_hours),
                sat_hours = COALESCE($8, sat_hours),
                sun_hours = COALESCE($9, sun_hours),
                is_active = COALESCE($10, is_active),
                updated_at = $11
            WHERE id = $1
        "#,
        )
        .bind(id)
        .bind(calendar.name.as_ref())
        .bind(calendar.mon_hours)
        .bind(calendar.tue_hours)
        .bind(calendar.wed_hours)
        .bind(calendar.thu_hours)
        .bind(calendar.fri_hours)
        .bind(calendar.sat_hours)
        .bind(calendar.sun_hours)
        .bind(calendar.is_active)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.find_by_id(id).await?
            .ok_or_else(|| anyhow::anyhow!("Work calendar not found after update"))
    }

    async fn deactivate(&self, id: Uuid) -> Result<()> {
        let res = sqlx::query(
            r#"
            UPDATE work_calendars
            SET is_active = FALSE, updated_at = NOW()
            WHERE id = $1
        "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

        if res.rows_affected() == 0 {
            bail!("Work calendar not found: {}", id);
        }

        Ok(())
    }
}

