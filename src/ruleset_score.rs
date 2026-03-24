use crate::rulerow::RuleRow;
use serde_json::{Map, Value};

pub struct RuleSetScore {
    pub rows: Vec<RuleRow<f64>>,
    pub weight: f64,
}

impl RuleSetScore {
    pub fn new(rows: Vec<RuleRow<f64>>, weight: f64) -> crate::error::Result<Self> {
        if weight < 0.0 || weight > 1.0 {
            return Err(crate::error::Error::Other("Weight must be between 0 and 1".to_string()));
        }
        Ok(Self { rows, weight })
    }

    pub fn evaluate(&self, fact: &Map<String, Value>) -> f64 {
        for row in &self.rows {
            if let Ok(score) = row.evaluate(fact) {
                return score * self.weight;
            }
        }
        0.0
    }
}
