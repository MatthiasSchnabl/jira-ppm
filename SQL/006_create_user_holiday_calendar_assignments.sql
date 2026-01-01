CREATE TABLE user_holiday_calendar_assignments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_email TEXT NOT NULL REFERENCES users(email) ON DELETE CASCADE ON UPDATE CASCADE,
    holiday_calendar_id UUID NOT NULL REFERENCES holiday_calendars(id) ON DELETE RESTRICT,
    valid_from DATE NOT NULL,
    valid_to DATE NULL,
    note TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT valid_date_range CHECK (valid_to IS NULL OR valid_to >= valid_from),
    
    CONSTRAINT no_overlap_holiday_calendar EXCLUDE USING gist (
        user_email WITH =,
        daterange(valid_from, COALESCE(valid_to, '9999-12-31'::date), '[]') WITH &&
    )
);

CREATE INDEX idx_user_holiday_cal_user ON user_holiday_calendar_assignments(user_email);







