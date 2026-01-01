import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import { userApi, workCalendarApi, ApiError } from "./api";
import type {
  CreateUserRequest,
  CreateWorkCalendarRequest,
  AssignCalendarRequest,
} from "./types";

// User hooks
export function useUsers() {
  return useQuery({
    queryKey: ["users"],
    queryFn: userApi.list,
    staleTime: 1000 * 60 * 5, // 5 minutes
  });
}

export function useUser(email: string) {
  return useQuery({
    queryKey: ["users", email],
    queryFn: () => userApi.get(email),
    enabled: !!email,
  });
}

export function useUserAssignments(email: string) {
  return useQuery({
    queryKey: ["users", email, "assignments"],
    queryFn: () => userApi.getWorkCalendarAssignments(email),
    enabled: !!email,
  });
}

// User mutations
export function useCreateUser() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ email, data }: { email: string; data: CreateUserRequest }) =>
      userApi.create(email, data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["users"] });
      toast.success("Benutzer erfolgreich hinzugefügt");
    },
    onError: (error) => {
      toast.error(`Fehler beim Hinzufügen: ${error instanceof Error ? error.message : "Unbekannter Fehler"}`);
    },
  });
}

export function useDeleteUser() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (email: string) => userApi.delete(email),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["users"] });
      toast.success("Benutzer erfolgreich gelöscht");
    },
    onError: (error) => {
      toast.error(`Fehler beim Löschen: ${error instanceof Error ? error.message : "Unbekannter Fehler"}`);
    },
  });
}

export function useSyncUser() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (email: string) => userApi.sync(email),
    onSuccess: (_, email) => {
      queryClient.invalidateQueries({ queryKey: ["users"] });
      queryClient.invalidateQueries({ queryKey: ["users", email] });
      toast.success(`Jira-Sync für ${email} erfolgreich`);
    },
    onError: (error) => {
      toast.error(`Fehler bei Jira-Sync: ${error instanceof Error ? error.message : "Unbekannter Fehler"}`);
    },
  });
}

export function useAssignWorkCalendar() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ email, data }: { email: string; data: AssignCalendarRequest }) =>
      userApi.assignWorkCalendar(email, data),
    onSuccess: (_, { email }) => {
      queryClient.invalidateQueries({ queryKey: ["users", email, "assignments"] });
      queryClient.invalidateQueries({ queryKey: ["users"] });
      toast.success(`Arbeitszeitmodell erfolgreich zugewiesen`);
    },
    onError: (error) => {
      toast.error(`Fehler bei der Zuweisung: ${error instanceof Error ? error.message : "Unbekannter Fehler"}`);
    },
  });
}

// WorkCalendar hooks
export function useWorkCalendars() {
  return useQuery({
    queryKey: ["work-calendars"],
    queryFn: workCalendarApi.list,
    staleTime: 1000 * 60 * 5, // 5 minutes
    retry: (failureCount, error) => {
      // Don't retry on 5xx errors (server errors)
      if (error instanceof ApiError) {
        if (error.status >= 500) {
          return false;
        }
      }
      // Retry up to 2 times for other errors
      return failureCount < 2;
    },
  });
}

export function useWorkCalendar(id: string) {
  return useQuery({
    queryKey: ["work-calendars", id],
    queryFn: () => workCalendarApi.get(id),
    enabled: !!id,
  });
}

// WorkCalendar mutations
export function useCreateWorkCalendar() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: CreateWorkCalendarRequest) => workCalendarApi.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["work-calendars"] });
      toast.success("Arbeitszeitmodell erfolgreich erstellt");
    },
    onError: (error) => {
      toast.error(`Fehler beim Erstellen: ${error instanceof Error ? error.message : "Unbekannter Fehler"}`);
    },
  });
}

export function useUpdateWorkCalendar() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: Partial<CreateWorkCalendarRequest> }) =>
      workCalendarApi.update(id, data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["work-calendars"] });
      toast.success("Arbeitszeitmodell erfolgreich aktualisiert");
    },
    onError: (error) => {
      toast.error(`Fehler beim Aktualisieren: ${error instanceof Error ? error.message : "Unbekannter Fehler"}`);
    },
  });
}

export function useDeactivateWorkCalendar() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => workCalendarApi.deactivate(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["work-calendars"] });
      toast.success("Arbeitszeitmodell erfolgreich deaktiviert");
    },
    onError: (error) => {
      toast.error(`Fehler beim Deaktivieren: ${error instanceof Error ? error.message : "Unbekannter Fehler"}`);
    },
  });
}
