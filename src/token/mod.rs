use crate::error::{Error, Result};
use serde_json::{Map, Value};

pub trait Token {
    fn name(&self) -> &str;
    fn get_value(&self, fact: &Map<String, Value>) -> Result<Value> {
        fact.get(self.name())
            .cloned()
            .ok_or_else(|| Error::TokenNotFound(self.name().to_string()))
    }
}

pub struct NumericToken(pub String);
impl Token for NumericToken {
    fn name(&self) -> &str { &self.0 }
}

pub struct StringToken(pub String);
impl Token for StringToken {
    fn name(&self) -> &str { &self.0 }
}

pub struct BooleanToken(pub String);
impl Token for BooleanToken {
    fn name(&self) -> &str { &self.0 }
}

pub struct RuleToken<T> {
    pub name: String,
    pub ruleset: crate::ruleset::RuleSet<T>,
}

impl<T: Clone + Into<Value>> Token for RuleToken<T> {
    fn name(&self) -> &str { &self.name }
    fn get_value(&self, fact: &Map<String, Value>) -> Result<Value> {
        self.ruleset.evaluate(fact)
            .map(|t| t.into())
            .ok_or_else(|| Error::TokenNotFound(self.name.clone()))
    }
}
