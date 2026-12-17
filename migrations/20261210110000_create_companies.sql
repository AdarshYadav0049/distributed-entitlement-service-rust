CREATE TABLE companies (
                           id UUID PRIMARY KEY,
                           name TEXT NOT NULL,
                           active BOOLEAN NOT NULL DEFAULT TRUE,
                           created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                           updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                           version BIGINT NOT NULL DEFAULT 1,

                           CONSTRAINT company_name_not_blank
                               CHECK (length(trim(name)) > 0)
);
