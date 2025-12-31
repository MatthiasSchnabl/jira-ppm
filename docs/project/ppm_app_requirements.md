# PPM-App – Anforderungskonzept (nur Anforderungen, keine Lösungsvorgaben)
**Version:** 1.0 (konsolidiert aus Chatverlauf)  
**Geltungsbereich:** PPM-App (Eigenentwicklung) im Atlassian-Umfeld  
**Sprache:** Deutsch  
**Hinweis:** Dieses Dokument beschreibt bewusst **nur Anforderungen** (Was?) und grenzt **Lösungsvorgaben** (Wie?) weitgehend aus – **mit Ausnahme** des von euch festgelegten Technologie-/Architekturrahmens.

---

## 0. Executive Summary (für Geschäftsleitung & Executive Board)

In einem Multiprojekt-Umfeld mit perspektivisch ca. **20 Projekten** und **20 Personen** ist klassische Detailplanung auf Stundenebene in der Praxis schwer durchsetzbar: der Pflegeaufwand ist hoch, Schätzungen sind unsicher, Prioritäten ändern sich, und operative Realität weicht von Plänen ab. Gleichzeitig besteht ein strategischer Bedarf: **Ressourcen müssen über Projekte hinweg transparent allokiert und regelmäßig gemeinsam mit der Geschäftsleitung / dem Executive Board abgestimmt werden**.

Die **PPM-App** schließt eine Lücke, die die vorhandenen Atlassian-Werkzeuge in eurer gewünschten Ausprägung nicht abdecken: Sie ermöglicht **Commitment-basierte Kapazitäts- und Ressourcenplanung** (z. B. „Person A 30% für 2 Monate“), zeigt **Kapazitätskonflikte** (Überbuchungen, Engpässe), erzeugt eine **Executive-Ansicht** zur Board-Abstimmung und führt operative Projektdaten aus Jira (z. B. Epic-Struktur, Fortschritt, optional Worklogs) mit Allokationsdaten zusammen. Das Ziel ist **Entscheidungsfähigkeit**, nicht Mikromanagement: Planung auf Portfolioebene, rollierend, mit schlanker Datenpflege.

**Kernnutzen:**
- Ein transparenter, monatlich aktualisierter „Single Point of Truth“ für **Ressourcenallokation** über Projekte hinweg
- Frühzeitiges Erkennen von **Kapazitätskonflikten** und Entscheidungsgrundlagen für Reallokation
- Eine **Ampellogik** (Projektstatus) für Management-Entscheidungen (z. B. Weiterführen, priorisieren, stoppen, verschieben)
- Integration in bestehende Tools: **Jira Plans (Advanced Roadmaps)** für operative Steuerung, **Atlassian Projects** für Kommunikation, **Atlassian Goals** (optional) für OKR-Bezug, **Investitionsrechnung (Beta)** als ROI-/NPV-Input zur Priorisierung
- **Projektkosten-Reporting** initial bewusst außerhalb (Excel), um Scope und Change-Komplexität gering zu halten

---

## 1. Ausgangslage & Rahmenbedingungen (aus dem Chat)

### 1.1 Organisationsrealität
- Multiprojektplanung ist erforderlich.
- Stundenbasierte Detailplanung ist schwierig (Overhead, Akzeptanz, Realität vs. Plan).
- Stattdessen wird **grob geplant**: pro Person/pro Projekt/pro Zeitraum als **Prozent-Commitment** (Beispiel: „Person A 30% für 2 Monate auf Projekt A“).
- Regelmäßige Überprüfung der Commitments: **Erfüllungsgrad** und Ableitung von Maßnahmen (z. B. „mehr Zeit nötig“, „falsch eingeschätzt“, „Repriorisierung“).

### 1.2 Dimensionen, die gemeinsam betrachtet werden müssen
Im Chat wurden drei Dimensionen als notwendig identifiziert:

1) **Projektplan (Bedarf):** Wie viel Aufwand ist notwendig?  
2) **Projektsteuerung (Ist & Fortschritt):** Was wurde tatsächlich aufgewendet und wie ist der Fortschritt?  
3) **Kapazitätsauslastung bzw. Planung (Angebot):** Was kann geleistet werden?

Wichtiger Punkt aus dem Chat: Auch wenn nicht „auf Stunden“ geplant wird, braucht man eine **konsistente Mengeneinheit**, um Bedarf, Angebot und Ist vergleichbar zu machen. Prozentwerte sind rechnerisch in **Tage/Monat** (oder abgeleitet in Stunden/Monat) überführbar. Das bedeutet nicht, dass eine Task-Stundenplanung eingeführt wird – aber die **Rechenbasis** muss konsistent sein.

### 1.3 Zielgruppe & Governance
- Die PPM-App soll nicht nur PMO/Projektleitungen bedienen, sondern explizit die **Abstimmung der Ressourcenallokation mit der Geschäftsleitung / dem Executive Board** unterstützen.
- Daraus folgt: Management-gerechte Visualisierungen, Ampelstatus, Konfliktlisten, Entscheidungsoptionen.

