use crate::ruleset::RuleSet;
use crate::ruleset_score::RuleSetScore;
use serde_json::{Map, Value};

pub struct RuleDecision<T> {
    pub rule_sets: Vec<RuleSet<T>>,
}

impl<T: Clone> RuleDecision<T> {
    pub fn execute(&self, fact: &Map<String, Value>) -> Option<T> {
        let mut last_result = None;
        for rule_set in &self.rule_sets {
            if let Some(result) = rule_set.evaluate(fact) {
                last_result = Some(result);
            }
        }
        last_result
    }
}

pub struct RuleScore {
    pub rule_sets: Vec<RuleSetScore>,
}

impl RuleScore {
    pub fn execute(&self, fact: &Map<String, Value>) -> f64 {
        let mut total_score = 0.0;
        for rule_set in &self.rule_sets {
            total_score += rule_set.evaluate(fact);
        }
        total_score
    }
}
