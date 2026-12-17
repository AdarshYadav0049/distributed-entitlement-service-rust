CREATE TABLE tiers (
                                    id UUID PRIMARY KEY,
                                    company_id UUID NOT NULL REFERENCES companies(id),
                                    entitlement_id UUID NOT NULL REFERENCES entitlements(id),
                                    name TEXT NOT NULL,
                                    created_by UUID NOT NULL REFERENCES users(id),

                                    UNIQUE (entitlement_id, name)
);-- Add migration script here
