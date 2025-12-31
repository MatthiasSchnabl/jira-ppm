use anyhow::Result;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::holiday::{Holiday, HolidayCalendar};
use crate::infrastructure::db::holiday_repository::{
    CreateHoliday, CreateHolidayCalendar, HolidayRepository,
};

pub struct HolidayService<H: HolidayRepository> {
    repo: H,
}

impl<H: HolidayRepository> HolidayService<H> {
    pub fn new(repo: H) -> Self {
        Self { repo }
    }

    pub async fn get_calendar_by_id(&self, id: Uuid) -> Result<HolidayCalendar> {
        self.repo
            .find_calendar_by_id(id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Holiday calendar not found: {}", id))
    }

    pub async fn get_calendar_by_code(&self, code: &str) -> Result<HolidayCalendar> {
        self.repo
            .find_calendar_by_code(code)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Holiday calendar not found: {}", code))
    }

    pub async fn list_calendars(&self) -> Result<Vec<HolidayCalendar>> {
        self.repo.list_calendars().await
    }

    pub async fn create_calendar(&self, code: String, name: String) -> Result<HolidayCalendar> {
        // Prüfe ob Code bereits existiert
        if self.repo.find_calendar_by_code(&code).await?.is_some() {
            anyhow::bail!("Holiday calendar with code '{}' already exists", code);
        }

        let calendar = CreateHolidayCalendar { code, name };
        self.repo.create_calendar(&calendar).await
    }

    pub async fn list_holidays(
        &self,
        calendar_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<Holiday>> {
        self.repo.list_holidays_for_calendar(calendar_id, from, to).await
    }

    pub async fn is_holiday(&self, calendar_id: Uuid, date: NaiveDate) -> Result<bool> {
        Ok(self.repo.is_holiday(calendar_id, date).await?.is_some())
    }

    pub async fn create_holiday(
        &self,
        calendar_id: Uuid,
        date: NaiveDate,
        name: String,
    ) -> Result<Holiday> {
        let holiday = CreateHoliday {
            holiday_calendar_id: calendar_id,
            date,
            name,
        };
        self.repo.create_holiday(&holiday).await
    }

    pub async fn delete_holiday(&self, id: Uuid) -> Result<()> {
        self.repo.delete_holiday(id).await
    }
}

