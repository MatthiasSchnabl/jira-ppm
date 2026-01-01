import type {
  User,
  CreateUserRequest,
  WorkCalendar,
  CreateWorkCalendarRequest,
  WorkCalendarAssignment,
  AssignCalendarRequest
} from './types';

const API_BASE = process.env.NEXT_PUBLIC_API_URL || "http://localhost:3000";

// API Error class for better error handling
export class ApiError extends Error {
  constructor(
    public status: number,
    public statusText: string,
    public message: string,
    public details?: unknown
  ) {
    super(message);
    this.name = "ApiError";
  }
}

// Generic API helper functions
async function apiRequest<T>(url: string, options?: RequestInit): Promise<T> {
  try {
    const response = await fetch(url, options);

    if (!response.ok) {
      let errorMessage = `API Error: ${response.status} ${response.statusText}`;
      let errorDetails: unknown = undefined;

      // Try to parse error response body
      try {
        const contentType = response.headers.get("content-type");
        if (contentType?.includes("application/json")) {
          const errorData = await response.json();
          errorMessage = errorData.message || errorData.error || errorMessage;
          errorDetails = errorData;
        } else {
          const text = await response.text();
          if (text) {
            errorMessage = text;
          }
        }
      } catch {
        // Ignore parsing errors
      }

      throw new ApiError(response.status, response.statusText, errorMessage, errorDetails);
    }

    // Handle empty responses
    const contentType = response.headers.get("content-type");
    if (contentType?.includes("application/json")) {
      const text = await response.text();
      if (!text || text.trim() === "") {
        return undefined as T;
      }
      return JSON.parse(text) as T;
    }

    // For non-JSON responses, return empty or handle accordingly
    const text = await response.text();
    return (text || undefined) as T;
  } catch (error) {
    if (error instanceof ApiError) {
      throw error;
    }
    if (error instanceof Error) {
      throw new ApiError(0, "NetworkError", `Netzwerkfehler: ${error.message}`, error);
    }
    throw new ApiError(0, "UnknownError", "Unbekannter Fehler", error);
  }
}

// User API
export const userApi = {
  list: (): Promise<User[]> =>
    apiRequest(`${API_BASE}/users`),

  get: (email: string): Promise<User> =>
    apiRequest(`${API_BASE}/user/${encodeURIComponent(email)}`),

  create: (email: string, data: CreateUserRequest): Promise<User> =>
    apiRequest(`${API_BASE}/user/${encodeURIComponent(email)}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(data)
    }),

  delete: (email: string): Promise<void> =>
    apiRequest(`${API_BASE}/user/${encodeURIComponent(email)}`, {
      method: "DELETE"
    }),

  sync: (email: string): Promise<User> =>
    apiRequest(`${API_BASE}/user/${encodeURIComponent(email)}/sync`, {
      method: "POST"
    }),

  getWorkCalendarAssignments: (email: string): Promise<WorkCalendarAssignment[]> =>
    apiRequest(`${API_BASE}/users/${encodeURIComponent(email)}/work-calendar`),

  assignWorkCalendar: (email: string, data: AssignCalendarRequest): Promise<WorkCalendarAssignment> =>
    apiRequest(`${API_BASE}/users/${encodeURIComponent(email)}/work-calendar`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(data)
    })
};

// WorkCalendar API
export const workCalendarApi = {
  list: (): Promise<WorkCalendar[]> =>
    apiRequest(`${API_BASE}/work-calendars`),

  get: (id: string): Promise<WorkCalendar> =>
    apiRequest(`${API_BASE}/work-calendars/${id}`),

  create: (data: CreateWorkCalendarRequest): Promise<WorkCalendar> =>
    apiRequest(`${API_BASE}/work-calendars`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(data)
    }),

  update: (id: string, data: Partial<CreateWorkCalendarRequest>): Promise<WorkCalendar> =>
    apiRequest(`${API_BASE}/work-calendars/${id}`, {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(data)
    }),

  deactivate: (id: string): Promise<void> =>
    apiRequest(`${API_BASE}/work-calendars/${id}`, {
      method: "DELETE"
    })
};
