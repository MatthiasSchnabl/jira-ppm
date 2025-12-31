use anyhow::Result;
use uuid::Uuid;

use crate::domain::work_calendar::WorkCalendar;
use crate::infrastructure::db::work_calendar_repository::{
    CreateWorkCalendar, UpdateWorkCalendar, WorkCalendarRepository,
};

pub struct WorkCalendarService<R: WorkCalendarRepository> {
    repo: R,
}

impl<R: WorkCalendarRepository> WorkCalendarService<R> {
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    pub async fn create(&self, input: CreateWorkCalendar) -> Result<WorkCalendar> {
        // Prüfe ob Name bereits existiert
        if self.repo.find_by_name(&input.name).await?.is_some() {
            anyhow::bail!("Work calendar with name '{}' already exists", input.name);
        }

        self.repo.create(&input).await
    }

    pub async fn update(&self, id: Uuid, input: UpdateWorkCalendar) -> Result<WorkCalendar> {
        // Prüfe ob Name bereits existiert (wenn geändert)
        if let Some(ref name) = input.name {
            if let Some(existing) = self.repo.find_by_name(name).await? {
                if existing.id != id {
                    anyhow::bail!("Work calendar with name '{}' already exists", name);
                }
            }
        }

        self.repo.update(id, &input).await
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<WorkCalendar> {
        self.repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Work calendar not found: {}", id))
    }

    pub async fn list_active(&self) -> Result<Vec<WorkCalendar>> {
        self.repo.list_active().await
    }

    pub async fn list_all(&self) -> Result<Vec<WorkCalendar>> {
        self.repo.list_all().await
    }

    pub async fn deactivate(&self, id: Uuid) -> Result<()> {
        self.repo.deactivate(id).await
    }
}

