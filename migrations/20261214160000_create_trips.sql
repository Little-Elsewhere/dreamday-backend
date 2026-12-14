CREATE TABLE trips (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    owner_id uuid NOT NULL REFERENCES users (id),
    name text NOT NULL,
    destination text,
    description text,
    start_date date NOT NULL,
    end_date date NOT NULL,
    default_timezone text NOT NULL,
    currency text NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    visibility text NOT NULL CHECK (visibility IN ('private', 'public')),
    cover_key text,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    deleted_at timestamptz,
    CHECK (end_date >= start_date)
);

CREATE INDEX trips_owner_id_deleted_at_idx ON trips (owner_id, deleted_at);

CREATE TABLE trip_members (
    trip_id uuid NOT NULL REFERENCES trips (id),
    user_id uuid NOT NULL REFERENCES users (id),
    role text NOT NULL CHECK (role IN ('owner', 'member')),
    created_at timestamptz NOT NULL,
    PRIMARY KEY (trip_id, user_id)
);

CREATE INDEX trip_members_user_id_idx ON trip_members (user_id);
