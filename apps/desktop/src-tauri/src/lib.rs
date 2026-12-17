// Tauri Application Entry Point

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Module declarations
mod domain;
mod application;
mod infrastructure;
mod interface;

use application::*;
use infrastructure::*;
use interface::commands::*;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Initialize database connection with absolute path
            let database = tauri::async_runtime::block_on(async {
                // Use app's data directory for database
                let app_dir = app.path().app_local_data_dir().unwrap();
                std::fs::create_dir_all(&app_dir).unwrap();
                
                let db_path = app_dir.join("business.db");
                let database_url = format!("sqlite:{}", db_path.display());
                
                tracing::info!("📁 Database path: {}", database_url);
                Database::new(&database_url).await.expect("Failed to initialize database")
            });

            let pool = database.get_pool().clone();

            // Initialize repositories
            let company_repo = CompanyRepository::new(pool.clone());
            let fy_repo = FinancialYearRepository::new(pool.clone());
            let group_repo = LedgerGroupRepository::new(pool.clone());
            let ledger_repo = LedgerRepository::new(pool.clone());
            let voucher_repo = VoucherRepository::new(pool.clone());
            let entry_repo = VoucherEntryRepository::new(pool.clone());
            
            // Phase 1.1 repositories
            let audit_repo = AuditLogRepository::new(pool.clone());
            let suggestion_repo = SuggestionRepository::new(pool.clone());

            // Initialize services
            let company_service = CompanyService::new(company_repo.clone());
            let ledger_service = LedgerService::new(ledger_repo.clone());
            let voucher_service = VoucherService::new(voucher_repo.clone(), entry_repo.clone());
            let seed_service = SeedService::new(
                company_repo.clone(),
                fy_repo.clone(),
                group_repo.clone(),
                ledger_repo.clone(),
            );
            
            // Phase 1.1 services
            let posting_service = VoucherPostingService::new(
                voucher_repo.clone(),
                entry_repo.clone(),
                ledger_repo.clone(),
                audit_repo.clone(),
                suggestion_repo.clone(),
            );
            let trial_balance_service = TrialBalanceService::new(ledger_repo.clone());
            let suggestion_service = SuggestionService::new(suggestion_repo.clone());

            // Seed demo data on first run
            tauri::async_runtime::block_on(async {
                if let Err(e) = seed_service.seed_demo_data().await {
                    tracing::error!("Failed to seed demo data: {}", e);
                } else {
                    tracing::info!("✅ Application initialized successfully");
                }
            });

            // Manage state
            app.manage(company_service);
            app.manage(ledger_service);
            app.manage(voucher_service);
            app.manage(posting_service);
            app.manage(trial_balance_service);
            app.manage(suggestion_service);
            app.manage(group_repo);
            app.manage(ledger_repo);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ping,
            create_company,
            list_companies,
            get_company,
            create_ledger_group,
            create_ledger,
            list_ledgers,
            list_ledger_groups,
            create_voucher,
            list_vouchers,
            // Phase 1.1 commands
            post_voucher,
            generate_trial_balance,
            suggest_ledgers,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
