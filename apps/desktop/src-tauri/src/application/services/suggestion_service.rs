// Application Layer - AI Suggestion Service
// Phase 1.1: Local keyword-based ledger suggestions

use crate::infrastructure::SuggestionRepository;

pub struct SuggestionService {
    suggestion_repo: SuggestionRepository,
}

impl SuggestionService {
    pub fn new(suggestion_repo: SuggestionRepository) -> Self {
        Self { suggestion_repo }
    }

    /// Get ledger suggestions based on narration text
    pub async fn suggest_ledgers(
        &self,
        company_id: &str,
        narration: &str,
    ) -> Result<Vec<LedgerSuggestion>, String> {
        // Extract keywords from narration
        let keywords = Self::extract_keywords(narration);

        if keywords.is_empty() {
            return Ok(Vec::new());
        }

        // Get suggestions for the first significant keyword
        let primary_keyword = &keywords[0];
        
        let suggestions = self
            .suggestion_repo
            .get_fuzzy_suggestions(company_id, primary_keyword)
            .await
            .map_err(|e| format!("Failed to fetch suggestions: {}", e))?;

        Ok(suggestions
            .into_iter()
            .map(|s| LedgerSuggestion {
                ledger_id: s.ledger_id,
                ledger_name: s.ledger_name,
                confidence: Self::calculate_confidence(s.frequency),
            })
            .collect())
    }

    /// Calculate confidence score based on frequency
    fn calculate_confidence(frequency: i32) -> f32 {
        // Simple linear scaling: 1 use = 10%, capped at 100%
        (frequency as f32 * 0.1).min(1.0)
    }

    /// Extract meaningful keywords from text
    fn extract_keywords(text: &str) -> Vec<String> {
        text.to_lowercase()
            .split_whitespace()
            .filter(|word| word.len() > 3)
            .map(|word| {
                word.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_string()
            })
            .filter(|word| !word.is_empty())
            .collect()
    }
}

#[derive(Debug)]
pub struct LedgerSuggestion {
    pub ledger_id: String,
    pub ledger_name: String,
    pub confidence: f32,
}
