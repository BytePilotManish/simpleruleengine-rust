pub mod error;
pub mod token;
pub mod operator;
pub mod expression;
pub mod expression_builder;
pub mod conditional;
pub mod rulerow;
pub mod ruleset;
pub mod ruleset_score;
pub mod rule;

pub use error::Error;
pub use token::Token;
pub use operator::Operator;
pub use expression::Expression;
pub use expression_builder::ExpressionBuilder;
pub use conditional::Conditional;
pub use rulerow::RuleRow;
pub use ruleset::RuleSet;
pub use ruleset_score::RuleSetScore;
pub use rule::{RuleDecision, RuleScore};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::{NumericToken, StringToken};
    use crate::operator::{Between, In, GreaterThan, LessThan, Equal};
    use crate::conditional::WhenAll;
    use crate::expression::{Expression, Evaluatable};
    use serde_json::{json, Map};

    #[test]
    fn test_readme_example() {
        let mut fact = Map::new();
        fact.insert("cibil_score".to_string(), json!(700));
        fact.insert("marital_status".to_string(), json!("Married"));

        let cibil_expr = Expression {
            token: NumericToken("cibil_score".to_string()),
            operator: Between { floor: 650.0, ceiling: 800.0 },
        };
        let marital_expr = Expression {
            token: StringToken("marital_status".to_string()),
            operator: In(vec![json!("Married"), json!("Unspecified")]),
        };

        let row = RuleRow {
            antecedent: Box::new(WhenAll {
                elements: vec![
                    Box::new(cibil_expr),
                    Box::new(marital_expr),
                ],
            }),
            consequent: "GO".to_string(),
        };

        let ruleset = RuleSet { rows: vec![row] };
        assert_eq!(ruleset.evaluate(&fact), Some("GO".to_string()));
    }

    #[test]
    fn test_chained_rules() {
        let mut fact = Map::new();
        fact.insert("score".to_string(), json!(60));
        fact.insert("age".to_string(), json!(20));

        // Rule A: if score > 50 return "PASS"
        let rule_a = RuleSet {
            rows: vec![RuleRow {
                antecedent: Box::new(Expression {
                    token: NumericToken("score".to_string()),
                    operator: GreaterThan(50.0),
                }),
                consequent: "PASS".to_string(),
            }],
        };

        // Rule B: if RuleA == "PASS" and age > 18 return "ELIGIBLE"
        let rule_b = RuleSet {
            rows: vec![RuleRow {
                antecedent: Box::new(WhenAll {
                    elements: vec![
                        Box::new(Expression {
                            token: crate::token::RuleToken {
                                name: "rule_a_result".to_string(),
                                ruleset: rule_a,
                            },
                            operator: Equal(json!("PASS")),
                        }),
                        Box::new(Expression {
                            token: NumericToken("age".to_string()),
                            operator: GreaterThan(18.0),
                        }),
                    ],
                }),
                consequent: "ELIGIBLE".to_string(),
            }],
        };

        assert_eq!(rule_b.evaluate(&fact), Some("ELIGIBLE".to_string()));
    }

    #[test]
    fn test_expression_builder() {
        let mut fact = Map::new();
        fact.insert("score".to_string(), json!(700));

        let expr = ExpressionBuilder::new()
            .numeric_token("score")
            .between(650.0, 800.0)
            .build();

        assert!(expr.evaluate(&fact));
    }

    #[test]
    fn test_rule_score() {
        let mut fact = Map::new();
        fact.insert("points".to_string(), json!(10));

        let ruleset_1 = RuleSetScore::new(
            vec![RuleRow {
                antecedent: Box::new(Expression {
                    token: NumericToken("points".to_string()),
                    operator: GreaterThan(5.0),
                }),
                consequent: 100.0,
            }],
            0.5,
        ).unwrap();

        let ruleset_2 = RuleSetScore::new(
            vec![RuleRow {
                antecedent: Box::new(Expression {
                    token: NumericToken("points".to_string()),
                    operator: LessThan(15.0),
                }),
                consequent: 200.0,
            }],
            0.5,
        ).unwrap();

        let rulescore = RuleScore {
            rule_sets: vec![ruleset_1, ruleset_2],
        };

        // (100 * 0.5) + (200 * 0.5) = 50 + 100 = 150
        assert_eq!(rulescore.execute(&fact), 150.0);
    }
}
