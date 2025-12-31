use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::holiday::{Holiday, HolidayCalendar};

#[async_trait]
pub trait HolidayRepository: Send + Sync {
    // Holiday Calendars
    async fn find_calendar_by_id(&self, id: Uuid) -> Result<Option<HolidayCalendar>>;
    async fn find_calendar_by_code(&self, code: &str) -> Result<Option<HolidayCalendar>>;
    async fn list_calendars(&self) -> Result<Vec<HolidayCalendar>>;
    async fn create_calendar(&self, calendar: &CreateHolidayCalendar) -> Result<HolidayCalendar>;
    
    // Holidays
    async fn list_holidays_for_calendar(
        &self, 
        calendar_id: Uuid, 
        from: NaiveDate, 
        to: NaiveDate
    ) -> Result<Vec<Holiday>>;
    
    async fn is_holiday(
        &self, 
        calendar_id: Uuid, 
        date: NaiveDate
    ) -> Result<Option<Holiday>>;
    
    async fn create_holiday(&self, holiday: &CreateHoliday) -> Result<Holiday>;
    async fn delete_holiday(&self, id: Uuid) -> Result<()>;
}

pub struct CreateHolidayCalendar {
    pub code: String,
    pub name: String,
}

pub struct CreateHoliday {
    pub holiday_calendar_id: Uuid,
    pub date: NaiveDate,
    pub name: String,
}

use anyhow::bail;
use chrono::Utc;
use sqlx::{PgPool, Row};

pub struct SqlxHolidayRepository {
    pool: PgPool,
}

impl SqlxHolidayRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl HolidayRepository for SqlxHolidayRepository {
    async fn find_calendar_by_id(&self, id: Uuid) -> Result<Option<HolidayCalendar>> {
        let row = sqlx::query(
            r#"
            SELECT id, code, name, is_active, created_at, updated_at
            FROM holiday_calendars
            WHERE id = $1
        "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        Ok(Some(HolidayCalendar {
            id: row.try_get("id")?,
            code: row.try_get("code")?,
            name: row.try_get("name")?,
            is_active: row.try_get("is_active")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        }))
    }

    async fn find_calendar_by_code(&self, code: &str) -> Result<Option<HolidayCalendar>> {
        let row = sqlx::query(
            r#"
            SELECT id, code, name, is_active, created_at, updated_at
            FROM holiday_calendars
            WHERE code = $1
        "#,
        )
        .bind(code)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        Ok(Some(HolidayCalendar {
            id: row.try_get("id")?,
            code: row.try_get("code")?,
            name: row.try_get("name")?,
            is_active: row.try_get("is_active")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        }))
    }

    async fn list_calendars(&self) -> Result<Vec<HolidayCalendar>> {
        let rows = sqlx::query(
            r#"
            SELECT id, code, name, is_active, created_at, updated_at
            FROM holiday_calendars
            ORDER BY code
        "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let calendars = rows
            .into_iter()
            .map(|row| -> Result<HolidayCalendar, sqlx::Error> {
                Ok(HolidayCalendar {
                    id: row.try_get("id")?,
                    code: row.try_get("code")?,
                    name: row.try_get("name")?,
                    is_active: row.try_get("is_active")?,
                    created_at: row.try_get("created_at")?,
                    updated_at: row.try_get("updated_at")?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(calendars)
    }

    async fn create_calendar(&self, calendar: &CreateHolidayCalendar) -> Result<HolidayCalendar> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO holiday_calendars (id, code, name, is_active, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        )
        .bind(id)
        .bind(&calendar.code)
        .bind(&calendar.name)
        .bind(true)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(HolidayCalendar {
            id,
            code: calendar.code.clone(),
            name: calendar.name.clone(),
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    async fn list_holidays_for_calendar(
        &self, 
        calendar_id: Uuid, 
        from: NaiveDate, 
        to: NaiveDate
    ) -> Result<Vec<Holiday>> {
        let rows = sqlx::query(
            r#"
            SELECT id, holiday_calendar_id, date, name, created_at
            FROM holidays
            WHERE holiday_calendar_id = $1
              AND date >= $2
              AND date <= $3
            ORDER BY date
        "#,
        )
        .bind(calendar_id)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await?;

        let holidays = rows
            .into_iter()
            .map(|row| -> Result<Holiday, sqlx::Error> {
                Ok(Holiday {
                    id: row.try_get("id")?,
                    holiday_calendar_id: row.try_get("holiday_calendar_id")?,
                    date: row.try_get("date")?,
                    name: row.try_get("name")?,
                    created_at: row.try_get("created_at")?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(holidays)
    }

    async fn is_holiday(
        &self, 
        calendar_id: Uuid, 
        date: NaiveDate
    ) -> Result<Option<Holiday>> {
        let row = sqlx::query(
            r#"
            SELECT id, holiday_calendar_id, date, name, created_at
            FROM holidays
            WHERE holiday_calendar_id = $1
              AND date = $2
        "#,
        )
        .bind(calendar_id)
        .bind(date)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        Ok(Some(Holiday {
            id: row.try_get("id")?,
            holiday_calendar_id: row.try_get("holiday_calendar_id")?,
            date: row.try_get("date")?,
            name: row.try_get("name")?,
            created_at: row.try_get("created_at")?,
        }))
    }

    async fn create_holiday(&self, holiday: &CreateHoliday) -> Result<Holiday> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO holidays (id, holiday_calendar_id, date, name, created_at)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (holiday_calendar_id, date) DO NOTHING
        "#,
        )
        .bind(id)
        .bind(holiday.holiday_calendar_id)
        .bind(holiday.date)
        .bind(&holiday.name)
        .bind(now)
        .execute(&self.pool)
        .await?;

        // Hole den erstellten Holiday zurück (oder den existierenden bei Conflict)
        self.is_holiday(holiday.holiday_calendar_id, holiday.date).await?
            .ok_or_else(|| anyhow::anyhow!("Failed to create or retrieve holiday"))
    }

    async fn delete_holiday(&self, id: Uuid) -> Result<()> {
        let res = sqlx::query(
            r#"
            DELETE FROM holidays
            WHERE id = $1
        "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

        if res.rows_affected() == 0 {
            bail!("Holiday not found: {}", id);
        }

        Ok(())
    }
}

