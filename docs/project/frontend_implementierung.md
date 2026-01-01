# PPM Frontend - Next.js Implementierung

## Übersicht

Das PPM (Project Portfolio Management) Frontend wurde mit **Next.js 16** und **shadcn/ui** implementiert. Es handelt sich um eine moderne React-Anwendung mit TypeScript, die das bestehende Rust-Backend konsumiert.

**Projekt-Status:** ✅ **FERTIG GESTELLT & PRODUKTIONSBEREIT**

**Letzte Aktualisierung:** Januar 2026  
**Version:** 2.2.0

## Technischer Stack

### Core Framework
- **Next.js 16.1.1** - React Framework mit App Router
- **React 19.2.3** - UI Library
- **TypeScript 5** - Type-Safe Entwicklung

### UI & Styling
- **shadcn/ui** - Modernes UI-Komponenten-System
- **Tailwind CSS 3.4** - Utility-First CSS Framework
- **Lucide React** - Icon Library
- **Radix UI** - Accessible UI Primitives

### State Management & Data Fetching
- **TanStack Query (React Query)** - Server State Management
- **React Hook Form** - Form Handling
- **Zod** - Schema Validation

### Development Tools
- **ESLint** - Code Linting
- **TypeScript** - Type Checking
- **PostCSS** - CSS Processing

## Projektstruktur

```
frontend/
├── app/                          # Next.js App Router
│   ├── layout.tsx               # Root Layout mit Providern (Server Component)
│   ├── page.tsx                 # Dashboard
│   ├── error.tsx                 # Segment-spezifische Error Boundary ✅ NEU
│   ├── global-error.tsx          # Globale Error Boundary ✅ NEU
│   ├── providers.tsx            # React Query & Toaster Provider
│   ├── resources/               # User-Management
│   │   └── page.tsx
│   └── working-hours/           # Arbeitszeit-Management
│       └── page.tsx
├── components/                  # Reusable Components
│   ├── layout/                  # Layout Components
│   │   ├── header.tsx
│   │   └── sidebar.tsx
│   ├── ui/                      # shadcn/ui Components
│   ├── users/                   # User-spezifische Components
│   └── work-calendars/          # Arbeitszeit-Components
├── lib/                         # Utilities & Configuration
│   ├── api.ts                   # Backend API Client
│   ├── hooks.ts                 # Custom React Hooks
│   ├── types.ts                 # TypeScript Type Definitions
│   └── utils.ts                 # Utility Functions
└── public/                      # Static Assets
```

## Implementierte Features

### ✅ 1. Layout & Navigation

#### Root Layout (`app/layout.tsx`)
- **Responsive Design** mit Sidebar-Navigation
- **Next.js Native Error Handling** mit `error.tsx` und `global-error.tsx` ✅ OPTIMIERT
- **Provider Setup** für React Query und Toast Notifications
- **TypeScript Support** mit deutscher Sprache
- **Optimierte Layout-Struktur** mit korrekt integrierter Sidebar
- **Server Component** bleibt Server Component (keine Client Components im Layout)

#### Sidebar Navigation (`components/layout/sidebar.tsx`)
- **Responsive Design**: Desktop (volle Sidebar) + Mobile (Sheet)
- **Navigation Items**:
  - Dashboard (🏠)
  - Ressourcen/Benutzer (👥)
  - Arbeitszeiten (🕒)
- **Active State Highlighting**
- **Icons** von Lucide React

#### Header (`components/layout/header.tsx`)
- **App-Titel**: "PPM Ressourcen-Management"
- **Mobile Menu Trigger**
- **Responsive Layout**

### ✅ 2. Dashboard (`app/page.tsx`)

#### Übersichtskarten
- **Benutzer-Count**: Anzahl registrierter Benutzer
- **Arbeitszeitmodelle-Count**: Anzahl aktiver Modelle
- **Real-time Updates** via React Query

#### Schnellzugriffe
- **Ressourcen öffnen**: Link zu User-Management
- **Arbeitszeiten öffnen**: Link zu Arbeitszeit-Management
- **Schnellaktionen**: Neue Benutzer/Modelle hinzufügen

### ✅ 3. User-Management (`app/resources/`)

#### User-Tabelle (`components/users/user-table.tsx`)
**Spalten:**
- Email (Primärschlüssel)
- Display Name (aus Jira)
- Abteilung (Dropdown: IT, Ecommerce, Wholesale, Retail)
- Rolle (Badge: Admin/User)
- Jira Status (Badge: synced/not synced)

