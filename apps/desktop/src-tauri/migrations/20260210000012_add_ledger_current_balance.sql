-- Add current balance tracking to ledgers for posting engine
-- Phase 1.1: Double-Entry Posting Engine

ALTER TABLE ledgers ADD COLUMN current_balance REAL NOT NULL DEFAULT 0.0;
ALTER TABLE ledgers ADD COLUMN last_posted_at TEXT;

-- Initialize current_balance with opening_balance for existing ledgers
UPDATE ledgers SET current_balance = opening_balance WHERE current_balance = 0.0;
