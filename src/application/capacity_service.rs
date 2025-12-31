use anyhow::Result;
use chrono::{Datelike, NaiveDate, Weekday};
use rust_decimal::Decimal;

use crate::domain::capacity::{DailyCapacity, PeriodCapacity};
use crate::infrastructure::db::calendar_assignment_repository::CalendarAssignmentRepository;
use crate::infrastructure::db::holiday_repository::HolidayRepository;
use crate::infrastructure::db::work_calendar_repository::WorkCalendarRepository;

pub struct CapacityService<W, A, H>
where
    W: WorkCalendarRepository,
    A: CalendarAssignmentRepository,
    H: HolidayRepository,
{
    work_calendar_repo: W,
    assignment_repo: A,
    holiday_repo: H,
}

impl<W, A, H> CapacityService<W, A, H>
where
    W: WorkCalendarRepository,
    A: CalendarAssignmentRepository,
    H: HolidayRepository,
{
    pub fn new(work_calendar_repo: W, assignment_repo: A, holiday_repo: H) -> Self {
        Self {
            work_calendar_repo,
            assignment_repo,
            holiday_repo,
        }
    }

    /// Berechnet verfügbare Arbeitsstunden für einen User im Zeitraum
    pub async fn calculate_available_hours(
        &self,
        user_email: &str,
        from_date: NaiveDate,
        to_date: NaiveDate,
    ) -> Result<PeriodCapacity> {
        let daily = self.get_daily_capacity(user_email, from_date, to_date).await?;

        let total_scheduled_hours: Decimal = daily.iter().map(|d| d.scheduled_hours).sum();
        let holiday_hours: Decimal = daily
            .iter()
            .filter(|d| d.is_holiday)
            .map(|d| d.scheduled_hours)
            .sum();
        let available_hours: Decimal = daily.iter().map(|d| d.available_hours).sum();
        let working_days = daily.iter().filter(|d| !d.is_holiday && d.available_hours > Decimal::ZERO).count() as u32;
        let holiday_days = daily.iter().filter(|d| d.is_holiday).count() as u32;

        Ok(PeriodCapacity {
            user_email: user_email.to_string(),
            from_date,
            to_date,
            total_scheduled_hours,
            holiday_hours,
            available_hours,
            working_days,
            holiday_days,
        })
    }

    /// Detaillierte Tagesansicht
    pub async fn get_daily_capacity(
        &self,
        user_email: &str,
        from_date: NaiveDate,
        to_date: NaiveDate,
    ) -> Result<Vec<DailyCapacity>> {
        let mut result = Vec::new();
        let mut current_date = from_date;

        while current_date <= to_date {
            // 1. Finde gültigen WorkCalendar für den Tag
            let work_calendar = self
                .assignment_repo
                .find_work_calendar_for_user_on_date(user_email, current_date)
                .await?;

            let scheduled_hours = if let Some(ref cal) = work_calendar {
                // Wochentag bestimmen (chrono: Monday = 1, Sunday = 7)
                let weekday = current_date.weekday();
                let weekday_num = match weekday {
                    Weekday::Mon => 1,
                    Weekday::Tue => 2,
                    Weekday::Wed => 3,
                    Weekday::Thu => 4,
                    Weekday::Fri => 5,
                    Weekday::Sat => 6,
                    Weekday::Sun => 7,
                };
                cal.hours_for_weekday(weekday_num)
            } else {
                Decimal::ZERO
            };

            // 2. Finde gültigen HolidayCalendar für den Tag
            let holiday_calendar = self
                .assignment_repo
                .find_holiday_calendar_for_user_on_date(user_email, current_date)
                .await?;

            // 3. Prüfe ob Tag ein Feiertag ist
            let (is_holiday, holiday_name) = if let Some(ref cal) = holiday_calendar {
                if let Some(holiday) = self
                    .holiday_repo
                    .is_holiday(cal.id, current_date)
                    .await?
                {
                    (true, Some(holiday.name))
                } else {
                    (false, None)
                }
            } else {
                (false, None)
            };

            // 4. Berechne verfügbare Stunden: wenn Feiertag -> 0, sonst scheduled_hours
            let available_hours = if is_holiday {
                Decimal::ZERO
            } else {
                scheduled_hours
            };

            result.push(DailyCapacity {
                date: current_date,
                scheduled_hours,
                is_holiday,
                holiday_name,
                available_hours,
            });

            // Nächster Tag
            current_date = current_date
                .succ_opt()
                .ok_or_else(|| anyhow::anyhow!("Date overflow"))?;
        }

        Ok(result)
    }
}