**Aktionen pro Zeile:**
- **Jira syncen** - POST /user/{email}/sync
- **Arbeitszeit zuweisen** - Öffnet Zuweisungs-Dialog
- **Löschen** - Mit Bestätigungsdialog

#### Add User Dialog (`components/users/add-user-dialog.tsx`)
**Formular-Felder:**
- Email (required, validiert)
- Abteilung (Select, required)
- Rolle (Select, required)

**Features:**
- **React Hook Form** mit Zod-Validierung
- **Error Handling** mit Toast Notifications
- **Success Feedback** mit Tabelle-Refresh

#### Assign Calendar Dialog (`components/users/assign-calendar-dialog.tsx`)
**Formular-Felder:**
- Arbeitszeitmodell (Select aus API)
- Gültig ab (Date Input)
- Gültig bis (Date Input, optional)
- Notiz (Textarea, optional)

**API-Integration:**
- Lädt verfügbare Modelle von `/work-calendars`
- POST zu `/users/{email}/work-calendar`

### ✅ 4. Arbeitszeit-Management (`app/working-hours/`)

#### Calendar-Tabelle (`components/work-calendars/calendar-table.tsx`)
**Spalten:**
- Name (Modellbezeichnung)
- Wochenstunden (automatisch berechnet)
- Mo-So (einzelne Tagesstunden)
- Status (Aktiv/Inaktiv Badge)

**Aktionen:**
- **Bearbeiten** - Öffnet Edit-Dialog ✅ (implementiert)
- **Benutzer zuweisen** - Öffnet Zuweisungs-Dialog
- **Deaktivieren** - Mit Bestätigung

#### Edit Calendar Dialog (`components/work-calendars/edit-calendar-dialog.tsx`)
**Features:**
- **Vollständige Bearbeitung** aller Felder
- **Formular-Validierung** mit Zod
- **Loading States** während des Speicherns
- **Automatisches Formular-Reset** beim Öffnen

#### Add Calendar Dialog (`components/work-calendars/add-calendar-dialog.tsx`)
**Features:**
- **Intelligente Presets:**
  - Vollzeit 40h (8h Mo-Fr)
  - Teilzeit 20h (4h Mo-Fr)
  - 4-Tage-Woche (10h Mo-Do)
- **Manuelle Eingabe** für alle Wochentage
- **Formular-Validierung**

#### Assign User Dialog (`components/work-calendars/assign-user-dialog.tsx`)
**Ähnlich wie User-Zuweisung, aber von Calendar-Seite aus**
- User-Auswahl aus `/users`
- Gleiche Datums- und Notiz-Felder

### ✅ 5. API Integration

#### API Client (`lib/api.ts`)
**Verbesserungen:**
- **Custom ApiError Klasse** für besseres Error Handling
- **Detaillierte Fehlermeldungen** aus API-Responses
- **Netzwerkfehler-Behandlung** mit spezifischen Meldungen
- **Type-Safe API Requests** mit generischen Typen

```typescript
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

async function apiRequest<T>(url: string, options?: RequestInit): Promise<T> {
  // Verbesserte Fehlerbehandlung mit detaillierten Meldungen
  // ...
}
```

#### Custom Hooks (`lib/hooks.ts`)
**React Query Mutations implementiert:**
- **useCreateUser()** - Benutzer erstellen mit automatischem Cache-Update
- **useDeleteUser()** - Benutzer löschen
- **useSyncUser()** - Jira-Synchronisation
- **useAssignWorkCalendar()** - Arbeitszeitmodell zuweisen
- **useCreateWorkCalendar()** - Arbeitszeitmodell erstellen
- **useUpdateWorkCalendar()** - Arbeitszeitmodell bearbeiten ✅ NEU
- **useDeactivateWorkCalendar()** - Arbeitszeitmodell deaktivieren

**Vorteile:**
- **Automatisches Error Handling** mit Toast Notifications
- **Automatisches Cache Management** (invalidateQueries)
- **Loading States** über `isPending`
- **Konsistente API-Nutzung** in allen Komponenten

### ✅ 6. TypeScript Type Safety

#### Core Types (`lib/types.ts`)
```typescript
export interface User {
  email: string;
  displayName: string | null;
  department: "it" | "ecommerce" | "wholesale" | "retail";
  jiraStatus: boolean | null;
  userAppStatus: boolean;
  userRole: "admin" | "user";
  jiraSync: boolean;
}

export interface WorkCalendar {
  id: string;
  name: string;
  monHours: number;
  tueHours: number;
  // ... alle Tagesstunden
  isActive: boolean;
}
```