---

## 2. Tool-Umfeld & Systemkontext (Spezifikation)

### 2.1 Jira (inkl. Jira Plans / Advanced Roadmaps)
**Zweck:** Operative Projektplanung und Projektsteuerung.  
**Nutzung im Zielbild:**
- Operative Struktur und Arbeitspakete: Epics, Tasks, Subtasks.
- Jira Plans (Advanced Roadmaps) für operative Planung/Steuerung.
- Pro Projekt mehrere Epics für operative Steuerung und Planung.
- Zusätzlich existiert pro Projekt ein **„Summary-Epic“**.

**Warum Summary-Epic?**
- Atlassian Projects kann nur **mit einem Epic** synchronisieren.
- Das Summary-Epic dient als „repräsentatives“ Epic für Kommunikation/Status.

### 2.2 Atlassian Projects (eigenständiges Tool)
**Zweck:** Projektkommunikation.  
**Nutzung im Zielbild:**
- Darstellung von Projektzielen, Risiken, Erkenntnissen, Updates.
- Kommunikations- und Stakeholder-Tool.
- Sync nur mit **einem** Epic → Summary-Epic als Sync-Anker.

### 2.3 Atlassian Goals / Ziele (OKR)
**Zweck:** Erfassung und Tracking von Unternehmenszielen (OKR).  
**Nutzung im Zielbild:**
- Verknüpfung mit Jira-Aufgaben und Atlassian Projects möglich.
- Optionaler Nutzen: Sichtbarkeit „welches Projekt erfüllt welche Ziele“.

### 2.4 Investitionsrechnung (Beta, Eigenentwicklung)
**Zweck:** ROI-/Nettobarwert-Berechnung für Priorisierung/Freigabe.  
**Nutzung im Zielbild:**
- Input in Portfolioentscheidungen (Priorität/Freigabe).
- Besteht bereits als eigenes Tool.

### 2.5 PPM-App (in Entwicklung)
**Zweck:** Ressourcen- und Portfoliomanagement (strategische Steuerung).  
**Leitprinzip:** Commitment-basiert, rollierend, entscheidungsorientiert.

### 2.6 Projektkosten-Reporting
- Initial in **Excel** (bewusste Scope-Entscheidung).
- Später optional integrierbar.

---

## 3. Abgrenzung (Nicht-Ziele / Out of Scope)

Die Abgrenzung ist wesentlich, um Scope-Creep zu verhindern.

Die PPM-App soll **nicht**:
1) Jira ersetzen oder operative Ticketverwaltung übernehmen (Epics/Tasks bleiben führend in Jira).  
2) Eine Task-Stundenplanung erzwingen oder tägliche Zuteilung der Arbeit machen.  
3) Jira Plans (Advanced Roadmaps) ersetzen; die operative Planung bleibt dort.  
4) Vollständige Finanz-/Budgetierung/Fakturierung implementieren; Kostenreporting startet in Excel.  
5) HR-/Zeitwirtschaft ersetzen (Urlaub/Abwesenheit wird nur als Kapazitätsreduktion betrachtet).  
6) OKR-Verwaltung als Master übernehmen (Goals bleiben in Atlassian Goals).  
7) Ein „All-in-one PPM Suite“-Monolith werden; Fokus bleibt auf dem Kernnutzen: Allokation, Kapazität, Portfolioentscheidungen.

---

## 4. Anforderungslevel 1 – Ziele & Nutzen (SMART)

### 4.1 Einordnung der App (High Level)
Die PPM-App ist eine **strategische Steuerungs- und Entscheidungsunterstützungsschicht** über Jira. Sie verbindet:
- operative Struktur/Umsetzung (Jira, Jira Plans)
- Projektkommunikation (Atlassian Projects via Summary-Epic)
- optional Zielbezug (Atlassian Goals)
- wirtschaftliche Bewertung (Investitionsrechnung)
- Portfolio-/Ressourcensteuerung (PPM-App)

### 4.2 Stakeholder und Hauptnutzer
- **PMO/Portfolio-Management:** Planung, Konflikte, Rebalancing-Vorbereitung
- **Projektleitungen:** Bedarf, Fortschritt, Abweichungen, Maßnahmen
- **Geschäftsleitung / Executive Board:** Priorisierung, Allokationsentscheidungen, Eskalationen, Stop/Go
- **Linien-/Teamführung:** Kapazität vs. Linienaufgaben, Verfügbarkeit, Konfliktauflösung

### 4.3 SMART-Ziele (konkret messbar)

