# 🦀 Rust Backend – Projekt-Dokumentation (project.md)

Diese Datei beschreibt die Architektur, Struktur und Designentscheidungen
des Rust-Backend-Projekts.

---

## 1. Überblick
Das Projekt ist ein Rust-Backend mit:
- PostgreSQL (Supabase) über **SQLx**
- externen APIs (z. B. Jira) über **reqwest**
- klarer Trennung zwischen Konfiguration, Infrastruktur und Logik

---

## 2. Architektur

### Schichten
- **Config**: ENV → strukturierte Konfiguration (nur Daten)
- **Context**: initialisierte Infrastruktur (DB-Pool, HTTP-Client)
- **Services**: externe Systeme & Integrationslogik (Jira, Supabase/weitere)
- **Repos**: SQLx-Datenbankzugriffe (Queries, Mapping auf Domain-Typen)

---

## 3. Projektstruktur (geplant)
- `src/main.rs` – Wiring: Config laden, Context bauen, Server/CLI starten
- `src/config.rs` – `Config::from_env()`
- `src/context.rs` – `AppContext::new(&Config)` (initialisiert DB/HTTP)
- `src/db.rs` – DB-Setup (Pool)
- `src/services/*` – Integrationen (Jira etc.)
- `src/repos/*` – DB-Zugriffe (SQLx)
- `src/models/*` – Domain/DTO-Typen

---

## 4. Konfiguration

### Config (Baum)
- `Config { supabase: SupabaseConfig, jira: JiraConfig }`

Empfohlene Inhalte:
- `SupabaseConfig { database_url, supabase_url, service_role_key }`
- `JiraConfig { jira_base_url, jira_email, jira_api_token }`

### ENV (Beispiel)
- `DATABASE_URL=postgresql://... ?sslmode=require`
- `SUPABASE_URL=...`
- `SUPABASE_SERVICE_ROLE_KEY=...`
- `JIRA_BASE_URL=...`
- `JIRA_EMAIL=...`
- `JIRA_API_TOKEN=...`

Hinweis: Secrets nicht leichtfertig loggen (Debug/Tracing).

---

## 5. Datenbank (SQLx)

### Pool-Setup (Best Practice)
- Pool wird einmal gebaut und geteilt
- Limits/Timeouts gesetzt
- SSL erzwungen via `sslmode=require`

(DB-Connect-Helper existiert in `db.rs` und nimmt `&str` Database-URL.)

---

## 6. AppContext

### Aufgabe
- hält initialisierte Infrastruktur
- ist clonbar (Handles sind intern shared)
- wird an Services & Repos weitergereicht

### Inhalt (geplant)
- `db: sqlx::PgPool`
- `http: reqwest::Client`

---

## 7. Services
- kapseln externe Systeme
- Auth wird im Service eingeschlossen (z. B. Jira Basic Auth: Email + Token)
- Services greifen nicht direkt auf ENV zu (bekommen Config/Context)

---

## 8. Repositories
- enthalten alle SQLx-Queries
- geben Domain-Typen zurück
- keine HTTP-/Integrationslogik

---

## 9. Async & Concurrency
- Tokio als Runtime
- `.await` blockiert keine Threads
- `PgPool` und `reqwest::Client` sind thread-safe und günstig clonbar

---

## 10. Design-Prinzipien
- Newtypes statt primitive `String` für Domain-IDs (später)
- `Option`/`Result` als Modell
- keine God-Objects
- klare Modulgrenzen

---

## 11. Nächste Schritte
1) SQLx Migration einrichten  
2) Erste Tabelle (z. B. `users`)  
3) Domain-Typen (`UserId`, `Email`)  
4) Repo (`UserRepo`) mit `find_by_email`, `insert`  
5) Context in Web/CLI einbinden  
6) Jira ↔ DB Integration

