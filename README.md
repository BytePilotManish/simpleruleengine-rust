# Simple Rule Engine (Rust Edition)

![Logo](images/logo.png)

A __lightweight__, __blazingly fast__, and __memory-safe__ rule engine for Rust. Define complex business logic declaratively and evaluate it with high performance.

## Key Features

- **🚀 Performance**: Built with Rust for zero-cost abstractions and high-speed rule evaluation.
- **🛡️ Safety**: Leverages Rust's ownership and type system to prevent common runtime errors.
- **🔗 Chained Rules**: Evaluation of one rule can seamlessly refer to the result of another.
- **📊 Scoring & Decisions**: Support for both discrete decision matrices and weighted scoring sets.
- **🛠️ Fluent API**: Clean, chainable `ExpressionBuilder` for intuitive rule construction.
- **📦 Serializable**: Fully compatible with `serde` for JSON-based rule declarations.

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
simpleruleengine = { path = "../simpleruleengine" } # Or from crates.io once published
serde_json = "1.0"
```

### Example: Decision Logic

```rust
use simpleruleengine::{Expression, RuleRow, RuleSet, ExpressionBuilder};
use serde_json::{json, Map};

fn main() {
    // 1. Define your input fact
    let mut fact = Map::new();
    fact.insert("cibil_score".to_string(), json!(700));
    fact.insert("marital_status".to_string(), json!("Married"));

    // 2. Build expressions fluently
    let cibil_expr = ExpressionBuilder::new()
        .numeric_token("cibil_score")
        .between(650.0, 800.0)
        .build();

    let status_expr = ExpressionBuilder::new()
        .string_token("marital_status")
        .in_list(vec![json!("Married"), json!("Unspecified")])
        .build();

    // 3. Create a rule row (Condition -> Outcome)
    let row = RuleRow {
        antecedent: Box::new(simpleruleengine::conditional::WhenAll {
            elements: vec![Box::new(cibil_expr), Box::new(status_expr)],
        }),
        consequent: "GO".to_string(),
    };

    // 4. Evaluation
    let ruleset = RuleSet { rows: vec![row] };
    match ruleset.evaluate(&fact) {
        Some(decision) => println!("Decision: {}", decision), // Output: Decision: GO
        None => println!("No rule matched."),
    }
}
```

## Visualizing Logic

### Decision Matrix Logic
The engine evaluates conditions in a structured flow, ensuring that outcomes are reached safely and predictably.
![Decision Rule](images/decision_rule.png)

### Scoring & Weighted Evaluation
Calculate complex scores by aggregating multiple rule sets with specific weights.
![Score Rule](images/score_rule.png)

## Installation & Testing

To run the built-in verification suite:

```bash
cargo test
```

## License

This project is licensed under the MIT License.
