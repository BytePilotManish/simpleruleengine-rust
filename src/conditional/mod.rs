use crate::expression::Evaluatable;
use serde_json::{Map, Value};

pub trait Conditional: Evaluatable {}

pub struct WhenAll {
    pub elements: Vec<Box<dyn Evaluatable>>,
}

impl Evaluatable for WhenAll {
    fn evaluate(&self, fact: &Map<String, Value>) -> bool {
        self.elements.iter().all(|e| e.evaluate(fact))
    }
}

impl Conditional for WhenAll {}

pub struct WhenAny {
    pub elements: Vec<Box<dyn Evaluatable>>,
}

impl Evaluatable for WhenAny {
    fn evaluate(&self, fact: &Map<String, Value>) -> bool {
        self.elements.iter().any(|e| e.evaluate(fact))
    }
}

impl Conditional for WhenAny {}