#### Ziel Z1 – Portfolio-Transparenz (SMART)
- **Spezifisch:** Die PPM-App stellt eine Portfoliosicht bereit, die pro Projekt Allokation (Commitments), Fortschritt (aus Jira) und Kapazitätskonflikte zeigt.
- **Messbar:** Für mindestens **90%** der aktiven Projekte ist ein aktueller Status verfügbar.
- **Attraktiv:** Executive Board trifft Priorisierungs- und Allokationsentscheidungen auf Basis eines einheitlichen Datenbildes.
- **Realistisch:** Daten aus Jira + Commitments in der PPM-App.
- **Terminiert:** Spätestens **3 Monate** nach MVP-Start ist die Portfoliosicht für mindestens **5 Projekte** produktiv nutzbar.

#### Ziel Z2 – Commitment-basierte Ressourcenplanung (SMART)
- **Spezifisch:** Ressourcen werden als prozentuale Commitments je Person/Projekt/Zeitraum geplant (z. B. 30% für 2 Monate).
- **Messbar:** Für **mindestens 80%** der Projektarbeit wird ein Commitment gepflegt.
- **Terminiert:** Ab MVP-Go-Live erfolgt Planung rollierend für mindestens die nächsten **2 Monate**.

#### Ziel Z3 – Kapazitätskonflikte früh erkennen (SMART)
- **Spezifisch:** Überbuchungen (>100%) und Engpässe werden automatisch sichtbar.
- **Messbar:** Konflikte werden in **100%** der Fälle angezeigt, sobald Commitments/Abwesenheiten vorliegen.
- **Terminiert:** In jedem monatlichen Rebalancing-/Board-Zyklus sind Konflikte aktuell.

#### Ziel Z4 – Erfüllungsgrad & Steuerung (SMART)
- **Spezifisch:** Die App zeigt Erfüllungsgrad je Person/Projekt/Monat (Plan vs. Ist-Indikator) und unterstützt Maßnahmenableitung.
- **Messbar:** In der Pilotphase liegen für **mindestens 70%** der Ressourcen belastbare Ist-Indikatoren vor (Worklogs oder vereinfachte Ist-Erfassung).
- **Terminiert:** Spätestens ab dem **zweiten** Rebalancing-Zyklus nach MVP.

#### Ziel Z5 – Executive Board Abstimmung (SMART)
- **Spezifisch:** Die App liefert eine Executive-Ansicht zur monatlichen Abstimmung der Ressourcenallokation.
- **Messbar:** Jede Board-Sitzung erhält ein konsistentes Set an Kennzahlen: Ampelstatus, Konflikte, Top-Entscheidungsbedarfe.
- **Terminiert:** Spätestens nach **2 produktiven Zyklen**.

#### Ziel Z6 – Minimaler Pflegeaufwand (SMART)
- **Spezifisch:** Die App vermeidet Mehrfachpflege durch Jira-Synchronisation (Epics/optional Worklogs/Urlaub).
- **Messbar:** Zusätzlicher Pflegeaufwand pro Projekt und Monat liegt im Mittel unter **30 Minuten** (Richtwert).
- **Terminiert:** Ab Stabilisierung (V1.1) durch Prozess-Etablierung.

---

## 5. Anforderungslevel 2 – Systemanforderungen

### 5.1 Priorisierung der Anforderungen (MVP / Weiterentwicklung)

**MVP (Minimum Viable Product):**
- Commitments erfassen (Prozent, Zeitraum, Person, Projekt)
- Kapazitätsberechnung & Konflikte (Überbuchung)
- Urlaubs-/Abwesenheitsintegration via Jira-Projekt
- Portfoliosicht + Executive-Ansicht
- Ampelstatus pro Projekt (klar definierter, transparenter Ansatz)
- Rollierende Planung (Monatsweise Anpassung, Rebalancing-Vorbereitung)
- Jira-Epic-Integration (mindestens Summary-Epics/Projektzuordnung + Fortschritt)

**V1.1 (Produktiv-Ausbau):**
- optional Jira-Worklogs als Ist-Indikator (wenn verfügbar)
- Erfüllungsgrad je Person/Projekt/Monat + Kommentierung von Abweichungen
- Exporte (CSV) für Excel-Kostenreporting
- Team-Aggregation, Filter/Sichten, bessere Executive-Reports
- Historisierung/Audit für Commitment-Änderungen (mindestens einfach)

**V1.2 / Später (Future):**
- Mapping zu Atlassian Goals (OKR-Bezug)
- Anzeige von ROI/NPV aus Investitionsrechnung in der Portfoliosicht
- einfache Szenarien („Was passiert wenn…“) zur Board-Vorbereitung
- optionale Task-/Arbeitspaket-Ebene in der App (ohne Jira zu ersetzen), falls später gewünscht

---

## 6. Funktionale Anforderungen (EARS-Format, Deutsch, priorisiert)

