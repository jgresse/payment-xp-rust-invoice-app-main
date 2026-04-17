-- Invoice table
-- MISTAKE 1: Using REAL (floating point) instead of INTEGER (cents) or TEXT (decimal string) for monetary values
-- MISTAKE 14: Missing FOREIGN KEY constraints on line_item and payment tables
-- MISTAKE 14: Missing indexes on foreign key columns and frequently queried columns
CREATE TABLE IF NOT EXISTS invoice (
    id            TEXT PRIMARY KEY NOT NULL,
    invoice_number TEXT NOT NULL UNIQUE,
    customer_name  TEXT NOT NULL,
    customer_email TEXT NOT NULL,
    status         TEXT NOT NULL DEFAULT 'DRAFT',
    total_amount   REAL NOT NULL DEFAULT 0.0,  -- MISTAKE 1: REAL has floating-point precision issues for money
    paid_amount    REAL NOT NULL DEFAULT 0.0,  -- MISTAKE 1: should be INTEGER (cents) or use a decimal type
    due_date       TEXT,
    notes          TEXT,
    created_at     TEXT NOT NULL,
    updated_at     TEXT NOT NULL
);

-- Line item table
-- MISTAKE 14: No FOREIGN KEY (invoice_id) REFERENCES invoice(id) ON DELETE CASCADE
-- MISTAKE 14: No index on invoice_id foreign key column — joins will be slow
CREATE TABLE IF NOT EXISTS line_item (
    id          TEXT PRIMARY KEY NOT NULL,
    invoice_id  TEXT NOT NULL,             -- MISTAKE 14: missing FK constraint
    description TEXT NOT NULL,
    quantity    INTEGER NOT NULL DEFAULT 1,
    unit_price  REAL NOT NULL,             -- MISTAKE 1: REAL for monetary value
    total_price REAL NOT NULL,             -- MISTAKE 1: REAL for monetary value
    created_at  TEXT NOT NULL
);

-- Payment table
-- MISTAKE 14: No FOREIGN KEY (invoice_id) REFERENCES invoice(id) ON DELETE CASCADE
-- MISTAKE 14: No index on invoice_id or status columns
CREATE TABLE IF NOT EXISTS payment (
    id           TEXT PRIMARY KEY NOT NULL,
    invoice_id   TEXT NOT NULL,            -- MISTAKE 14: missing FK constraint
    amount       REAL NOT NULL,            -- MISTAKE 1: REAL for monetary value
    payment_type TEXT NOT NULL,
    reference    TEXT,
    created_at   TEXT NOT NULL
);
