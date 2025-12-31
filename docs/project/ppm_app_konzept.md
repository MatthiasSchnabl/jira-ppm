# Projekt-Dokumentation: Konzeption einer PPM-App zur Ressourcen- und Portfolio-Steuerung

## 🔍 Ziel dieser Dokumentation

Diese Dokumentation fasst die wesentlichen Überlegungen, Architekturentscheidungen und funktionalen Konzepte für die Entwicklung einer dedizierten Portfolio- und Ressourcenmanagement-App (PPM-App) zusammen. Sie dient zwei Zwecken:

1. **Pitch-Deck für die Geschäftsleitung**: Warum lohnt sich die Entwicklung dieser App und welches Problem wird gelöst?
2. **Input für technische Teams und LLMs**: Klare Beschreibung der Anforderungen, Abgrenzung zu bestehenden Tools, Datenmodellierung und Architekturrahmen.

## ✍️ Hintergrund & Ausgangslage

In der aktuellen Organisation bestehen folgende Rahmenbedingungen:

- **Multiprojekt-Umfeld** mit rund 20 parallel laufenden Projekten
- Beteiligung von ca. 20 Personen mit wechselnden Projektrollen
- Es gibt **keine stundenbasierte Detailplanung**, sondern **prozentuale Zuteilungen** auf Monatsebene
- Operative Projektsteuerung erfolgt über **Atlassian Jira**, speziell Epics und Subtasks
- Jira bietet **keine echte Kapazitätsplanung** auf Ressourcenebene
- Bestehende Tools wie **BigPicture** bieten zu viel Overhead, sind kostenintensiv und schwer in der Organisation zu verankern

Daraus ergibt sich der Bedarf für eine **eigene PPM-App**, die strategische Planung, Ressourcenübersicht und Fortschrittsabgleich ermöglicht – ohne die Nachteile bestehender Lösungen.

---

## 🌐 Tool-Umfeld & Tool-Spezifikationen

### 1. **Jira (inkl. Advanced Roadmaps aka Jira Plans)**
- **Nutzung:** Operative Projektplanung und Projektsteuerung
- **Struktur:**
  - Projekte bestehen aus mehreren Epics, darunter ein zentrales **„Summary-Epic“** für die Projektkommunikation (siehe Atlassian Projects)
  - Subtasks, Stories etc. werden für operative Tätigkeiten verwendet
- **Einschränkung:** Jira erlaubt keine Mehrpersonen-Zuweisung mit prozentualer Kapazität und bietet keine strategische Ressourcensteuerung

### 2. **Atlassian Projects (eigenständiges Tool)**
- **Zweck:** Kommunikation und Statusberichte auf Projektebene
- **Features:** Darstellung von Projektzielen, Risiken, Erkenntnissen, Updates
- **Integration:** Kann **nur mit einem Epic** synchronisieren → daher wird das „Summary-Epic“ als zentrales Jira-Objekt verwendet

### 3. **Atlassian Goals (eigenständiges Tool)**
- **Zweck:** Unternehmensziele in Form von OKRs
- **Integration:** Verknüpfung möglich mit Jira-Issues und Atlassian Projects
- **Nutzen:** Darstellung, welche Projekte zur Zielerreichung beitragen

### 4. **Investitionsrechnung (Beta, Eigenentwicklung)**
- **Zweck:** Ermittlung von ROI und Nettobarwert zur Projektfreigabe
- **Status:** Beta, bereits einsatzfähig für Priorisierung
- **Integration:** Optional mit PPM-App zur Kombination aus Ressourcenbedarf und wirtschaftlichem Wert

### 5. **PPM-App (in Entwicklung)**
- **Zweck:** Strategisches Ressourcen- und Kapazitätsmanagement
- **Integration:** Schnittstellen zu Jira (Issues, Worklogs), Urlaubsprojekten und ggf. weiteren internen Tools
- **Kernfunktion:** Abbildung und Steuerung von Ressourcen-Commitments, Fortschrittsabgleich und Portfoliosicht

---

## 🎯 Ziel der PPM-App

Die App soll eine zentrale Steuerungseinheit für folgende Aspekte werden:

- **Kapazitätsplanung auf Monatsbasis**, basierend auf prozentualen Commitments
- **Plan-Ist-Abgleich** je Person und Projekt (Erfüllungsgrad)
- **Visualisierung von Portfoliofortschritt und Überbuchungen**
- **Verknüpfung mit Jira-Daten**: Epics, Tasks, Worklogs, Urlaube
- **Rebalancing in monatlichen Planungscalls**
- **Reporting und Entscheidungsgrundlage für Projektleitungen & Management**
- **Abstimmung mit strategischer Priorisierung (ROI aus Investitionsrechnung)**

---

## 📅 Kontext: Bestehende Tool-Landschaft und Limitierungen

(siehe oben: Spezifikation der Tools)

---

## 🧑‍💼 Struktur der PPM-App

### ✅ Komponenten

1. **Planungskomponente (Top-Down)**
   - Definition: "Max arbeitet im Januar zu 30% an Projekt A"
   - Angabe in Prozent oder Tagen/Monat
   
2. **Ist-Daten-Komponente (Bottom-Up)**
   - Aus Jira: Worklogs, Epic-Fortschritt (% erledigt)
   - Optional: manuelle Nachpflege für qualitative Bewertung

3. **Fortschrittsabgleich**
   - Gegenüberstellung von geplantem Aufwand vs. erreichten Fortschritt
   - „Wurde das Commitment erfüllt?“

4. **Kalender / Verfügbarkeit / Urlaub**
   - Urlaub als eigenes Jira-Projekt („VAC“)
   - Automatischer Abzug von verfügbaren Tagen

5. **Portfolio-Visualisierung**
   - Ampelsystem für Status
   - Balkendiagramme, Heatmaps
   - Kapazität pro Projekt, Ressource, Monat

6. **Rollierende Planung**
   - Monatliches Rebalancing
   - Prüfung von Abweichungen & neue Allokation

7. **ROI/Prioritätsschnittstelle**
   - Integration mit vorhandener App zur ROI-Bewertung (Investitionsrechnung)

8. **Projektkosten (später)**
   - Zunächst in Excel geplant
   - Perspektivisch Anbindung via Kostensätze, Worklogs

---

(Weitere Teile unverändert…)

