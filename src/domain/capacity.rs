use chrono::NaiveDate;
use rust_decimal::Decimal;

/// Kapazität für einen einzelnen Tag
pub struct DailyCapacity {
    pub date: NaiveDate,
    pub scheduled_hours: Decimal,  // Aus WorkCalendar
    pub is_holiday: bool,
    pub holiday_name: Option<String>,
    pub available_hours: Decimal,  // Nach Feiertag-Abzug
}

/// Aggregierte Kapazität für einen Zeitraum
pub struct PeriodCapacity {
    pub user_email: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub total_scheduled_hours: Decimal,
    pub holiday_hours: Decimal,
    pub available_hours: Decimal,
    pub working_days: u32,
    pub holiday_days: u32,
}







