# Projektaufbau – Jira PPM (Rust)

Dieses Dokument beschreibt die aktuelle Struktur des Projekts und wie die Bausteine zusammenspielen. Es dient als Überblick für neue Entities und für die Arbeit am User-Flow.

## Schichten
- `domain/`: reine Fachlogik und Typen, keine IO. Beispiel: `domain::user` (Abteilung, UserRole, JiraUser).
- `application/`: Use-Cases/Services, orchestriert Infrastruktur über Ports (Traits). Beispiel: `application::user_service`.
- `infrastructure/`: Adapter zu DB, Jira und Config. Beispiel: `infrastructure::db::user_repository`, `infrastructure::jira::client`, `infrastructure::config`.
- `presentation/`: Ein- und Ausgabeschicht (z. B. HTTP-Routen). Aktuell ein Platzhalter.
- `main.rs`: Bootstrapping/Wiring (Config laden, Pools/Clients bauen, Services instanziieren).

Merksatz: Domain kennt niemanden. Application kennt nur Ports (Traits). Infrastruktur kennt alles, weil sie die Ports implementiert. Presentation ruft nur Application-Services auf.

## Module im Detail
- `src/domain/user.rs`
  - Enums: `Abteilung`, `UserRole`
  - Struct: `JiraUser` (Domain-Modell, keine SQLx/HTTP-Abhängigkeit)
  - Hilfs-APIs: `new`, `deactivate`
- `src/application/user_service.rs`
  - Ports: `UserRepository`, `JiraGateway` (Traits, async)
  - Use-Cases:
    - `create_user(email, department, role)` → legt Domain-User an
    - `delete_user(email)` → löscht über Repo
    - `sync_user_with_jira(email)` → lädt Domain-User, holt Jira-Account, mapt Daten zurück, markiert `jira_sync = true`
  - Test: InMemory-Repo + Fake-Jira prüfen Sync-Pfad
- `src/infrastructure/config.rs`
  - `Config` lädt ENV (Supabase + Jira)
- `src/infrastructure/db/user_repository.rs`
  - `create_pool(database_url)` → PgPool
  - `SqlxUserRepository` implementiert `UserRepository` mit SQLx-Queries (`users`-Tabelle)
- `src/infrastructure/jira/dto.rs`
  - `JiraUserDto` für API-Response
- `src/infrastructure/jira/client.rs`
  - `JiraClient` (reqwest) implementiert `JiraGateway` (`fetch_account(email)` → `JiraAccount`)
- `src/presentation/http.rs`
  - Platzhalter für spätere Routen/Handler
- `src/main.rs`
  - Lädt `Config`, baut Pool, Repo, JiraClient, UserService
  - Beispielhaft: `create_user("test@example.com", "it", "user")`

## Datenfluss – Beispiel: User mit Jira syncen
1) Presentation ruft `UserService::sync_user_with_jira(email)` auf.
2) Service fragt über `UserRepository` den Domain-User aus der DB.
3) Service ruft über `JiraGateway` das Jira-API und erhält `JiraAccount` (DTO).
4) Service mapt DTO → Domain (`display_name`, `jira_user_id`, `jira_status`, `jira_sync = true`).
5) Service schreibt das Domain-Objekt über `UserRepository::update` zurück in die DB.

## Neue Entities hinzufügen
1) Domain: `domain/<entity>.rs` mit Typen und Regeln.
2) Ports: In `application/<entity>_service.rs` Traits für Repo/Gateway definieren.
3) Service: Use-Cases implementieren (nur Traits nutzen).
4) Infrastruktur: Adapter implementieren (SQLx, HTTP) und im `main.rs` verdrahten.
5) Presentation: Routen/CLI anlegen, die Services aufrufen.

## Tests
- Domain-Tests direkt im Domain-Modul.
- Application-Tests mit Fakes/InMemory-Implementierungen der Ports.
- Infrastruktur-Tests (DB-Queries, HTTP-Client) als Integrationstests oder modulnah mit Test-DB/HTTP-Mock.
- End-to-End später in `tests/` mit laufender API.

## Quickstart – Einstiegspunkte
- Typen nachschlagen: `domain/user.rs`
- Use-Case-Logik: `application/user_service.rs`
- DB-Zugriffe: `infrastructure/db/user_repository.rs`
- Jira-Aufrufe: `infrastructure/jira/client.rs`
- Bootstrapping: `src/main.rs`
