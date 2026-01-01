CREATE TABLE holiday_calendars (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE holidays (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    holiday_calendar_id UUID NOT NULL REFERENCES holiday_calendars(id) ON DELETE CASCADE,
    date DATE NOT NULL,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    UNIQUE(holiday_calendar_id, date)
);

CREATE INDEX idx_holidays_calendar_date ON holidays(holiday_calendar_id, date);

-- Seed: DE-BY Kalender
INSERT INTO holiday_calendars (code, name) VALUES ('DE-BY', 'Deutschland - Bayern');







