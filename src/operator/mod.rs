use serde_json::Value;

pub trait Operator {
    fn evaluate(&self, value: &Value) -> bool;
}

pub struct Equal(pub Value);
impl Operator for Equal {
    fn evaluate(&self, value: &Value) -> bool {
        value == &self.0
    }
}

pub struct Between {
    pub floor: f64,
    pub ceiling: f64,
}
impl Operator for Between {
    fn evaluate(&self, value: &Value) -> bool {
        if let Some(n) = value.as_f64() {
            n >= self.floor && n <= self.ceiling
        } else {
            false
        }
    }
}

pub struct In(pub Vec<Value>);
impl Operator for In {
    fn evaluate(&self, value: &Value) -> bool {
        self.0.contains(value)
    }
}

pub struct GreaterThan(pub f64);
impl Operator for GreaterThan {
    fn evaluate(&self, value: &Value) -> bool {
        value.as_f64().map_or(false, |n| n > self.0)
    }
}

pub struct GreaterThanEqual(pub f64);
impl Operator for GreaterThanEqual {
    fn evaluate(&self, value: &Value) -> bool {
        value.as_f64().map_or(false, |n| n >= self.0)
    }
}

pub struct LessThan(pub f64);
impl Operator for LessThan {
    fn evaluate(&self, value: &Value) -> bool {
        value.as_f64().map_or(false, |n| n < self.0)
    }
}

pub struct LessThanEqual(pub f64);
impl Operator for LessThanEqual {
    fn evaluate(&self, value: &Value) -> bool {
        value.as_f64().map_or(false, |n| n <= self.0)
    }
}

pub struct NotEqual(pub Value);
impl Operator for NotEqual {
    fn evaluate(&self, value: &Value) -> bool {
        value != &self.0
    }
}

pub struct NotIn(pub Vec<Value>);
impl Operator for NotIn {
    fn evaluate(&self, value: &Value) -> bool {
        !self.0.contains(value)
    }
}

pub struct BooleanOperator(pub bool);
impl Operator for BooleanOperator {
    fn evaluate(&self, value: &Value) -> bool {
        value.as_bool().map_or(false, |b| b == self.0)
    }
}
