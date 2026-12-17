// Interface Layer - Company Commands

use tauri::State;
use crate::application::CompanyService;
use crate::domain::Company;

#[tauri::command]
pub async fn create_company(
    name: String,
    service: State<'_, CompanyService>,
) -> Result<Company, String> {
    service.create_company(name).await
}

#[tauri::command]
pub async fn list_companies(
    service: State<'_, CompanyService>,
) -> Result<Vec<Company>, String> {
    service.list_companies().await
}

#[tauri::command]
pub async fn get_company(
    id: String,
    service: State<'_, CompanyService>,
) -> Result<Option<Company>, String> {
    service.get_company(&id).await
}
