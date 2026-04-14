use crate::parser::{Expr, Op, Parser};
use crate::tokenizer::Tokenizer;
pub fn evaluate(input: &str) -> Result<f64, String> {
    let mut tokenizer = Tokenizer::new(input);
    let tokens = tokenizer.tokenize()?;

    let mut parser = Parser::new(tokens);
    let ast = parser.parse()?;

    eval_expr(&ast)
}

fn eval_expr(expr: &Expr) -> Result<f64, String> {
    match expr {
        Expr::Number(n) => Ok(*n),
        Expr::Binary { op, left, right } => {
            let left_val = eval_expr(left)?;
            let right_val = eval_expr(right)?;

            match op {
                Op::Add => Ok(left_val + right_val),
                Op::Sub => Ok(left_val - right_val),
                Op::Mul => Ok(left_val * right_val),
                Op::Div => {
                    if right_val == 0.0 {
                        Err("Division by zero".to_string())
                    } else {
                        Ok(left_val / right_val)
                    }
                }
            }
        }
    }
}