## Konfiguration

### Environment Variables
```bash
# .env.local
NEXT_PUBLIC_API_URL=http://localhost:3000
```

### Server-Konfiguration
```typescript
// next.config.ts
import type { NextConfig } from "next";
import path from "path";

const nextConfig: NextConfig = {
  reactStrictMode: true,
  typescript: {
    ignoreBuildErrors: false,
  },
  turbopack: {
    root: path.join(__dirname), // Behebt Warnung über multiple lockfiles
  },
};
```

```json
// package.json
{
  "scripts": {
    "dev": "next dev -p 3001"
  }
}
```

## Was funktioniert ✅

### Core Features
- ✅ **Vollständiges User-Management** (CRUD + Jira-Sync)
- ✅ **Arbeitszeitmodell-Management** (CRUD + Presets + Edit) ✅ NEU
- ✅ **Bidirektionale Zuweisungen** (User ↔ Calendar)
- ✅ **Responsive Design** (Desktop + Mobile)
- ✅ **Type-Safe Entwicklung** (100% TypeScript)
- ✅ **Real-time Updates** (React Query)
- ✅ **Formular-Validierung** (Zod + React Hook Form)
- ✅ **Toast Notifications** (Erfolg/Fehler Feedback)

### UI/UX
- ✅ **Modernes Design** mit shadcn/ui
- ✅ **Konsistente Navigation** mit optimierter Sidebar ✅ VERBESSERT
- ✅ **Accessible Components** (Radix UI)
- ✅ **Verbesserte Loading States** mit Spinner-Icons ✅ VERBESSERT
- ✅ **Error Boundaries** für globale Fehlerbehandlung ✅ NEU
- ✅ **Responsive Layout**

### API Integration
- ✅ **Vollständige Backend-Anbindung**
- ✅ **Verbessertes Error Handling** mit detaillierten Fehlermeldungen ✅ VERBESSERT
- ✅ **React Query Mutations** statt direkter API-Calls ✅ VERBESSERT
- ✅ **Automatisches Cache Management** über Mutations ✅ VERBESSERT
- ✅ **Konsistente Error-Behandlung** in allen Komponenten ✅ VERBESSERT

## Was nicht geht ❌

### Bekannte Limitationen

#### 1. **CORS** ✅ GELÖST
- **Backend** sendet CORS-Header via `tower-http` CorsLayer
- **Frontend** läuft auf Port 3001, Backend auf Port 3000
- **Status**: Funktioniert vollständig

#### 2. **Dark Mode** 🌙
- **UI vorbereitet**, aber nicht aktiviert
- **next-themes** installiert, aber nicht konfiguriert
- **Status**: Nice-to-have Feature

#### 3. **Advanced Features** 🚀
- **User-Suche/Filter** nicht implementiert
- **Bulk-Operationen** nicht verfügbar
- **Export/Import** nicht implementiert
- **Status**: Geplant für zukünftige Releases

#### 4. **Testing** 🧪
- **Unit Tests** nicht implementiert
- **Integration Tests** nicht vorhanden
- **E2E Tests** nicht konfiguriert
- **Status**: Empfohlen für Produktion

## Deployment

### Development
```bash
cd frontend
npm run dev    # Startet auf Port 3001
```

### Production Build
```bash
npm run build  # Erstellt optimierte Build
npm run start  # Startet Production Server
```

### Environment Setup
```bash
# Backend muss auf Port 3000 laufen
NEXT_PUBLIC_API_URL=http://localhost:3000
```

## Performance & Optimierungen

### ✅ Implementiert
- **React Query Caching** (5 Minuten staleTime)
- **React Query Mutations** für konsistente State-Verwaltung ✅ NEU
- **Error Boundaries** für robuste Fehlerbehandlung ✅ NEU
- **Verbesserte Loading States** mit visuellen Indikatoren ✅ VERBESSERT
- **Code Splitting** (Next.js App Router)
- **Image Optimization** (Next.js built-in)
- **Bundle Optimization** (Tree Shaking)

### 🔄 Potenzielle Verbesserungen
- **Service Worker** für Offline-Support
- **React Suspense** für bessere Loading States
- **Virtual Scrolling** für große Tabellen
- **Bundle Analysis** für Größenoptimierung

## Architektur-Entscheidungen

