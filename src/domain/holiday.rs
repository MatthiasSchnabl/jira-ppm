use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

pub struct HolidayCalendar {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct Holiday {
    pub id: Uuid,
    pub holiday_calendar_id: Uuid,
    pub date: NaiveDate,
    pub name: String,
    pub created_at: DateTime<Utc>,
}







