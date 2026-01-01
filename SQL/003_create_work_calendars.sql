CREATE TABLE work_calendars (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    mon_hours NUMERIC(4,2) NOT NULL DEFAULT 0,
    tue_hours NUMERIC(4,2) NOT NULL DEFAULT 0,
    wed_hours NUMERIC(4,2) NOT NULL DEFAULT 0,
    thu_hours NUMERIC(4,2) NOT NULL DEFAULT 0,
    fri_hours NUMERIC(4,2) NOT NULL DEFAULT 0,
    sat_hours NUMERIC(4,2) NOT NULL DEFAULT 0,
    sun_hours NUMERIC(4,2) NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed: Standard-Arbeitszeitmodelle
INSERT INTO work_calendars (name, mon_hours, tue_hours, wed_hours, thu_hours, fri_hours)
VALUES 
    ('Vollzeit 40h', 8.0, 8.0, 8.0, 8.0, 8.0),
    ('Teilzeit 20h', 4.0, 4.0, 4.0, 4.0, 4.0),
    ('Teilzeit 30h', 6.0, 6.0, 6.0, 6.0, 6.0);







