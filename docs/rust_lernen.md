# 🦀 Rust Backend – Lernnotizen & Merksätze (learning.md)

Dieses Dokument enthält ausschließlich Lerninhalte, Merksätze und mentale Modelle.
Es ist unabhängig vom konkreten Projekt.

---

## 1. Architektur-Grundlagen

### Config vs Context vs Service
- **Config**: reine Daten (ENV, Strings, URLs, Secrets)
- **Context**: initialisierte Infrastruktur (z. B. DB-Pool, HTTP-Client)
- **Service**: Logik und externe Integrationen (Jira, Supabase)
- **Repo**: Datenbankzugriffe (SQLx)

**Merksatz:**  
Config ist der Bauplan.  
Context ist das gebaute Haus.  
Services wohnen darin.

### Layer (Domain → Application → Infrastructure → Presentation)
- **Domain**: Fachobjekte, Regeln, keine IO (keine DB/HTTP-Typen).
- **Application**: Use-Cases, orchestriert über Ports (Traits). Kennt Domain, aber keine konkreten Adapter.
- **Infrastructure**: Implementiert Ports (DB, HTTP, Files), liest Config, baut Clients/Pool.
- **Presentation**: API/CLI, ruft nur Application auf.

**Merksatz:**  
Domain kennt niemanden.  
Application kennt nur Schnittstellen.  
Infrastructure kennt alles (weil Adapter).  
Presentation redet nur mit Application.

### Ports & Adapter (Dependency Inversion)
- Ports = Traits in der Application-Schicht (z. B. `UserRepository`, `JiraGateway`).
- Adapter = Implementierungen in Infrastructure (z. B. SQLx-Repo, Reqwest-Client).
- Services nehmen Ports als generische Typen, nicht als konkrete Adapter.

**Merksatz:**  
Wir testen gegen Ports, nicht gegen Postgres.

---

## 2. SQLx & Datenbank

### Warum PgPool statt PgConnection
- `PgPool` ist:
  - thread-safe
  - clonbar (intern Arc)
  - für Web & CLI geeignet
- Einzelverbindungen (`PgConnection`) sind nur für Sonderfälle sinnvoll

**Merksatz:**  
Im Backend: Pool immer, Connection fast nie.

---

### DB-Verbindung (Best Practice)
- `PgPoolOptions::new()` statt `PgPool::connect`
- Verbindungslimits explizit setzen
- `acquire_timeout` verhindert Hänger
- SSL wird über `DATABASE_URL?sslmode=require` erzwungen

**Merksatz:**  
Eine DB-Verbindung ohne Limits ist eine Zeitbombe.

---

## 3. Async & Future

### Was ist ein Future?
- Ein **Future ist ein Wert**
- Beschreibt eine Berechnung, die später ein Ergebnis liefert
- **lazy**: startet erst bei `.await`

**Merksatz:**  
Ein Future ist ein Bauplan.  
`.await` ist der Baustart.

### `.await`
- blockiert **keinen Thread**
- pausiert nur die aktuelle async-Funktion
- Kontrolle geht an den Executor (Tokio)

---

## 4. Assoziierte Typen (`Item = T`, `Output = T`)
Beispiele (Signaturen aus der Doku):
- `Iterator<Item = i32>`
- `Future<Output = Result<T>>`

Wichtig:
- `=` ist **keine Zuweisung**
- sondern eine **Typ-Festlegung** eines *assoziierten Typs*

**Merksatz:**  
`=` in `<…>` heißt: „Dieser assoziierte Typ hat genau diesen Wert.“

---

## 5. Iterator vs IntoIterator

### IntoIterator
- bestimmt **wie** iteriert wird
- `for` verwendet **immer** `IntoIterator`

Beispiel (gedanklich):
- `for x in something { ... }` ruft `IntoIterator::into_iter(something)` auf

### Ownership bei Iteratoren

| Ausdruck | Item-Typ | Bedeutung |
|--------|---------|----------|
| `v.into_iter()` | `T` | Besitz |
| `v.iter()` | `&T` | Borrow |
| `v.iter_mut()` | `&mut T` | exklusiver Borrow |

**Merksatz:**  
Wer besitzt, darf geben.  
Wer leiht, darf nur zeigen.

---

## 6. Warum `&Vec<T>` → `&T` liefert
- `&Vec<T>` ist nur ausgeliehen
- aus einer Referenz darf man **keine Ownership bewegen**
- daher liefert der Iterator `&T`

**Merksatz:**  
Wer nur leiht (`&T`), darf nicht nehmen (`T`).

---

## 7. Lifetimes in Iteratoren
Typ:
- `std::slice::Iter<'a, T>`

Bedeutung:
- `T` = Elementtyp
- `'a` = Lifetime des **Borrows**, nicht des Vectors

Der Iterator liefert:
- `Item = &'a T`

**Merksatz:**  
`T` sagt *was*.  
`'a` sagt *wie lange*.

---

## 8. Zentrale Rust-Wahrheiten
- Ownership wird nie implizit geändert
- Lifetimes beschreiben Borrows, nicht Objekte
- Typen sind Regeln, nicht Deko
- Compilerfehler sind Design-Hinweise

**Master-Merksatz:**  
Rust zwingt dich, Dinge korrekt zu modellieren – nicht sie später zu debuggen.
