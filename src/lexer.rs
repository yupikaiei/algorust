//! Tokenizer for the Pulse live-coding language.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Num(f64),
    Str(String),
    LBrace,
    RBrace,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Arrow,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Dot,
    Newline,
    Eof,
}

impl Tok {
    pub fn describe(&self) -> String {
        match self {
            Tok::Ident(s) => format!("`{s}`"),
            Tok::Num(n) => format!("`{n}`"),
            Tok::Str(_) => "a string".into(),
            Tok::LBrace => "`{`".into(),
            Tok::RBrace => "`}`".into(),
            Tok::LParen => "`(`".into(),
            Tok::RParen => "`)`".into(),
            Tok::LBracket => "`[`".into(),
            Tok::RBracket => "`]`".into(),
            Tok::Comma => "`,`".into(),
            Tok::Arrow => "`<-`".into(),
            Tok::Plus => "`+`".into(),
            Tok::Minus => "`-`".into(),
            Tok::Star => "`*`".into(),
            Tok::Slash => "`/`".into(),
            Tok::Percent => "`%`".into(),
            Tok::Dot => "`.`".into(),
            Tok::Newline => "end of line".into(),
            Tok::Eof => "end of file".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub line: usize,
    pub msg: String,
}

impl Error {
    pub fn new(line: usize, msg: impl Into<String>) -> Self {
        Self {
            line,
            msg: msg.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.msg)
    }
}

impl std::error::Error for Error {}

pub fn lex(src: &str) -> Result<Vec<Token>, Vec<Error>> {
    let bytes: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut out = Vec::new();
    let mut errors = Vec::new();

    while i < bytes.len() {
        let c = bytes[i];
        match c {
            '\n' => {
                out.push(Token {
                    tok: Tok::Newline,
                    line,
                });
                line += 1;
                i += 1;
            }
            ' ' | '\t' | '\r' | ';' => {
                if c == ';' {
                    out.push(Token {
                        tok: Tok::Newline,
                        line,
                    });
                }
                i += 1;
            }
            '#' => {
                while i < bytes.len() && bytes[i] != '\n' {
                    i += 1;
                }
            }
            '/' if i + 1 < bytes.len() && bytes[i + 1] == '/' => {
                while i < bytes.len() && bytes[i] != '\n' {
                    i += 1;
                }
            }
            '{' => {
                out.push(Token {
                    tok: Tok::LBrace,
                    line,
                });
                i += 1;
            }
            '}' => {
                out.push(Token {
                    tok: Tok::RBrace,
                    line,
                });
                i += 1;
            }
            '(' => {
                out.push(Token {
                    tok: Tok::LParen,
                    line,
                });
                i += 1;
            }
            ')' => {
                out.push(Token {
                    tok: Tok::RParen,
                    line,
                });
                i += 1;
            }
            '[' => {
                out.push(Token {
                    tok: Tok::LBracket,
                    line,
                });
                i += 1;
            }
            ']' => {
                out.push(Token {
                    tok: Tok::RBracket,
                    line,
                });
                i += 1;
            }
            ',' => {
                out.push(Token {
                    tok: Tok::Comma,
                    line,
                });
                i += 1;
            }
            '+' => {
                out.push(Token {
                    tok: Tok::Plus,
                    line,
                });
                i += 1;
            }
            '-' => {
                out.push(Token {
                    tok: Tok::Minus,
                    line,
                });
                i += 1;
            }
            '*' => {
                out.push(Token {
                    tok: Tok::Star,
                    line,
                });
                i += 1;
            }
            '/' => {
                out.push(Token {
                    tok: Tok::Slash,
                    line,
                });
                i += 1;
            }
            '%' => {
                out.push(Token {
                    tok: Tok::Percent,
                    line,
                });
                i += 1;
            }
            '.' => {
                // A leading dot before a digit is a decimal number (e.g. `.5`),
                // otherwise it is member access.
                if i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() {
                    let (n, used) = scan_number(&bytes[i..]);
                    out.push(Token {
                        tok: Tok::Num(n),
                        line,
                    });
                    i += used;
                } else {
                    out.push(Token {
                        tok: Tok::Dot,
                        line,
                    });
                    i += 1;
                }
            }
            '<' => {
                if i + 1 < bytes.len() && bytes[i + 1] == '-' {
                    out.push(Token {
                        tok: Tok::Arrow,
                        line,
                    });
                    i += 2;
                } else {
                    errors.push(Error::new(
                        line,
                        "unexpected `<` (did you mean `<-` for a signal?)",
                    ));
                    i += 1;
                }
            }
            '"' => {
                let start_line = line;
                i += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < bytes.len() {
                    let ch = bytes[i];
                    if ch == '"' {
                        closed = true;
                        i += 1;
                        break;
                    }
                    if ch == '\n' {
                        break;
                    }
                    if ch == '\\' && i + 1 < bytes.len() {
                        let esc = bytes[i + 1];
                        match esc {
                            'n' => s.push('\n'),
                            't' => s.push('\t'),
                            '"' => s.push('"'),
                            '\\' => s.push('\\'),
                            other => {
                                s.push('\\');
                                s.push(other);
                            }
                        }
                        i += 2;
                        continue;
                    }
                    s.push(ch);
                    i += 1;
                }
                if !closed {
                    errors.push(Error::new(start_line, "unterminated string"));
                }
                out.push(Token {
                    tok: Tok::Str(s),
                    line: start_line,
                });
            }
            c if c.is_ascii_digit() => {
                let (n, used) = scan_number(&bytes[i..]);
                out.push(Token {
                    tok: Tok::Num(n),
                    line,
                });
                i += used;
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut s = String::new();
                while i < bytes.len() && (bytes[i].is_alphanumeric() || bytes[i] == '_') {
                    s.push(bytes[i]);
                    i += 1;
                }
                out.push(Token {
                    tok: Tok::Ident(s),
                    line,
                });
            }
            other => {
                errors.push(Error::new(line, format!("unexpected character `{other}`")));
                i += 1;
            }
        }
    }

    out.push(Token {
        tok: Tok::Eof,
        line,
    });
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

fn scan_number(chars: &[char]) -> (f64, usize) {
    let mut s = String::new();
    let mut i = 0;
    while i < chars.len() && chars[i].is_ascii_digit() {
        s.push(chars[i]);
        i += 1;
    }
    if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
        s.push('.');
        i += 1;
        while i < chars.len() && chars[i].is_ascii_digit() {
            s.push(chars[i]);
            i += 1;
        }
    }
    (s.parse().unwrap_or(0.0), i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexes_a_track() {
        let toks = lex("track kick {\n  seq \"x.x.\"\n  gain 0.9\n}").unwrap();
        assert!(toks.iter().any(|t| t.tok == Tok::Ident("kick".into())));
        assert!(toks.iter().any(|t| t.tok == Tok::Str("x.x.".into())));
        assert!(toks.iter().any(|t| t.tok == Tok::Num(0.9)));
    }

    #[test]
    fn arrow_and_comments() {
        let toks = lex("# hi\nhue <- 0.5 // trailing").unwrap();
        assert!(toks.iter().any(|t| t.tok == Tok::Arrow));
        assert!(toks.iter().any(|t| t.tok == Tok::Num(0.5)));
    }

    #[test]
    fn reports_errors_with_lines() {
        let err = lex("a\nb < 3").unwrap_err();
        assert_eq!(err[0].line, 2);
    }

    #[test]
    fn fraction_is_division() {
        let toks = lex("step 1/16").unwrap();
        assert_eq!(toks[1].tok, Tok::Num(1.0));
        assert_eq!(toks[2].tok, Tok::Slash);
        assert_eq!(toks[3].tok, Tok::Num(16.0));
    }
}
