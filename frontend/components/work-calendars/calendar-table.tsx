"use client";

import { useState } from "react";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { MoreHorizontal, Edit, UserPlus, Trash2, Loader2 } from "lucide-react";
import { useWorkCalendars, useDeactivateWorkCalendar } from "@/lib/hooks";
import { ApiError } from "@/lib/api";
import { AssignUserDialog } from "./assign-user-dialog";
import { EditCalendarDialog } from "./edit-calendar-dialog";
import type { WorkCalendar } from "@/lib/types";

export function CalendarTable() {
  const { data: calendars, isLoading, error } = useWorkCalendars();
  const deactivateMutation = useDeactivateWorkCalendar();
  const [deleteDialogOpen, setDeleteDialogOpen] = useState(false);
  const [calendarToDelete, setCalendarToDelete] = useState<WorkCalendar | null>(null);
  const [assignDialogOpen, setAssignDialogOpen] = useState(false);
  const [calendarToAssign, setCalendarToAssign] = useState<WorkCalendar | null>(null);
  const [editDialogOpen, setEditDialogOpen] = useState(false);
  const [calendarToEdit, setCalendarToEdit] = useState<WorkCalendar | null>(null);

  const handleDeactivate = (calendar: WorkCalendar) => {
    deactivateMutation.mutate(calendar.id, {
      onSuccess: () => {
        setDeleteDialogOpen(false);
        setCalendarToDelete(null);
      },
    });
  };

  const openDeleteDialog = (calendar: WorkCalendar) => {
    setCalendarToDelete(calendar);
    setDeleteDialogOpen(true);
  };

  const openAssignDialog = (calendar: WorkCalendar) => {
    setCalendarToAssign(calendar);
    setAssignDialogOpen(true);
  };

  const openEditDialog = (calendar: WorkCalendar) => {
    setCalendarToEdit(calendar);
    setEditDialogOpen(true);
  };

  const calculateWeeklyHours = (calendar: WorkCalendar) => {
    return (
      calendar.monHours +
      calendar.tueHours +
      calendar.wedHours +
      calendar.thuHours +
      calendar.friHours +
      calendar.satHours +
      calendar.sunHours
    );
  };

  if (isLoading) {
    return (
      <div className="flex items-center justify-center py-8">
        <Loader2 className="h-6 w-6 animate-spin text-muted-foreground" />
        <span className="ml-2 text-muted-foreground">Lade Arbeitszeitmodelle...</span>
      </div>
    );
  }

  if (error) {
    // Check if it's an ApiError with status code
    const isApiError = error instanceof ApiError;
    const statusCode = isApiError ? error.status : null;
    const isServerError = statusCode && statusCode >= 500;
    
    return (
      <div className="text-center py-8">
        <p className="text-destructive font-semibold">
          {isServerError 
            ? "Server-Fehler beim Laden der Arbeitszeitmodelle" 
            : "Fehler beim Laden der Arbeitszeitmodelle"}
        </p>
        <p className="text-sm text-muted-foreground mt-2">
          {error instanceof Error ? error.message : "Unbekannter Fehler"}
        </p>
        {isServerError && (
          <p className="text-xs text-muted-foreground mt-4">
            Bitte überprüfen Sie die Backend-Logs oder kontaktieren Sie den Administrator.
            {statusCode && ` (HTTP ${statusCode})`}
          </p>
        )}
        <Button
          variant="outline"
          className="mt-4"
          onClick={() => window.location.reload()}
        >
          Seite neu laden
        </Button>
      </div>
    );
  }

  if (!calendars || calendars.length === 0) {
    return (
      <div className="text-center py-8">
        <p className="text-muted-foreground">Keine Arbeitszeitmodelle gefunden.</p>
      </div>
    );
  }

  return (
    <>
      <div className="rounded-md border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Name</TableHead>
              <TableHead>Wochenstunden</TableHead>
              <TableHead>Mo</TableHead>
              <TableHead>Di</TableHead>
              <TableHead>Mi</TableHead>
              <TableHead>Do</TableHead>
              <TableHead>Fr</TableHead>
              <TableHead>Sa</TableHead>
              <TableHead>So</TableHead>
              <TableHead>Status</TableHead>
              <TableHead className="w-[100px]">Aktionen</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {calendars.map((calendar) => (
              <TableRow key={calendar.id}>
                <TableCell className="font-medium">{calendar.name}</TableCell>
                <TableCell>{calculateWeeklyHours(calendar)}h</TableCell>
                <TableCell>{calendar.monHours}h</TableCell>
                <TableCell>{calendar.tueHours}h</TableCell>
                <TableCell>{calendar.wedHours}h</TableCell>
                <TableCell>{calendar.thuHours}h</TableCell>
                <TableCell>{calendar.friHours}h</TableCell>
                <TableCell>{calendar.satHours}h</TableCell>
                <TableCell>{calendar.sunHours}h</TableCell>
                <TableCell>
                  <Badge variant={calendar.isActive ? "default" : "secondary"}>
                    {calendar.isActive ? "Aktiv" : "Inaktiv"}
                  </Badge>
                </TableCell>
                <TableCell>
                  <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                      <Button variant="ghost" className="h-8 w-8 p-0">
                        <span className="sr-only">Menü öffnen</span>
                        <MoreHorizontal className="h-4 w-4" />
                      </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                      <DropdownMenuItem onClick={() => openEditDialog(calendar)}>
                        <Edit className="mr-2 h-4 w-4" />
                        Bearbeiten
                      </DropdownMenuItem>
                      <DropdownMenuItem onClick={() => openAssignDialog(calendar)}>
                        <UserPlus className="mr-2 h-4 w-4" />
                        Benutzer zuweisen
                      </DropdownMenuItem>
                      <DropdownMenuSeparator />
                      <DropdownMenuItem
                        className="text-destructive"
                        onClick={() => openDeleteDialog(calendar)}
                        disabled={deactivateMutation.isPending}
                      >
                        <Trash2 className="mr-2 h-4 w-4" />
                        Deaktivieren
                      </DropdownMenuItem>
                    </DropdownMenuContent>
                  </DropdownMenu>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>

      <AlertDialog open={deleteDialogOpen} onOpenChange={setDeleteDialogOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Arbeitszeitmodell deaktivieren</AlertDialogTitle>
            <AlertDialogDescription>
              Sind Sie sicher, dass Sie das Arbeitszeitmodell &quot;{calendarToDelete?.name}&quot; deaktivieren möchten?
              Bestehende Zuweisungen bleiben erhalten, aber das Modell kann nicht mehr neu zugewiesen werden.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Abbrechen</AlertDialogCancel>
            <AlertDialogAction
              onClick={() => calendarToDelete && handleDeactivate(calendarToDelete)}
              className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
              disabled={deactivateMutation.isPending}
            >
              {deactivateMutation.isPending ? (
                <>
                  <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                  Wird deaktiviert...
                </>
              ) : (
                "Deaktivieren"
              )}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      {calendarToAssign && (
        <AssignUserDialog
          calendar={calendarToAssign}
          open={assignDialogOpen}
          onOpenChange={setAssignDialogOpen}
        />
      )}

      {calendarToEdit && (
        <EditCalendarDialog
          calendar={calendarToEdit}
          open={editDialogOpen}
          onOpenChange={(open) => {
            setEditDialogOpen(open);
            if (!open) {
              setCalendarToEdit(null);
            }
          }}
        />
      )}
    </>
  );
}
