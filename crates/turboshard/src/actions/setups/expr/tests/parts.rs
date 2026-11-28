//! The pieces of a context, evaluated on their own.

use bolero::check;
use github_actions_expressions::Expr;

use super::support::Docs;
use crate::actions::setups::expr::eval::Evaluator;
use crate::actions::setups::expr::{ExprError, Value};

#[test]
fn a_name_an_index_and_a_star_evaluate_alone_without_a_context() {
    check!()
        .with_generator(0_usize..3)
        .exhaustive()
        .for_each(|pick| {
            let text = ["github.sha", "github[0]", "github.*"];
            let parsed = Expr::parse(text.get(*pick).copied().unwrap_or("a"))?;
            let parts = match &parsed.inner {
                Expr::Context(context) => context.parts.as_slice(),
                _ => &[],
            };
            let docs = Docs::empty();
            let evaluator = Evaluator {
                context: docs.context(),
            };
            let part = parts.get(usize::from(*pick != 0));
            let value = part.map(|part| evaluator.eval(part));
            let right = match (pick, value) {
                (0, Some(Ok(_))) | (1, Some(Ok(Value::Number(_)))) => true,
                (2, Some(Err(ExprError::Function { function, .. }))) => {
                    function.to_string() == "*"
                }
                _ => false,
            };
            assert!(right);
            Ok::<_, github_actions_expressions::Error>(())
        });
}
