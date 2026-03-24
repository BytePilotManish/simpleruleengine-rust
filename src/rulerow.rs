use crate::expression::Evaluatable;
use crate::error::{Error, Result};
use serde_json::{Map, Value};

pub struct RuleRow<T> {
    pub antecedent: Box<dyn Evaluatable>,
    pub consequent: T,
}

impl<T: Clone> RuleRow<T> {
    pub fn evaluate(&self, fact: &Map<String, Value>) -> Result<T> {
        if self.antecedent.evaluate(fact) {
            Ok(self.consequent.clone())
        } else {
            Err(Error::RuleRowNotEvaluated)
        }
    }
}
