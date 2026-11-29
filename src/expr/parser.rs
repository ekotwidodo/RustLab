//! Recursive-descent parser supporting + - * / ^, unary signs, parentheses, and math functions.

use super::Token;
use std::collections::HashMap;

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    vars: &'a HashMap<String, f64>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&Token> {
        let t = self.tokens.get(self.pos);
        if t.is_some() { self.pos += 1; }
        t
    }

    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut left = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => { self.next(); left += self.parse_term()?; }
                Token::Minus => { self.next(); left -= self.parse_term()?; }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut left = self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => { self.next(); left *= self.parse_power()?; }
                Token::Slash => {
                    self.next();
                    let right = self.parse_power()?;
                    if right.abs() < 1e-15 { return Err("Division by zero".to_string()); }
                    left /= right;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            Ok(base.powf(self.parse_power()?))
        } else {
            Ok(base)
        }
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(Token::Minus) => { self.next(); Ok(-self.parse_unary()?) }
            Some(Token::Plus) => { self.next(); self.parse_unary() }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        match self.next().cloned() {
            Some(Token::Num(n)) => Ok(n),
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.next();
                    let arg = self.parse_expr()?;
                    if !matches!(self.next(), Some(Token::RParen)) {
                        return Err(format!("Expected ')' after function '{}'", name));
                    }
                    match name.to_ascii_lowercase().as_str() {
                        "abs" => Ok(arg.abs()),
                        "sqrt" => Ok(arg.sqrt()),
                        "log" | "log10" => Ok(arg.log10()),
                        "ln" => Ok(arg.ln()),
                        "round" => Ok(arg.round()),
                        "floor" => Ok(arg.floor()),
                        "ceil" => Ok(arg.ceil()),
                        _ => Err(format!("Unknown function '{}'", name)),
                    }
                } else {
                    self.vars.get(&name).copied().ok_or_else(|| format!("Unknown or non-numeric column '{}'", name))
                }
            }
            Some(Token::LParen) => {
                let val = self.parse_expr()?;
                if !matches!(self.next(), Some(Token::RParen)) {
                    return Err("Missing closing ')'".to_string());
                }
                Ok(val)
            }
            _ => Err("Unexpected end of expression".to_string()),
        }
    }
}

pub(crate) fn eval_tokens(tokens: &[Token], vars: &HashMap<String, f64>) -> Result<f64, String> {
    let mut parser = Parser { tokens, pos: 0, vars };
    let val = parser.parse_expr()?;
    if parser.pos != tokens.len() {
        return Err("Unexpected trailing tokens in expression.".to_string());
    }
    if val.is_nan() || val.is_infinite() {
        return Err("Result is NaN or infinite".to_string());
    }
    Ok(val)
}
