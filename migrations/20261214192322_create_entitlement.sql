-- Add migration script here
CREATE TABLE entitlements (
                                    id UUID PRIMARY KEY,
                                    company_id UUID NOT NULL REFERENCES companies(id),
                                    name TEXT NOT NULL,
                                    created_by UUID NOT NULL REFERENCES users(id)

);