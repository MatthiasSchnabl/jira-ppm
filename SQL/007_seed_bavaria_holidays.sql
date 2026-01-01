-- Bayern Feiertage 2025-2026
INSERT INTO holidays (holiday_calendar_id, date, name)
SELECT hc.id, d.date, d.name
FROM holiday_calendars hc
CROSS JOIN (VALUES
    ('2025-01-01'::date, 'Neujahr'),
    ('2025-01-06', 'Heilige Drei Könige'),
    ('2025-04-18', 'Karfreitag'),
    ('2025-04-21', 'Ostermontag'),
    ('2025-05-01', 'Tag der Arbeit'),
    ('2025-05-29', 'Christi Himmelfahrt'),
    ('2025-06-09', 'Pfingstmontag'),
    ('2025-06-19', 'Fronleichnam'),
    ('2025-08-15', 'Mariä Himmelfahrt'),
    ('2025-10-03', 'Tag der Deutschen Einheit'),
    ('2025-11-01', 'Allerheiligen'),
    ('2025-12-25', 'Erster Weihnachtstag'),
    ('2025-12-26', 'Zweiter Weihnachtstag'),
    -- 2026
    ('2026-01-01', 'Neujahr'),
    ('2026-01-06', 'Heilige Drei Könige'),
    ('2026-04-03', 'Karfreitag'),
    ('2026-04-06', 'Ostermontag'),
    ('2026-05-01', 'Tag der Arbeit'),
    ('2026-05-14', 'Christi Himmelfahrt'),
    ('2026-05-25', 'Pfingstmontag'),
    ('2026-06-04', 'Fronleichnam'),
    ('2026-08-15', 'Mariä Himmelfahrt'),
    ('2026-10-03', 'Tag der Deutschen Einheit'),
    ('2026-11-01', 'Allerheiligen'),
    ('2026-12-25', 'Erster Weihnachtstag'),
    ('2026-12-26', 'Zweiter Weihnachtstag')
) AS d(date, name)
WHERE hc.code = 'DE-BY';







