use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

pub struct WorkCalendarAssignment {
    pub id: Uuid,
    pub user_email: String,
    pub work_calendar_id: Uuid,
    pub valid_from: NaiveDate,
    pub valid_to: Option<NaiveDate>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct HolidayCalendarAssignment {
    pub id: Uuid,
    pub user_email: String,
    pub holiday_calendar_id: Uuid,
    pub valid_from: NaiveDate,
    pub valid_to: Option<NaiveDate>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl WorkCalendarAssignment {
    pub fn is_valid_on(&self, date: NaiveDate) -> bool {
        date >= self.valid_from 
            && self.valid_to.map_or(true, |to| date <= to)
    }
}

impl HolidayCalendarAssignment {
    pub fn is_valid_on(&self, date: NaiveDate) -> bool {
        date >= self.valid_from 
            && self.valid_to.map_or(true, |to| date <= to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn sample_assignment() -> WorkCalendarAssignment {
        WorkCalendarAssignment {
            id: Uuid::new_v4(),
            user_email: "test@example.com".to_string(),
            work_calendar_id: Uuid::new_v4(),
            valid_from: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            valid_to: Some(NaiveDate::from_ymd_opt(2025, 12, 31).unwrap()),
            note: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_is_valid_on() {
        let assignment = sample_assignment();
        assert!(assignment.is_valid_on(NaiveDate::from_ymd_opt(2025, 6, 15).unwrap()));
        assert!(assignment.is_valid_on(NaiveDate::from_ymd_opt(2025, 1, 1).unwrap()));
        assert!(assignment.is_valid_on(NaiveDate::from_ymd_opt(2025, 12, 31).unwrap()));
        assert!(!assignment.is_valid_on(NaiveDate::from_ymd_opt(2024, 12, 31).unwrap()));
        assert!(!assignment.is_valid_on(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()));
    }

    #[test]
    fn test_is_valid_on_open_ended() {
        let mut assignment = sample_assignment();
        assignment.valid_to = None;
        assert!(assignment.is_valid_on(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()));
        assert!(assignment.is_valid_on(NaiveDate::from_ymd_opt(2030, 1, 1).unwrap()));
    }
}