### 6.1 Notation & Regeln
EARS-Typen:
- **Ubiquitär:** „Das System MUSS …“
- **Ereignisgetrieben:** „WENN …, DANN MUSS das System …“
- **Zustandsgesteuert:** „SOLANGE …, MUSS das System …“
- **Optional:** „WO ANGEMESSEN, SOLL das System …“
- **Unerwünscht / Fehlerfall:** „WENN … (Fehler), DANN MUSS das System …“

Jede Anforderung enthält:
- ID
- Priorität (MVP / V1.1 / Future)
- Zielbezug (Z1–Z6)
- EARS-Statement
- Ergänzende Akzeptanzhinweise (kurz)

---

### 6.2 Domäne A: Stammdaten & Referenzen (Projekte, Personen, Zeiträume)

**A-01 (MVP, Z1/Z2, Ubiquitär):**  
Das System MUSS Projekte als Planungseinheiten führen können, die mindestens eine Referenz zu einem Jira-Projekt und/oder einem Jira-Epic enthalten.  
*Akzeptanz:* Ein Projekt ist in der PPM-App sichtbar und kann Commitments zugeordnet bekommen.

**A-02 (MVP, Z2/Z3, Ubiquitär):**  
Das System MUSS Personen/Ressourcen als Planungseinheiten führen können, denen Commitments zugeordnet werden.  
*Akzeptanz:* Für jede Ressource sind Commitments erfassbar und auswertbar.

**A-03 (MVP, Z2, Ubiquitär):**  
Das System MUSS Zeiträume mindestens monatsweise abbilden können, um Commitments und Verfügbarkeit pro Monat auszuweisen.  
*Akzeptanz:* Planung und Auswertung funktionieren für mindestens 3 Monate in die Zukunft.

**A-04 (V1.1, Z6, Optional):**  
WO ANGEMESSEN, SOLL das System Ressourcen-Rollen oder Teams als Attribute unterstützen, um Auswertungen auf Teamebene zu ermöglichen.  
*Akzeptanz:* Teamfilter ist möglich, ohne die Kernlogik zu ändern.

---

### 6.3 Domäne B: Commitments (Allokation) – Kernfunktion

**B-01 (MVP, Z2, Ubiquitär):**  
Das System MUSS ermöglichen, ein Commitment als prozentuale Allokation einer Ressource auf ein Projekt für einen definierten Zeitraum zu erfassen (z. B. 30% von Jan bis Feb).  
*Akzeptanz:* Commitment kann angelegt, gespeichert und angezeigt werden.

**B-02 (MVP, Z2, Ubiquitär):**  
Das System MUSS pro Commitment mindestens Ressource, Projekt, Startdatum/-monat, Enddatum/-monat und Prozentwert speichern.  
*Akzeptanz:* Daten sind vollständig und wieder abrufbar.

**B-03 (MVP, Z2/Z6, Zustandsgesteuert):**  
SOLANGE ein Commitment aktiv ist, MUSS das System es in allen relevanten Kapazitäts- und Portfolioauswertungen berücksichtigen.  
*Akzeptanz:* Commitment erscheint in Monatsauslastung und Projektzusammenfassung.

**B-04 (MVP, Z2/Z3, Unerwünscht):**  
WENN ein Commitment einen ungültigen Zeitraum enthält (Ende vor Start), DANN MUSS das System die Speicherung verhindern oder den Datensatz als fehlerhaft markieren.  
*Akzeptanz:* Fehler wird angezeigt, keine falsche Kapazität wird berechnet.

**B-05 (MVP, Z3, Ereignisgetrieben):**  
WENN ein Commitment erstellt, geändert oder gelöscht wird, DANN MUSS das System die Kapazitätsberechnung und Konfliktprüfung unmittelbar aktualisieren.  
*Akzeptanz:* Konfliktstatus ändert sich ohne manuelle Neuberechnung.

**B-06 (V1.1, Z2, Optional):**  
WO ANGEMESSEN, SOLL das System Commitments zusätzlich in abgeleiteten Einheiten darstellen (z. B. Tage/Monat), ohne eine Task-Stundenplanung einzuführen.  
*Akzeptanz:* Prozent wird nachvollziehbar in Tage/Monat übersetzt (Konfiguration: Arbeitstage/Monat).

---

### 6.4 Domäne C: Verfügbarkeit & Abwesenheiten (Urlaub via Jira-Projekt)

**C-01 (MVP, Z2/Z3/Z6, Ubiquitär):**  
Das System MUSS ein Jira-Projekt als Quelle für Abwesenheiten (Urlaub) konfigurieren und synchronisieren können.  
*Akzeptanz:* VAC-Projekt ist konfigurierbar, Abwesenheiten werden importiert.

**C-02 (MVP, Z3, Ereignisgetrieben):**  
WENN Abwesenheiten synchronisiert werden, DANN MUSS das System die verfügbare Kapazität der betroffenen Ressourcen in den entsprechenden Zeiträumen reduzieren.  
*Akzeptanz:* Monatsverfügbarkeit sinkt, Konfliktprüfung berücksichtigt dies.

