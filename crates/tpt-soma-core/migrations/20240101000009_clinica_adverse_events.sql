-- Adverse-event tracking for clinical trials (tpt-soma-clinica slice).
-- Stores de-identified subject ids only; no raw PHI.
CREATE TABLE IF NOT EXISTS adverse_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    subject_id TEXT NOT NULL,
    arm TEXT NOT NULL,
    term TEXT NOT NULL,
    grade SMALLINT NOT NULL CHECK (grade BETWEEN 1 AND 5),
    serious BOOLEAN NOT NULL DEFAULT FALSE,
    onset_day INTEGER NOT NULL CHECK (onset_day >= 0),
    outcome TEXT NOT NULL CHECK (outcome IN ('recovered', 'recovering', 'ongoing', 'fatal', 'unknown')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_adverse_events_arm ON adverse_events (arm);
CREATE INDEX IF NOT EXISTS idx_adverse_events_subject ON adverse_events (subject_id);
