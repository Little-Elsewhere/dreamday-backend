CREATE TABLE email_log (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    recipient_hmac bytea NOT NULL,
    kind text NOT NULL CHECK (kind IN ('account_exists')),
    created_at timestamptz NOT NULL
);

CREATE INDEX email_log_recipient_kind_created_at_idx
    ON email_log (recipient_hmac, kind, created_at DESC);
