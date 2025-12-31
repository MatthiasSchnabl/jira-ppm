use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::{
    calendar_assignment::{HolidayCalendarAssignment, WorkCalendarAssignment},
    holiday::HolidayCalendar,
    work_calendar::WorkCalendar,
};

#[async_trait]
pub trait CalendarAssignmentRepository: Send + Sync {
    // Work Calendar Assignments
    async fn find_work_calendar_for_user_on_date(
        &self, 
        user_email: &str, 
        date: NaiveDate
    ) -> Result<Option<WorkCalendar>>;
    
    async fn list_work_calendar_assignments(
        &self, 
        user_email: &str
    ) -> Result<Vec<WorkCalendarAssignment>>;
    
    async fn assign_work_calendar(
        &self, 
        assignment: &CreateWorkCalendarAssignment
    ) -> Result<WorkCalendarAssignment>;
    
    async fn end_work_calendar_assignment(
        &self, 
        id: Uuid, 
        end_date: NaiveDate
    ) -> Result<()>;
    
    // Holiday Calendar Assignments (analog)
    async fn find_holiday_calendar_for_user_on_date(
        &self, 
        user_email: &str, 
        date: NaiveDate
    ) -> Result<Option<HolidayCalendar>>;
    
    async fn list_holiday_calendar_assignments(
        &self, 
        user_email: &str
    ) -> Result<Vec<HolidayCalendarAssignment>>;
    
    async fn assign_holiday_calendar(
        &self, 
        assignment: &CreateHolidayCalendarAssignment
    ) -> Result<HolidayCalendarAssignment>;
}

pub struct CreateWorkCalendarAssignment {
    pub user_email: String,
    pub work_calendar_id: Uuid,
    pub valid_from: NaiveDate,
    pub valid_to: Option<NaiveDate>,
    pub note: Option<String>,
}

pub struct CreateHolidayCalendarAssignment {
    pub user_email: String,
    pub holiday_calendar_id: Uuid,
    pub valid_from: NaiveDate,
    pub valid_to: Option<NaiveDate>,
    pub note: Option<String>,
}

use anyhow::{Context, bail};
use chrono::Utc;
use sqlx::{PgPool, Row};

pub struct SqlxCalendarAssignmentRepository {
    pool: PgPool,
}

impl SqlxCalendarAssignmentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CalendarAssignmentRepository for SqlxCalendarAssignmentRepository {
    async fn find_work_calendar_for_user_on_date(
        &self, 
        user_email: &str, 
        date: NaiveDate
    ) -> Result<Option<WorkCalendar>> {
        let row = sqlx::query(
            r#"
            SELECT wc.id, wc.name, wc.mon_hours, wc.tue_hours, wc.wed_hours, wc.thu_hours,
                   wc.fri_hours, wc.sat_hours, wc.sun_hours, wc.is_active, wc.created_at, wc.updated_at
            FROM user_work_calendar_assignments ua
            JOIN work_calendars wc ON ua.work_calendar_id = wc.id
            WHERE ua.user_email = $1
              AND ua.valid_from <= $2
              AND (ua.valid_to IS NULL OR ua.valid_to >= $2)
            ORDER BY ua.valid_from DESC
            LIMIT 1
        "#,
        )
        .bind(user_email)
        .bind(date)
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

    async fn list_work_calendar_assignments(
        &self, 
        user_email: &str
    ) -> Result<Vec<WorkCalendarAssignment>> {
        let rows = sqlx::query(
            r#"
            SELECT id, user_email, work_calendar_id, valid_from, valid_to, note, created_at, updated_at
            FROM user_work_calendar_assignments
            WHERE user_email = $1
            ORDER BY valid_from DESC
        "#,
        )
        .bind(user_email)
        .fetch_all(&self.pool)
        .await?;

        let assignments = rows
            .into_iter()
            .map(|row| -> Result<WorkCalendarAssignment, sqlx::Error> {
                Ok(WorkCalendarAssignment {
                    id: row.try_get("id")?,
                    user_email: row.try_get("user_email")?,
                    work_calendar_id: row.try_get("work_calendar_id")?,
                    valid_from: row.try_get("valid_from")?,
                    valid_to: row.try_get("valid_to")?,
                    note: row.try_get("note")?,
                    created_at: row.try_get("created_at")?,
                    updated_at: row.try_get("updated_at")?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(assignments)
    }

    async fn assign_work_calendar(
        &self, 
        assignment: &CreateWorkCalendarAssignment
    ) -> Result<WorkCalendarAssignment> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO user_work_calendar_assignments (
                id, user_email, work_calendar_id, valid_from, valid_to, note, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
        )
        .bind(id)
        .bind(&assignment.user_email)
        .bind(assignment.work_calendar_id)
        .bind(assignment.valid_from)
        .bind(assignment.valid_to)
        .bind(assignment.note.as_ref())
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await
        .context("Failed to create work calendar assignment")?;

        Ok(WorkCalendarAssignment {
            id,
            user_email: assignment.user_email.clone(),
            work_calendar_id: assignment.work_calendar_id,
            valid_from: assignment.valid_from,
            valid_to: assignment.valid_to,
            note: assignment.note.clone(),
            created_at: now,
            updated_at: now,
        })
    }

    async fn end_work_calendar_assignment(
        &self, 
        id: Uuid, 
        end_date: NaiveDate
    ) -> Result<()> {
        let res = sqlx::query(
            r#"
            UPDATE user_work_calendar_assignments
            SET valid_to = $2, updated_at = NOW()
            WHERE id = $1
        "#,
        )
        .bind(id)
        .bind(end_date)
        .execute(&self.pool)
        .await?;

        if res.rows_affected() == 0 {
            bail!("Work calendar assignment not found: {}", id);
        }

        Ok(())
    }

    async fn find_holiday_calendar_for_user_on_date(
        &self, 
        user_email: &str, 
        date: NaiveDate
    ) -> Result<Option<HolidayCalendar>> {
        let row = sqlx::query(
            r#"
            SELECT hc.id, hc.code, hc.name, hc.is_active, hc.created_at, hc.updated_at
            FROM user_holiday_calendar_assignments ua
            JOIN holiday_calendars hc ON ua.holiday_calendar_id = hc.id
            WHERE ua.user_email = $1
              AND ua.valid_from <= $2
              AND (ua.valid_to IS NULL OR ua.valid_to >= $2)
            ORDER BY ua.valid_from DESC
            LIMIT 1
        "#,
        )
        .bind(user_email)
        .bind(date)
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

    async fn list_holiday_calendar_assignments(
        &self, 
        user_email: &str
    ) -> Result<Vec<HolidayCalendarAssignment>> {
        let rows = sqlx::query(
            r#"
            SELECT id, user_email, holiday_calendar_id, valid_from, valid_to, note, created_at, updated_at
            FROM user_holiday_calendar_assignments
            WHERE user_email = $1
            ORDER BY valid_from DESC
        "#,
        )
        .bind(user_email)
        .fetch_all(&self.pool)
        .await?;

        let assignments = rows
            .into_iter()
            .map(|row| -> Result<HolidayCalendarAssignment, sqlx::Error> {
                Ok(HolidayCalendarAssignment {
                    id: row.try_get("id")?,
                    user_email: row.try_get("user_email")?,
                    holiday_calendar_id: row.try_get("holiday_calendar_id")?,
                    valid_from: row.try_get("valid_from")?,
                    valid_to: row.try_get("valid_to")?,
                    note: row.try_get("note")?,
                    created_at: row.try_get("created_at")?,
                    updated_at: row.try_get("updated_at")?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(assignments)
    }

    async fn assign_holiday_calendar(
        &self, 
        assignment: &CreateHolidayCalendarAssignment
    ) -> Result<HolidayCalendarAssignment> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO user_holiday_calendar_assignments (
                id, user_email, holiday_calendar_id, valid_from, valid_to, note, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
        )
        .bind(id)
        .bind(&assignment.user_email)
        .bind(assignment.holiday_calendar_id)
        .bind(assignment.valid_from)
        .bind(assignment.valid_to)
        .bind(assignment.note.as_ref())
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await
        .context("Failed to create holiday calendar assignment")?;

        Ok(HolidayCalendarAssignment {
            id,
            user_email: assignment.user_email.clone(),
            holiday_calendar_id: assignment.holiday_calendar_id,
            valid_from: assignment.valid_from,
            valid_to: assignment.valid_to,
            note: assignment.note.clone(),
            created_at: now,
            updated_at: now,
        })
    }
}

