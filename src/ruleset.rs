use crate::rulerow::RuleRow;
use serde_json::{Map, Value};

pub struct RuleSet<T> {
    pub rows: Vec<RuleRow<T>>,
}

impl<T: Clone> RuleSet<T> {
    pub fn evaluate(&self, fact: &Map<String, Value>) -> Option<T> {
        for row in &self.rows {
            if let Ok(result) = row.evaluate(fact) {
                return Some(result);
            }
        }
        None
    }
}