**C-03 (MVP, Z3, Ubiquitär):**  
Das System MUSS Abwesenheiten als Kapazitätsreduktion in der Auslastungsanzeige sichtbar machen (z. B. „x% Urlaub“ oder „y Tage abwesend“).  
*Akzeptanz:* Executive/PMO erkennt, warum Kapazität sinkt.

**C-04 (MVP, Z3, Unerwünscht):**  
WENN eine Abwesenheit fehlerhafte Daten enthält (z. B. ungültiger Zeitraum), DANN MUSS das System sie kennzeichnen und von der Kapazitätsrechnung ausschließen.  
*Akzeptanz:* Fehlerhafte Datensätze verfälschen die Kapazität nicht.

---

### 6.5 Domäne D: Kapazitätsrechnung & Konflikte (Überbuchung / Engpässe)

**D-01 (MVP, Z3, Ubiquitär):**  
Das System MUSS pro Ressource und Monat die Summe der Commitments berechnen und als Auslastung anzeigen.  
*Akzeptanz:* Auslastung = Summe aller aktiven Commitments im Monat.

**D-02 (MVP, Z3, Ubiquitär):**  
Das System MUSS Kapazitätskonflikte erkennen, wenn die Auslastung einer Ressource im Monat > 100% ist.  
*Akzeptanz:* Konflikt wird automatisch ausgelöst.

**D-03 (MVP, Z3/Z5, Ubiquitär):**  
Das System MUSS Kapazitätskonflikte in einer konfliktzentrierten Sicht anzeigen (z. B. Liste/Heatmap), um Entscheidungen im Rebalancing und im Executive Board zu unterstützen.  
*Akzeptanz:* Konfliktliste zeigt betroffene Ressource, Monat, Überbuchungsgrad, beteiligte Projekte.

**D-04 (MVP, Z3, Ereignisgetrieben):**  
WENN sich Commitments oder Abwesenheiten ändern, DANN MUSS das System Konflikte neu bewerten und die Anzeige aktualisieren.  
*Akzeptanz:* Konflikt verschwindet/entsteht dynamisch.

**D-05 (V1.1, Z3/Z6, Optional):**  
WO ANGEMESSEN, SOLL das System eine freie Kapazität pro Ressource/Monat ausweisen (z. B. „noch 20% frei“), um proaktives Portfolio-Management zu unterstützen.  
*Akzeptanz:* freie Kapazität ist sichtbar und filterbar.

**D-06 (V1.1, Z3, Optional):**  
WO ANGEMESSEN, SOLL das System Team-/Gruppenaggregation unterstützen (z. B. Kapazität des Teams vs. geplante Arbeit).  
*Akzeptanz:* Teamübersicht zeigt Summe/Trend, ohne die Einzelplanung zu ersetzen.

---

### 6.6 Domäne E: Portfolio-Sicht & Executive Board (Ampelstatus, Entscheidungsfähigkeit)

**E-01 (MVP, Z1/Z5, Ubiquitär):**  
Das System MUSS eine Portfoliosicht bereitstellen, die alle aktiven Projekte mit zentralen Kennzahlen (Allokation, Konflikte, Fortschritt) zeigt.  
*Akzeptanz:* Portfolioübersicht ist für PMO und Executive Board verfügbar.

**E-02 (MVP, Z5, Ubiquitär):**  
Das System MUSS eine Executive-Ansicht bereitstellen, die die Abstimmung der Ressourcenallokation unterstützt.  
*Akzeptanz:* Executive-Ansicht zeigt mindestens: Ampelstatus je Projekt, zentrale Konflikte, Top-Allokationen.

**E-03 (MVP, Z1/Z5, Ubiquitär):**  
Das System MUSS pro Projekt einen Ampelstatus (Grün/Gelb/Rot) anzeigen können.  
*Akzeptanz:* Jeder Projektkachel/-zeile ist ein Status zugeordnet.

**E-04 (MVP, Z5, Ubiquitär):**  
Das System MUSS die Faktoren, die zum Ampelstatus beitragen, transparent darstellen (z. B. „Konflikte vorhanden“, „Fortschritt hinter Erwartung“), damit Entscheidungen nachvollziehbar sind.  
*Akzeptanz:* Ampel ist nicht „Black Box“.

**E-05 (MVP, Z5, Ereignisgetrieben):**  
WENN sich relevante Eingangsdaten ändern (Commitments, Konflikte, Jira-Fortschritt), DANN MUSS das System den Ampelstatus aktualisieren.  
*Akzeptanz:* Status bleibt aktuell ohne manuelle Aktualisierung.

**E-06 (V1.1, Z5, Optional):**  
WO ANGEMESSEN, SOLL das System eine „Entscheidungsbedarfe“-Sicht anbieten (z. B. „Projekt A benötigt +20% Kapazität“, „Projekt B Konflikt mit Projekt C“).  
*Akzeptanz:* Board erhält fokussierte Diskussionsthemen.

