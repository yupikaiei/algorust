//! Syntax tree + source-level AST for the Pulse language.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

impl BinOp {
    pub fn as_str(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Str(String),
    Sym(String),
    List(Vec<Expr>),
    Call(String, Vec<Expr>),
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// `<voice>.<field>` — a live signal such as `kick.amp`.
    Member(String, String),
}

impl Expr {
    pub fn num(&self) -> Option<f64> {
        match self {
            Expr::Num(n) => Some(*n),
            Expr::Neg(inner) => inner.num().map(|v| -v),
            _ => None,
        }
    }

    /// Bare words (`saw`, `minor`) and quoted strings both read as text.
    pub fn text(&self) -> Option<&str> {
        match self {
            Expr::Str(s) | Expr::Sym(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

impl Value {
    pub fn expr(&self) -> &Expr {
        match self {
            Value::Const(e) | Value::Signal(e) => e,
        }
    }

    pub fn text(&self) -> Option<&str> {
        self.expr().text()
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num(n) => {
                if (*n - n.round()).abs() < 1e-9 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{n}")
                }
            }
            Expr::Str(s) => write!(f, "\"{s}\""),
            Expr::Sym(s) => write!(f, "{s}"),
            Expr::List(items) => {
                write!(f, "[")?;
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{it}")?;
                }
                write!(f, "]")
            }
            Expr::Call(name, args) => {
                write!(f, "{name}(")?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{a}")?;
                }
                write!(f, ")")
            }
            Expr::Neg(e) => write!(f, "-{e}"),
            Expr::Bin(op, a, b) => write!(f, "({a} {} {b})", op.as_str()),
            Expr::Member(v, field) => write!(f, "{v}.{field}"),
        }
    }
}

/// A parameter value: a constant expression, or a signal (`<-`) that is
/// evaluated 60 times a second against live engine state.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Const(Expr),
    Signal(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub key: String,
    pub line: usize,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub name: String,
    pub line: usize,
    pub params: Vec<Param>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Program {
    pub globals: Vec<Param>,
    pub insts: Vec<Block>,
    pub tracks: Vec<Block>,
    /// `arrange { bars "0-8 kick hat" }` — an explicit song structure.
    pub arrange: Option<Block>,
    /// `automate { bars "0-16 cutoff 180 -> 2400" }` — parameter moves.
    pub automate: Option<Block>,
    pub stage: Option<Block>,
}
