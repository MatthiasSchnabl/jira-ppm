use anyhow::Result;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::calendar_assignment::{HolidayCalendarAssignment, WorkCalendarAssignment};
use crate::infrastructure::db::calendar_assignment_repository::{
    CalendarAssignmentRepository, CreateHolidayCalendarAssignment, CreateWorkCalendarAssignment,
};

pub struct CalendarAssignmentService<A: CalendarAssignmentRepository> {
    repo: A,
}

impl<A: CalendarAssignmentRepository> CalendarAssignmentService<A> {
    pub fn new(repo: A) -> Self {
        Self { repo }
    }

    /// Weist User einen Work Calendar zu
    /// Prüft auf Überlappung (zusätzlich zur DB-Constraint für bessere Fehlermeldung)
    pub async fn assign_work_calendar(
        &self,
        user_email: &str,
        work_calendar_id: Uuid,
        valid_from: NaiveDate,
        valid_to: Option<NaiveDate>,
        note: Option<String>,
    ) -> Result<WorkCalendarAssignment> {
        // Prüfe auf Überlappungen
        let existing = self.repo.list_work_calendar_assignments(user_email).await?;
        for assignment in existing {
            if assignment.is_valid_on(valid_from)
                || valid_to.map_or(false, |to| assignment.is_valid_on(to))
                || (assignment.valid_from <= valid_from
                    && assignment.valid_to.map_or(true, |a_to| a_to >= valid_from))
            {
                anyhow::bail!(
                    "Overlapping work calendar assignment exists for user {} from {} to {:?}",
                    user_email,
                    assignment.valid_from,
                    assignment.valid_to
                );
            }
        }

        let assignment = CreateWorkCalendarAssignment {
            user_email: user_email.to_string(),
            work_calendar_id,
            valid_from,
            valid_to,
            note,
        };

        self.repo.assign_work_calendar(&assignment).await
    }

    /// Beendet aktuelle Zuordnung zu einem Datum
    pub async fn end_work_calendar_assignment(
        &self,
        assignment_id: Uuid,
        end_date: NaiveDate,
    ) -> Result<()> {
        self.repo.end_work_calendar_assignment(assignment_id, end_date).await
    }

    /// Analog für Holiday Calendar
    pub async fn assign_holiday_calendar(
        &self,
        user_email: &str,
        holiday_calendar_id: Uuid,
        valid_from: NaiveDate,
        valid_to: Option<NaiveDate>,
        note: Option<String>,
    ) -> Result<HolidayCalendarAssignment> {
        // Prüfe auf Überlappungen
        let existing = self.repo.list_holiday_calendar_assignments(user_email).await?;
        for assignment in existing {
            if assignment.is_valid_on(valid_from)
                || valid_to.map_or(false, |to| assignment.is_valid_on(to))
                || (assignment.valid_from <= valid_from
                    && assignment.valid_to.map_or(true, |a_to| a_to >= valid_from))
            {
                anyhow::bail!(
                    "Overlapping holiday calendar assignment exists for user {} from {} to {:?}",
                    user_email,
                    assignment.valid_from,
                    assignment.valid_to
                );
            }
        }

        let assignment = CreateHolidayCalendarAssignment {
            user_email: user_email.to_string(),
            holiday_calendar_id,
            valid_from,
            valid_to,
            note,
        };

        self.repo.assign_holiday_calendar(&assignment).await
    }

    pub async fn get_work_calendar_assignments(
        &self,
        user_email: &str,
    ) -> Result<Vec<WorkCalendarAssignment>> {
        self.repo.list_work_calendar_assignments(user_email).await
    }

    pub async fn get_holiday_calendar_assignments(
        &self,
        user_email: &str,
    ) -> Result<Vec<HolidayCalendarAssignment>> {
        self.repo.list_holiday_calendar_assignments(user_email).await
    }
}