---

### 6.7 Domäne F: Jira-Integration (Epics, Fortschritt, optional Worklogs)

**F-01 (MVP, Z6, Ubiquitär):**  
Das System MUSS Jira-Epics (mindestens Summary-Epics) synchronisieren können und als Referenz zu Projekten in der PPM-App verwenden.  
*Akzeptanz:* Projekt kann mit Epic verknüpft werden; Epic-Daten werden angezeigt.

**F-02 (MVP, Z1/Z6, Ubiquitär):**  
Das System MUSS einen Fortschrittsindikator aus Jira für das verknüpfte Epic darstellen können (z. B. „erledigt vs. gesamt“ oder ein vergleichbarer Epic-Fortschritt).  
*Akzeptanz:* Fortschrittsbalken/Prozent wird angezeigt.

**F-03 (V1.1, Z4, Ereignisgetrieben):**  
WENN Jira-Worklogs vorhanden sind, DANN SOLL das System diese als Ist-Indikator je Person/Projekt/Monat abrufen und in der Erfüllungsgrad-Logik verwenden.  
*Akzeptanz:* Erfüllungsgrad kann Worklogs berücksichtigen.

**F-04 (V1.1, Z6, Unerwünscht):**  
WENN Jira-Daten nicht verfügbar sind (z. B. API-Fehler), DANN MUSS das System den Sync-Status anzeigen und mit den zuletzt verfügbaren Daten weiterarbeiten (sofern vorhanden).  
*Akzeptanz:* System bleibt nutzbar, Fehlersituation ist transparent.

---

### 6.8 Domäne G: Erfüllungsgrad (Plan-Ist) & Maßnahmen

**G-01 (MVP, Z4, Ubiquitär):**  
Das System MUSS pro Ressource/Projekt/Monat einen Erfüllungsgrad als Kennzahl führen können.  
*Akzeptanz:* Kennzahl ist vorhanden und speicherbar (auch wenn Ist-Indikator zunächst einfach ist).

**G-02 (V1.1, Z4, Optional):**  
WO ANGEMESSEN, SOLL der Erfüllungsgrad aus mehreren Ist-Indikatoren ableitbar sein (z. B. Worklogs, Fortschritt), ohne Task-Stundenplanung einzuführen.  
*Akzeptanz:* Ist-Logik ist erweiterbar, bleibt schlank.

**G-03 (V1.1, Z4, Ereignisgetrieben):**  
WENN der Erfüllungsgrad unter einen definierbaren Schwellenwert fällt, DANN SOLL das System die Abweichung markieren und eine Begründung/Notiz ermöglichen.  
*Akzeptanz:* Abweichungen sind kommentierbar („mehr Zeit nötig“, „falsch eingeschätzt“, etc.).

**G-04 (V1.1, Z4/Z5, Optional):**  
WO ANGEMESSEN, SOLL das System Maßnahmen als Ergebnis des Rebalancing dokumentieren können (z. B. „Kapazität erhöhen“, „Scope reduzieren“, „Projekt verschieben“).  
*Akzeptanz:* Board-Entscheidung wird nachvollziehbar.

---

### 6.9 Domäne H: Rollierende Planung & Rebalancing (Monatlicher Zyklus)

**H-01 (MVP, Z2/Z5, Ubiquitär):**  
Das System MUSS Commitments rollierend für zukünftige Monate pflegbar machen (mindestens 2 Monate im Voraus).  
*Akzeptanz:* Zukunftsmonate können geplant und angepasst werden.

**H-02 (MVP, Z5, Ubiquitär):**  
Das System MUSS eine Rebalancing-Übersicht bereitstellen, die Konflikte, freie Kapazitäten und betroffene Projekte zusammenführt.  
*Akzeptanz:* Vorbereitung für monatliche Meetings ist möglich.

**H-03 (MVP, Z5, Ereignisgetrieben):**  
WENN ein Rebalancing durchgeführt wird (Commitments werden angepasst), DANN MUSS das System die Auswirkungen auf Konflikte und Ampelstatus unmittelbar anzeigen.  
*Akzeptanz:* Entscheidungen sind sofort sichtbar.

**H-04 (Future, Z5, Optional):**  
WO ANGEMESSEN, SOLL das System einfache Szenarien unterstützen (z. B. alternative Allokationsvorschläge), um Board-Entscheidungen vorzubereiten.  
*Akzeptanz:* Szenario A/B lässt sich vergleichen (ohne komplexe Optimierung).

---

### 6.10 Domäne I: Export & Schnittstellen zu Excel-Kostenreporting

**I-01 (V1.1, Z6, Ubiquitär):**  
Das System SOLL Commitment- und Kapazitätsdaten exportieren können (z. B. CSV), damit Projektkosten-Reporting initial in Excel erfolgen kann.  
*Akzeptanz:* Export enthält Projekt, Ressource, Zeitraum, Prozent, ggf. Tage/Monat, Ist-Indikator.