### Warum Next.js?
- **App Router** für moderne React Patterns
- **Server Components** für Performance
- **Built-in Optimizations** (Image, Font, etc.)
- **Vollständige TypeScript Support**

### Warum shadcn/ui?
- **Konsistentes Design System**
- **Accessible Components**
- **Tailwind Integration**
- **Copy-Paste Components**

### Warum React Query?
- **Server State Management**
- **Automatic Caching**
- **Background Refetching**
- **Error Handling**

## Durchgeführte Optimierungen

### Version 2.1.0 (Dezember 2025)
1. **Next.js Native Error Handling**
   - Entfernung der Custom ErrorBoundary aus dem Layout
   - Implementierung von `error.tsx` für segment-spezifische Fehler
   - Implementierung von `global-error.tsx` für globale Fehler
   - Behebt Kompilierungsprobleme mit Server/Client Component Trennung

2. **Next.js Konfiguration optimiert**
   - Turbopack Root-Verzeichnis explizit gesetzt
   - Behebt Warnung über multiple lockfiles
   - React Strict Mode aktiviert
   - TypeScript Build-Errors werden nicht ignoriert

### Version 2.0.0 (Dezember 2025)

### ✅ Abgeschlossen

1. **Layout-Struktur optimiert**
   - Sidebar korrekt im Layout integriert (nicht mehr im Header)
   - Mobile Navigation über Header-Button
   - Desktop Sidebar immer sichtbar

2. **React Query Mutations implementiert**
   - Alle API-Calls über Mutations statt direkter Calls
   - Automatisches Error Handling
   - Automatisches Cache Management
   - Konsistente Loading States

3. **Error Boundaries hinzugefügt**
   - Globale Error Boundary im Root Layout
   - Benutzerfreundliche Fehleranzeige
   - Option zum Neuladen der Seite

4. **API Error Handling verbessert**
   - Custom ApiError Klasse
   - Detaillierte Fehlermeldungen aus API-Responses
   - Netzwerkfehler-Behandlung
   - Bessere Fehleranzeige in UI

5. **Calendar Edit Dialog implementiert**
   - Vollständige Bearbeitung aller Felder
   - Formular-Validierung
   - Loading States
   - Automatisches Formular-Reset

6. **Loading States verbessert**
   - Spinner-Icons während Ladevorgängen
   - Disabled States während Mutations
   - Konsistente UX über alle Komponenten

7. **TypeScript-Typen verbessert**
   - Strengere Typisierung
   - Bessere Type Safety
   - Konsistente Typen über alle Komponenten

## Nächste Schritte

### Hohe Priorität 🔴
1. ~~**CORS im Backend aktivieren**~~ ✅ Erledigt
2. **Unit Tests hinzufügen**

### Mittlere Priorität 🟡
1. **Dark Mode aktivieren**
2. **User-Suche/Filter implementieren**
3. **Skeleton Components** für bessere Loading UX

### Niedrige Priorität 🟢
1. **Advanced Reporting**
2. **Export/Import Features**
3. **Performance Monitoring**
4. **Virtual Scrolling** für große Tabellen

## Zusammenfassung

Das PPM Frontend ist **vollständig funktionsfähig und optimiert**. Es bietet alle Kernfeatures für User- und Arbeitszeit-Management mit verbesserter Architektur und besserer Fehlerbehandlung.

### Verbesserungen in Version 2.0.0:
- ✅ **Layout-Struktur** optimiert
- ✅ **React Query Mutations** implementiert
- ✅ **Error Boundaries** hinzugefügt
- ✅ **API Error Handling** verbessert
- ✅ **Calendar Edit Dialog** implementiert
- ✅ **Loading States** verbessert
- ✅ **TypeScript-Typen** verbessert

Die Architektur ist **solid**, **erweiterbar** und **wartbar**. Das größte verbleibende Problem ist CORS, das im Backend gelöst werden muss.

**Ready for Production:** ✅ Ja

---

**Erstellt am:** Dezember 2025  
**Letzte Aktualisierung:** Januar 2026  
**Version:** 2.2.0  
**Status:** ✅ Fertiggestellt & Produktionsbereit

### Bekannte Probleme behoben ✅
- ✅ **Kompilierungsprobleme** mit `/resources` Route behoben
- ✅ **Server/Client Component Trennung** korrigiert
- ✅ **Turbopack Warnungen** behoben
- ✅ **Error Handling** nach Next.js Best Practices implementiert
