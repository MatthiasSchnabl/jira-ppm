// User Types (basierend auf Backend UserResponse)
export interface User {
  email: string;
  displayName: string | null;
  department: "it" | "ecommerce" | "wholesale" | "retail";
  jiraStatus: boolean | null;
  jiraUserId: string | null;
  userAppStatus: boolean;
  userRole: "admin" | "user";
  jiraSync: boolean;
}

export interface CreateUserRequest {
  department: string;
  role: string;
}

// WorkCalendar Types
export interface WorkCalendar {
  id: string;
  name: string;
  monHours: number;
  tueHours: number;
  wedHours: number;
  thuHours: number;
  friHours: number;
  satHours: number;
  sunHours: number;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface CreateWorkCalendarRequest {
  name: string;
  mon_hours: number;
  tue_hours: number;
  wed_hours: number;
  thu_hours: number;
  fri_hours: number;
  sat_hours?: number;
  sun_hours?: number;
}

// Assignment Types
export interface WorkCalendarAssignment {
  id: string;
  userEmail: string;
  workCalendarId: string;
  validFrom: string;
  validTo: string | null;
  note: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface AssignCalendarRequest {
  calendar_id: string;
  valid_from: string;
  valid_to?: string;
  note?: string;
}