**I-02 (Future, Z6, Optional):**  
WO ANGEMESSEN, SOLL das System erweiterte Exportformate unterstützen (z. B. periodische Executive-Exports).  
*Akzeptanz:* Wiederkehrende Berichte sind möglich.

---

### 6.11 Domäne J: Ziele & ROI (optional, Integration zu bestehenden Tools)

**J-01 (Future, Z1/Z5, Optional):**  
WO ANGEMESSEN, SOLL das System den Bezug eines Projekts zu Atlassian Goals anzeigen können.  
*Akzeptanz:* Goal-Links sind sichtbar, aber Goals bleiben führend im Atlassian-Tool.

**J-02 (Future, Z5, Optional):**  
WO ANGEMESSEN, SOLL das System Priorisierungsinformationen aus der Investitionsrechnung (ROI/Nettobarwert) anzeigen können.  
*Akzeptanz:* Portfolio kann nach wirtschaftlichem Wert sortiert/filtern.

---

## 7. Nicht-funktionale Anforderungen (angemessen)

**NFR-01 Performance:**  
Kernansichten (Portfolio, Executive, Konflikte) SOLLEN bei typischer Last (20 Projekte/20 Personen) in der Regel innerhalb von **2 Sekunden** laden.

**NFR-02 Sicherheit & Rollen:**  
Das System MUSS Zugriff authentifizieren und MUSS grundlegende Rollen/Autorisierungen unterstützen (z. B. Admin, PMO, Projektleitung, Executive-Read-Only).

**NFR-03 Datenschutz:**  
Das System SOLL personenbezogene Daten auf das notwendige Minimum beschränken und geschützt speichern (DSGVO-Kontext).  

**NFR-04 Nachvollziehbarkeit (Audit light):**  
Änderungen an Commitments SOLLEN nachvollziehbar sein (wer/was/wann), mindestens als Historie auf Datensatzebene.

**NFR-05 Usability:**  
Die Executive-Ansicht SOLL ohne Schulung verständlich sein; PMO/Projektleitungen SOLLEN mit minimaler Einarbeitung Commitments pflegen können.

**NFR-06 Erweiterbarkeit:**  
Das System MUSS modular erweiterbar sein (z. B. Kosten, Forecasting), ohne die Kernlogik zu ersetzen.

**NFR-07 Betriebsfähigkeit:**  
Das System SOLL später containerisiert (Docker) betreibbar sein.

---

## 8. MVP-Definition (konkret, minimal aber vollständig)

### 8.1 MVP-Funktionsumfang
1) Projekte & Ressourcen als Stammdaten / Referenzierung zu Jira  
2) Commitments (Prozent, Zeitraum) erfassen und auswerten  
3) Kapazitätsberechnung & Konflikte (>100%)  
4) Urlaubs-/Abwesenheitssync aus Jira-Projekt und Kapazitätsreduktion  
5) Portfolioübersicht + Executive-Ansicht  
6) Ampelstatus je Projekt inkl. Transparenz der Ursachen  
7) Jira-Epic-Sync inkl. Fortschrittsindikator  
8) Rollierende Planung (nächste 2 Monate) + Rebalancing-Übersicht

### 8.2 MVP-Klarstellungen (bewusste Minimalität)
- Erfüllungsgrad kann im MVP zunächst einfach sein (z. B. „Bewertung/Indikator“), Worklogs erst ab V1.1.
- Exporte für Excel-Kostenreporting ab V1.1 (nicht MVP).
- OKR/Goals und ROI-Integration Future.

---

## 9. Ampelstatus: Anforderungen an die Logik (ohne Lösungsvorgabe)

Da die Ampelstatus-Anzeige im MVP enthalten sein soll, braucht ihr Anforderungen an **Transparenz und Nachvollziehbarkeit**, ohne eine starre Formel festzulegen.

**Anforderungskern:**
- Ampelstatus MUSS pro Projekt angezeigt werden.
- Ampelstatus MUSS aus nachvollziehbaren Indikatoren gespeist werden.
- Ampelstatus MUSS erklären „warum“.

**Indikatoren (aus Chat ableitbar, nicht als zwingende Formel):**
- Kapazitätskonflikte vorhanden? (Ja/Nein, Ausmaß)
- Fortschritt aus Jira (z. B. Epic-Progress) weicht sichtbar vom Erwartungsbild ab?
- (Optional V1.1) Erfüllungsgrad/Plan-Ist Indikator schwach?
- (Optional) Projektleitung kann Risiken/Notizen aus Atlassian Projects spiegeln (nicht als Master)

**Wichtig:** Ampelstatus ist Management-Sprache. Entscheidend ist die **Erklärbarkeit**, nicht Perfektion.

---

