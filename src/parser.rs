//! Recursive-descent parser for the Pulse language.
//!
//! Grammar (v0.1):
//!
//! ```text
//! program    := (global | block)*
//! global     := ident value EOL
//! block      := ("inst" | "track") ident "{" param* "}"
//!             | ("stage" | "visual") "{" param* "}"
//! param      := ident value EOL
//! value      := expr | "<-" expr
//! expr       := expr ("+"|"-") expr | expr ("*"|"/"|"%") expr
//!             | "-" expr | ident "." ident
//!             | number | string | ident | call | list | "(" expr ")"
//! ```

use crate::ast::{BinOp, Block, Expr, Param, Program, Value};
use crate::lexer::{self, Error, Tok, Token};

pub fn parse(src: &str) -> Result<Program, Vec<Error>> {
    let toks = lexer::lex(src)?;
    let mut p = Parser { toks: &toks, i: 0 };
    p.program().map_err(|e| vec![e])
}

pub fn parse_with_tokens(src: &str) -> Result<Program, Vec<Error>> {
    parse(src)
}

pub struct Parser<'a> {
    toks: &'a [Token],
    i: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &Tok {
        &self.toks[self.i].tok
    }

    fn line(&self) -> usize {
        self.toks[self.i].line
    }

    fn advance(&mut self) -> Tok {
        let t = self.toks[self.i].tok.clone();
        if self.i + 1 < self.toks.len() {
            self.i += 1;
        }
        t
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), Tok::Newline) {
            self.advance();
        }
    }

    fn err<T>(&self, msg: impl Into<String>) -> Result<T, Error> {
        Err(Error::new(self.line(), msg))
    }

    fn expect_ident(&mut self) -> Result<String, Error> {
        match self.peek().clone() {
            Tok::Ident(s) => {
                self.advance();
                Ok(s)
            }
            other => self.err(format!("expected a name, found {}", other.describe())),
        }
    }

    fn program(&mut self) -> Result<Program, Error> {
        let mut prog = Program::default();
        self.skip_newlines();
        while !matches!(self.peek(), Tok::Eof) {
            let line = self.line();
            let key = self.expect_ident()?;
            match key.as_str() {
                "inst" | "track" => {
                    let name = self.expect_ident()?;
                    let params = self.block_body()?;
                    let block = Block { name, line, params };
                    if key == "inst" {
                        prog.insts.push(block);
                    } else {
                        prog.tracks.push(block);
                    }
                }
                "stage" | "visual" => {
                    if prog.stage.is_some() {
                        return self.err("only one `stage` block is allowed");
                    }
                    let params = self.block_body()?;
                    prog.stage = Some(Block {
                        name: "stage".into(),
                        line,
                        params,
                    });
                }
                "arrange" => {
                    if prog.arrange.is_some() {
                        return self.err("only one `arrange` block is allowed");
                    }
                    let params = self.block_body()?;
                    prog.arrange = Some(Block {
                        name: "arrange".into(),
                        line,
                        params,
                    });
                }
                "automate" | "automation" => {
                    if prog.automate.is_some() {
                        return self.err("only one `automate` block is allowed");
                    }
                    let params = self.block_body()?;
                    prog.automate = Some(Block {
                        name: "automate".into(),
                        line,
                        params,
                    });
                }
                _ => {
                    let value = self.value_after_key(&key)?;
                    prog.globals.push(Param { key, line, value });
                    self.end_stmt()?;
                }
            }
            self.skip_newlines();
        }
        Ok(prog)
    }

    fn block_body(&mut self) -> Result<Vec<Param>, Error> {
        if !matches!(self.peek(), Tok::LBrace) {
            return self.err(format!(
                "expected `{{` to open a block, found {}",
                self.peek().describe()
            ));
        }
        self.advance();
        self.skip_newlines();
        let mut params = Vec::new();
        while !matches!(self.peek(), Tok::RBrace) {
            if matches!(self.peek(), Tok::Eof) {
                return self.err("unclosed block: expected `}`");
            }
            let line = self.line();
            let key = self.expect_ident()?;
            let value = self.value_after_key(&key)?;
            params.push(Param { key, line, value });
            self.end_stmt()?;
            self.skip_newlines();
        }
        self.advance(); // `}`
        Ok(params)
    }

    fn value(&mut self) -> Result<Value, Error> {
        if matches!(self.peek(), Tok::Arrow) {
            self.advance();
            let e = self.expr()?;
            Ok(Value::Signal(e))
        } else {
            let e = self.expr()?;
            Ok(Value::Const(e))
        }
    }

    /// `euclid(4, 16)` reads as a call even though the parser already consumed
    /// `euclid` as the parameter name. Only known call-style parameters are
    /// treated this way, so `x (1 + 2) * 3` still parses as arithmetic.
    fn value_after_key(&mut self, key: &str) -> Result<Value, Error> {
        const CALLABLE: &[&str] = &["euclid"];
        if CALLABLE.contains(&key) && matches!(self.peek(), Tok::LParen) {
            let args = self.args()?;
            return Ok(Value::Const(Expr::Call(key.to_string(), args)));
        }
        self.value()
    }

    fn args(&mut self) -> Result<Vec<Expr>, Error> {
        if !matches!(self.peek(), Tok::LParen) {
            return self.err(format!("expected `(`, found {}", self.peek().describe()));
        }
        self.advance();
        let mut args = Vec::new();
        self.skip_newlines();
        if matches!(self.peek(), Tok::RParen) {
            self.advance();
            return Ok(args);
        }
        loop {
            args.push(self.expr()?);
            match self.peek() {
                Tok::Comma => {
                    self.advance();
                    self.skip_newlines();
                }
                Tok::RParen => {
                    self.advance();
                    break;
                }
                Tok::Newline => self.skip_newlines(),
                other => {
                    return self.err(format!("expected `,` or `)`, found {}", other.describe()));
                }
            }
        }
        Ok(args)
    }

    fn end_stmt(&mut self) -> Result<(), Error> {
        match self.peek() {
            Tok::Newline | Tok::Eof | Tok::RBrace => {
                if matches!(self.peek(), Tok::Newline) {
                    self.advance();
                }
                Ok(())
            }
            other => self.err(format!("expected end of line, found {}", other.describe())),
        }
    }

    fn expr(&mut self) -> Result<Expr, Error> {
        self.additive()
    }

    fn additive(&mut self) -> Result<Expr, Error> {
        let mut lhs = self.multiplicative()?;
        loop {
            let op = match self.peek() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let rhs = self.multiplicative()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn multiplicative(&mut self) -> Result<Expr, Error> {
        let mut lhs = self.unary()?;
        loop {
            let op = match self.peek() {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let rhs = self.unary()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        if matches!(self.peek(), Tok::Minus) {
            self.advance();
            let e = self.unary()?;
            return Ok(Expr::Neg(Box::new(e)));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, Error> {
        let mut e = self.atom()?;
        while matches!(self.peek(), Tok::Dot) {
            self.advance();
            let field = self.expect_ident()?;
            match e {
                Expr::Sym(name) => {
                    e = Expr::Member(name, field);
                }
                other => {
                    return self.err(format!("`{other}` is not a voice, cannot read `.{field}`"));
                }
            }
        }
        Ok(e)
    }

    fn atom(&mut self) -> Result<Expr, Error> {
        match self.peek().clone() {
            Tok::Num(n) => {
                self.advance();
                Ok(Expr::Num(n))
            }
            Tok::Str(s) => {
                self.advance();
                Ok(Expr::Str(s))
            }
            Tok::Ident(name) => {
                self.advance();
                if matches!(self.peek(), Tok::LParen) {
                    let args = self.args()?;
                    Ok(Expr::Call(name, args))
                } else {
                    Ok(Expr::Sym(name))
                }
            }
            Tok::LParen => {
                self.advance();
                self.skip_newlines();
                let e = self.expr()?;
                self.skip_newlines();
                if !matches!(self.peek(), Tok::RParen) {
                    return self.err(format!("expected `)`, found {}", self.peek().describe()));
                }
                self.advance();
                Ok(e)
            }
            Tok::LBracket => {
                self.advance();
                self.skip_newlines();
                let mut items = Vec::new();
                if matches!(self.peek(), Tok::RBracket) {
                    self.advance();
                    return Ok(Expr::List(items));
                }
                loop {
                    items.push(self.expr()?);
                    match self.peek() {
                        Tok::Comma => {
                            self.advance();
                            self.skip_newlines();
                        }
                        Tok::RBracket => {
                            self.advance();
                            break;
                        }
                        Tok::Newline => self.skip_newlines(),
                        other => {
                            return self.err(format!(
                                "expected `,` or `]` in list, found {}",
                                other.describe()
                            ));
                        }
                    }
                }
                Ok(Expr::List(items))
            }
            other => self.err(format!("expected a value, found {}", other.describe())),
        }
    }
}

/// Renders errors with the offending source line and a caret.
pub fn render_diagnostics(src: &str, errs: &[Error]) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = String::new();
    for e in errs {
        out.push_str(&format!("error: {} (line {})\n", e.msg, e.line));
        if e.line >= 1 && e.line <= lines.len() {
            let text = lines[e.line - 1];
            out.push_str(&format!("  {} | {}\n", e.line, text));
            out.push_str(&format!(
                "  {} | {}\n",
                " ".repeat(e.line.to_string().len()),
                "^"
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_globals_and_blocks() {
        let src = r#"
bpm 132
seed 7
track kick {
  seq "x...x...x...x..."
  gain 0.9
}
inst lead {
  osc saw
  cutoff 1200
}
stage {
  shader tunnel
  hue <- kick.amp * 0.5
}
"#;
        let p = parse(src).unwrap();
        assert_eq!(p.globals.len(), 2);
        assert_eq!(p.tracks.len(), 1);
        assert_eq!(p.insts.len(), 1);
        assert_eq!(p.tracks[0].name, "kick");
        let stage = p.stage.unwrap();
        assert!(matches!(stage.params[1].value, Value::Signal(_)));
    }

    #[test]
    fn precedence_and_fraction() {
        let p = parse("x 1 + 2 * 3").unwrap();
        match &p.globals[0].value {
            Value::Const(Expr::Bin(BinOp::Add, lhs, _)) => {
                assert!(matches!(**lhs, Expr::Num(1.0)));
            }
            other => panic!("unexpected {other:?}"),
        }
        let p = parse("x (1 + 2) * 3").unwrap();
        match &p.globals[0].value {
            Value::Const(Expr::Bin(BinOp::Mul, _, _)) => {}
            other => panic!("unexpected {other:?}"),
        }
        let p = parse("step 1/16").unwrap();
        match &p.globals[0].value {
            Value::Const(Expr::Bin(BinOp::Div, _, _)) => {}
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn errors_point_at_the_line() {
        let err = parse("track a {\n  gain\n}").unwrap_err();
        assert_eq!(err[0].line, 2, "{err:?}");
        let err = parse("track a {\n  gain 1 2\n}").unwrap_err();
        assert_eq!(err[0].line, 2);
    }

    #[test]
    fn call_and_list() {
        let p = parse("track a {\n euclid(3, 8, 1)\n chord [0, 4, 7]\n}").unwrap();
        assert!(matches!(
            p.tracks[0].params[0].value,
            Value::Const(Expr::Call(..))
        ));
        assert!(matches!(
            p.tracks[0].params[1].value,
            Value::Const(Expr::List(..))
        ));
    }
}
