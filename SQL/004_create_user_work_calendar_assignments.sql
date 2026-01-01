CREATE TABLE user_work_calendar_assignments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_email TEXT NOT NULL REFERENCES users(email) ON DELETE CASCADE ON UPDATE CASCADE,
    work_calendar_id UUID NOT NULL REFERENCES work_calendars(id) ON DELETE RESTRICT,
    valid_from DATE NOT NULL,
    valid_to DATE NULL,
    note TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT valid_date_range CHECK (valid_to IS NULL OR valid_to >= valid_from),
    
    -- Keine Überlappungen: EXCLUDE mit daterange
    CONSTRAINT no_overlap_work_calendar EXCLUDE USING gist (
        user_email WITH =,
        daterange(valid_from, COALESCE(valid_to, '9999-12-31'::date), '[]') WITH &&
    )
);

CREATE INDEX idx_user_work_cal_user ON user_work_calendar_assignments(user_email);
CREATE INDEX idx_user_work_cal_valid ON user_work_calendar_assignments(valid_from, valid_to);







