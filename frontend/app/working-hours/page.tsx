"use client";

import { AddCalendarDialog } from "@/components/work-calendars/add-calendar-dialog";
import { CalendarTable } from "@/components/work-calendars/calendar-table";

export default function WorkingHoursPage() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold">Arbeitszeiten</h1>
          <p className="text-muted-foreground">
            Verwalten Sie Arbeitszeitmodelle und weisen Sie diese Benutzern zu
          </p>
        </div>
        <AddCalendarDialog />
      </div>

      <CalendarTable />
    </div>
  );
}
