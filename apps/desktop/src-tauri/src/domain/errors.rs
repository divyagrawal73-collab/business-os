// Domain Layer - Custom Error Types for Accounting Engine
// Phase 1.1: Double-Entry Posting Engine

use thiserror::Error;

#[derive(Error, Debug)]
pub enum AccountingError {
    #[error("Voucher {0} has already been posted and cannot be modified")]
    VoucherAlreadyPosted(String),

    #[error("Voucher is not balanced: Total Debit = {debit}, Total Credit = {credit}")]
    VoucherNotBalanced { debit: String, credit: String },

    #[error("Posted voucher {0} is immutable and cannot be {1}")]
    VoucherImmutable(String, String), // voucher_id, action (edited/deleted)

    #[error("Voucher {0} has not been posted yet")]
    VoucherNotPosted(String),

    #[error("Ledger {0} not found")]
    LedgerNotFound(String),

    #[error("Invalid amount: {0}. Amounts must be non-negative")]
    InvalidAmount(String),

    #[error("Voucher must have at least 2 entries for double-entry bookkeeping")]
    InsufficientEntries,
}

// Result type alias for cleaner code
pub type AccountingResult<T> = Result<T, AccountingError>;
