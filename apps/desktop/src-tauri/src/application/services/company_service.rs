// Application Layer - Company Service

use crate::domain::Company;
use crate::infrastructure::CompanyRepository;

pub struct CompanyService {
    repository: CompanyRepository,
}

impl CompanyService {
    pub fn new(repository: CompanyRepository) -> Self {
        Self { repository }
    }

    pub async fn create_company(&self, name: String) -> Result<Company, String> {
        // Check for duplicate name
        if let Ok(Some(_)) = self.repository.find_by_name(&name).await {
            return Err(format!("Company with name '{}' already exists", name));
        }

        let company = Company::new(name);
        
        self.repository.create(&company)
            .await
            .map_err(|e| format!("Failed to create company: {}", e))?;

        Ok(company)
    }

    pub async fn get_company(&self, id: &str) -> Result<Option<Company>, String> {
        self.repository.find_by_id(id)
            .await
            .map_err(|e| format!("Failed to get company: {}", e))
    }

    pub async fn list_companies(&self) -> Result<Vec<Company>, String> {
        self.repository.list_all()
            .await
            .map_err(|e| format!("Failed to list companies: {}", e))
    }
}
