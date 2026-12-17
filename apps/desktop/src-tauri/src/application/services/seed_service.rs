// Application Layer - Seed Data Service
// Updated for Phase 1.1: Decimal precision

use crate::domain::{Company, FinancialYear, LedgerGroup, Ledger, GroupType, BalanceType};
use crate::infrastructure::{
    CompanyRepository, FinancialYearRepository, LedgerGroupRepository, LedgerRepository,
};
use chrono::NaiveDate;
use rust_decimal::Decimal;

pub struct SeedService {
    company_repo: CompanyRepository,
    fy_repo: FinancialYearRepository,
    group_repo: LedgerGroupRepository,
    ledger_repo: LedgerRepository,
}

impl SeedService {
    pub fn new(
        company_repo: CompanyRepository,
        fy_repo: FinancialYearRepository,
        group_repo: LedgerGroupRepository,
        ledger_repo: LedgerRepository,
    ) -> Self {
        Self {
            company_repo,
            fy_repo,
            group_repo,
            ledger_repo,
        }
    }

    pub async fn seed_demo_data(&self) -> Result<(), String> {
        // Check if demo company already exists
        if let Ok(Some(_)) = self.company_repo.find_by_name("Demo Company").await {
            tracing::info!("Demo company already exists, skipping seed");
            return Ok(());
        }

        tracing::info!("Creating demo company and default data...");

        // Create demo company
        let mut company = Company::new("Demo Company".to_string());
        company.legal_name = Some("Demo Company Pvt Ltd".to_string());
        company.state = Some("Maharashtra".to_string());
        
        self.company_repo.create(&company)
            .await
            .map_err(|e| format!("Failed to create demo company: {}", e))?;

        tracing::info!("✅ Created demo company: {}", company.id);

        // Create active financial year
        let fy = FinancialYear::new(
            company.id.clone(),
            NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(),
            NaiveDate::from_ymd_opt(2025, 3, 31).unwrap(),
        );

        self.fy_repo.create(&fy)
            .await
            .map_err(|e| format!("Failed to create financial year: {}", e))?;

        tracing::info!("✅ Created financial year: {}", fy.id);

        // Create default ledger groups
        let groups: Vec<(&str, GroupType, Option<String>)> = vec![
            ("Assets", GroupType::Asset, None),
            ("Current Assets", GroupType::Asset, None),
            ("Fixed Assets", GroupType::Asset, None),
            ("Liabilities", GroupType::Liability, None),
            ("Current Liabilities", GroupType::Liability, None),
            ("Income", GroupType::Income, None),
            ("Expenses", GroupType::Expense, None),
            ("Equity", GroupType::Equity, None),
        ];

        let mut group_ids = std::collections::HashMap::new();

        for (name, group_type, parent) in groups {
            let group = LedgerGroup::new(
                company.id.clone(),
                name.to_string(),
                group_type,
                parent.map(String::from),
            );
            
            let id = group.id.clone();
            
            self.group_repo.create(&group)
                .await
                .map_err(|e| format!("Failed to create ledger group '{}': {}", name, e))?;

            group_ids.insert(name, id);
            tracing::info!("✅ Created ledger group: {}", name);
        }

        // Create default ledgers
        let current_assets_id = group_ids.get("Current Assets").unwrap();

        let cash_ledger = Ledger::new(
            company.id.clone(),
            current_assets_id.clone(),
            "Cash".to_string(),
            Decimal::ZERO,
            BalanceType::Debit,
        );

        self.ledger_repo.create(&cash_ledger)
            .await
            .map_err(|e| format!("Failed to create Cash ledger: {}", e))?;

        tracing::info!("✅ Created Cash ledger");

        let bank_ledger = Ledger::new(
            company.id.clone(),
            current_assets_id.clone(),
            "Bank".to_string(),
            Decimal::ZERO,
            BalanceType::Debit,
        );

        self.ledger_repo.create(&bank_ledger)
            .await
            .map_err(|e| format!("Failed to create Bank ledger: {}", e))?;

        tracing::info!("✅ Created Bank ledger");

        tracing::info!("🎉 Demo data seeded successfully!");

        Ok(())
    }
}
