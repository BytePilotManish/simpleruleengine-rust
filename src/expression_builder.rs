use crate::token::{Token, NumericToken, StringToken};
use crate::operator::{Operator, GreaterThan, GreaterThanEqual, LessThan, LessThanEqual, Between, In};
use crate::expression::Expression;
// use serde_json::json;

pub struct ExpressionBuilder {
    token: Option<Box<dyn Token>>,
    operator: Option<Box<dyn Operator>>,
}

impl ExpressionBuilder {
    pub fn new() -> Self {
        Self { token: None, operator: None }
    }

    pub fn numeric_token(mut self, name: &str) -> Self {
        self.token = Some(Box::new(NumericToken(name.to_string())));
        self
    }

    pub fn string_token(mut self, name: &str) -> Self {
        self.token = Some(Box::new(StringToken(name.to_string())));
        self
    }

    pub fn greater_than(mut self, value: f64) -> Self {
        self.operator = Some(Box::new(GreaterThan(value)));
        self
    }

    pub fn greater_than_equal(mut self, value: f64) -> Self {
        self.operator = Some(Box::new(GreaterThanEqual(value)));
        self
    }
    pub fn less_than(mut self, value: f64) -> Self {
        self.operator = Some(Box::new(LessThan(value)));
        self
    }

    pub fn less_than_equal(mut self, value: f64) -> Self {
        self.operator = Some(Box::new(LessThanEqual(value)));
        self
    }

    pub fn between(mut self, floor: f64, ceiling: f64) -> Self {
        self.operator = Some(Box::new(Between { floor, ceiling }));
        self
    }

    pub fn in_list(mut self, values: Vec<serde_json::Value>) -> Self {
        self.operator = Some(Box::new(In(values)));
        self
    }

    pub fn build(self) -> Expression<Box<dyn Token>, Box<dyn Operator>> {
        Expression {
            token: self.token.expect("Token must be set"),
            operator: self.operator.expect("Operator must be set"),
        }
    }
}

// Ensure Box<dyn Token> and Box<dyn Operator> implement the traits
impl Token for Box<dyn Token> {
    fn name(&self) -> &str { (**self).name() }
}

impl Operator for Box<dyn Operator> {
    fn evaluate(&self, value: &serde_json::Value) -> bool { (**self).evaluate(value) }
}
