CREATE TABLE entitlement_grants (
                                    id UUID PRIMARY KEY,
                                    user_id UUID NOT NULL REFERENCES users(id),
                                    entitlement_id UUID NOT NULL REFERENCES entitlements(id),
                                    tier_id UUID NOT NULL REFERENCES tiers(id),
                                    granted_by UUID NOT NULL REFERENCES users(id),
                                    granted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

                                    UNIQUE (user_id, entitlement_id)
);