## 10. Kapazitätskonflikte: Anforderungen an Darstellung & Nutzung im Board

Kapazitätskonflikte sind ein zentraler Bestandteil der Board-Abstimmung.

**Anforderungen:**
- Konflikte müssen automatisch entstehen, wenn Commitments + Abwesenheiten zu Überlast führen.
- Konflikte müssen so dargestellt sein, dass Rebalancing-Entscheidungen möglich sind:
  - betroffene Ressource
  - Zeitraum (Monat)
  - Überbuchungsgrad
  - beteiligte Projekte (und deren Priorität, soweit verfügbar)
- Konflikte müssen aggregierbar sein:
  - „Top 5 Konflikte“
  - „Konflikte nach Projekt“
  - „Konflikte nach Monat“

---

## 11. Begründung der Entscheidung „Eigene PPM-App“ (Make) – aus dem Chat

Aus euren Rahmenbedingungen ergeben sich klare Entscheidungsfaktoren:
- **Größenordnung** (20/20) ist überschaubar → schlankes System möglich.
- **Reifegrad** (wenig Verständnis für komplexe Konzepte) → einfache rollierende Planung statt komplexer Suite.
- **Budget** ist begrenzt → Lizenzkosten müssen stark begründet sein.
- **Standardvisualisierung reicht** → keine Notwendigkeit für umfangreiche PPM-Suite-Funktionen.
- Jira deckt operative Ebene ab, nicht aber die gewünschte **Mehrpersonen-/Prozent-Allokation** und **Portfolio-/Board-Entscheidungslogik** in eurer Form.

Daher: Fokus auf eine **schlanke, modulare Eigenentwicklung**.

---

## 12. Technische Anforderungen (vereinbarter Rahmen, bewusst knapp)

> Hinweis: Dies sind Rahmenvorgaben, die ihr explizit genannt habt. Sie sind keine „Lösungsvorschläge“, sondern Festlegungen.

- **Backend:** Rust + Axum
- **Datenbank:** PostgreSQL
- **Frontend:** Next.js
- **Architekturprinzip:** modular/erweiterbar; Schichten **application**, **domain**, **infrastructure**, **presentation**
- **Deployment:** später Docker-ausführbar
- **Integrationen:** Jira REST API (Epics/Fortschritt, optional Worklogs, Urlaub als Jira-Projekt)

---

## 13. Glossar (Begriffe aus dem Chat, zur gemeinsamen Sprache)

- **Commitment:** Prozentuale Zuordnung einer Ressource zu einem Projekt über einen Zeitraum (z. B. 30% für 2 Monate).
- **Kapazitätskonflikt:** Überbuchung einer Ressource in einem Zeitraum (Summe Commitments > 100%), ggf. verstärkt durch Abwesenheit.
- **Rollierende Planung:** Planung wird regelmäßig (monatlich) überprüft und für die nächsten Monate angepasst.
- **Erfüllungsgrad:** Indikator, ob ein Commitment eingehalten wurde (Plan vs. Ist).
- **Summary-Epic:** Jira-Epic, das als Sync-Anker zu Atlassian Projects dient.
- **Executive-Ansicht:** Management-Sicht in der PPM-App zur Entscheidung/Abstimmung der Allokation.

---

## 14. Offene Punkte (bewusst als Fragen markiert, nicht erfunden)

Diese Punkte wurden im Chat teilweise angeschnitten, aber nicht final entschieden. Sie sollten in der nächsten Iteration geklärt werden:

1) **Ist-Indikator-Strategie:** Wird Jira-Worklog konsequent genutzt? Wenn nein: Welche minimale manuelle Ist-Erfassung ist akzeptabel?
2) **Kalenderbasis:** Werden Arbeitstage pro Monat fix angenommen (z. B. 20) oder dynamisch (Kalender/Feiertage)? (Für MVP kann es bewusst einfach bleiben.)
3) **Rollenmodell:** Welche Rollen brauchen Schreibrechte? Executive Board typischerweise Read-only.
4) **Ampel-Kriterien:** Welche minimalen Kriterien sind für „Gelb“ und „Rot“ ausreichend und akzeptiert (ohne Overengineering)?

---

## 15. Anhang: MVP-Checkliste (für Projektstart)

- [ ] Projekte in PPM-App anlegen/Sync zu Jira-Projekt + Summary-Epic
- [ ] Ressourcenstammdaten erfassen (Personen)
- [ ] Commitments in Prozent und Zeitraum erfassen
- [ ] Urlaubsprojekt in Jira definieren und Sync einrichten
- [ ] Kapazitätsauslastung je Person/Monat berechnen
- [ ] Konfliktliste + Visualisierung
- [ ] Portfolioansicht + Executive-Ansicht
- [ ] Ampelstatus + Ursachenanzeige
- [ ] Rebalancing-Übersicht für Monatsmeeting

---

**Ende des Dokuments**
