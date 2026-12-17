// Domain Layer - Enums for type safety

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum GroupType {
    Asset,
    Liability,
    Income,
    Expense,
    Equity,
}

impl GroupType {
    pub fn as_str(&self) -> &'static str {
        match self {
            GroupType::Asset => "Asset",
            GroupType::Liability => "Liability",
            GroupType::Income => "Income",
            GroupType::Expense => "Expense",
            GroupType::Equity => "Equity",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Asset" => Some(GroupType::Asset),
            "Liability" => Some(GroupType::Liability),
            "Income" => Some(GroupType::Income),
            "Expense" => Some(GroupType::Expense),
            "Equity" => Some(GroupType::Equity),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum VoucherType {
    Journal,
    Payment,
    Receipt,
    Sales,
    Purchase,
}

impl VoucherType {
    pub fn as_str(&self) -> &'static str {
        match self {
            VoucherType::Journal => "Journal",
            VoucherType::Payment => "Payment",
            VoucherType::Receipt => "Receipt",
            VoucherType::Sales => "Sales",
            VoucherType::Purchase => "Purchase",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Journal" => Some(VoucherType::Journal),
            "Payment" => Some(VoucherType::Payment),
            "Receipt" => Some(VoucherType::Receipt),
            "Sales" => Some(VoucherType::Sales),
            "Purchase" => Some(VoucherType::Purchase),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum BalanceType {
    Debit,
    Credit,
}

impl BalanceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            BalanceType::Debit => "Debit",
            BalanceType::Credit => "Credit",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Debit" => Some(BalanceType::Debit),
            "Credit" => Some(BalanceType::Credit),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaxType {
    CGST,
    SGST,
    IGST,
    TDS,
    TCS,
    Other,
}

impl TaxType {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaxType::CGST => "CGST",
            TaxType::SGST => "SGST",
            TaxType::IGST => "IGST",
            TaxType::TDS => "TDS",
            TaxType::TCS => "TCS",
            TaxType::Other => "Other",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "CGST" => Some(TaxType::CGST),
            "SGST" => Some(TaxType::SGST),
            "IGST" => Some(TaxType::IGST),
            "TDS" => Some(TaxType::TDS),
            "TCS" => Some(TaxType::TCS),
            "Other" => Some(TaxType::Other),
            _ => None,
        }
    }
}
