CREATE TABLE grants (
    id UUID PRIMARY KEY,
    granted_by UUID NOT NULL REFERENCES user(id),
    granted_to UUID NOT NULL REFERENCES user(id),
    granted_to UUID NOT NULL REFERENCES user(id),



)