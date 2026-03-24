use crate::token::Token;
use crate::operator::Operator;
use serde_json::{Map, Value};

pub trait Evaluatable {
    fn evaluate(&self, fact: &Map<String, Value>) -> bool;
}

pub struct Expression<T: Token, O: Operator> {
    pub token: T,
    pub operator: O,
}

impl<T: Token, O: Operator> Evaluatable for Expression<T, O> {
    fn evaluate(&self, fact: &Map<String, Value>) -> bool {
        if let Ok(value) = self.token.get_value(fact) {
            self.operator.evaluate(&value)
        } else {
            false
        }
    }
}
