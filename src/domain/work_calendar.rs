use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

pub struct WorkCalendar {
    pub id: Uuid,
    pub name: String,
    pub mon_hours: Decimal,
    pub tue_hours: Decimal,
    pub wed_hours: Decimal,
    pub thu_hours: Decimal,
    pub fri_hours: Decimal,
    pub sat_hours: Decimal,
    pub sun_hours: Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl WorkCalendar {
    /// Gibt Arbeitsstunden für einen Wochentag (1=Mo..7=So)
    pub fn hours_for_weekday(&self, weekday: u8) -> Decimal {
        match weekday {
            1 => self.mon_hours,
            2 => self.tue_hours,
            3 => self.wed_hours,
            4 => self.thu_hours,
            5 => self.fri_hours,
            6 => self.sat_hours,
            7 => self.sun_hours,
            _ => Decimal::ZERO,
        }
    }
    
    /// Wochenstunden summiert
    pub fn weekly_hours(&self) -> Decimal {
        self.mon_hours + self.tue_hours + self.wed_hours 
            + self.thu_hours + self.fri_hours + self.sat_hours + self.sun_hours
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn sample_calendar() -> WorkCalendar {
        WorkCalendar {
            id: Uuid::new_v4(),
            name: "Vollzeit 40h".to_string(),
            mon_hours: Decimal::from_str("8.0").unwrap(),
            tue_hours: Decimal::from_str("8.0").unwrap(),
            wed_hours: Decimal::from_str("8.0").unwrap(),
            thu_hours: Decimal::from_str("8.0").unwrap(),
            fri_hours: Decimal::from_str("8.0").unwrap(),
            sat_hours: Decimal::ZERO,
            sun_hours: Decimal::ZERO,
            is_active: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_hours_for_weekday() {
        let cal = sample_calendar();
        assert_eq!(cal.hours_for_weekday(1), Decimal::from_str("8.0").unwrap()); // Montag
        assert_eq!(cal.hours_for_weekday(5), Decimal::from_str("8.0").unwrap()); // Freitag
        assert_eq!(cal.hours_for_weekday(6), Decimal::ZERO); // Samstag
        assert_eq!(cal.hours_for_weekday(8), Decimal::ZERO); // Ungültig
    }

    #[test]
    fn test_weekly_hours() {
        let cal = sample_calendar();
        assert_eq!(cal.weekly_hours(), Decimal::from_str("40.0").unwrap());
    }
}

