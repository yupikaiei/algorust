//! Live signal evaluation: turns `voice.field` expressions into numbers.

use crate::ast::Expr;

#[derive(Debug, Clone, Default)]
pub struct SignalEnv {
    pub time: f64,
    pub bar: f64,
    pub beat: f64,
    pub bpm: f64,
    pub amps: Vec<(String, f64)>,
    pub hits: Vec<(String, f64)>,
    /// How hard the room is going, 0..1 (see `crate::crowd`).
    pub crowd: f64,
}

impl SignalEnv {
    pub fn get(&self, voice: &str, field: &str) -> Option<f64> {
        if voice == "crowd" {
            return match field {
                "energy" | "amp" => Some(self.crowd),
                "chill" => Some(1.0 - self.crowd),
                _ => None,
            };
        }
        match field {
            "amp" | "level" => self.amps.iter().find(|(n, _)| n == voice).map(|(_, v)| *v),
            "hit" | "trig" => self.hits.iter().find(|(n, _)| n == voice).map(|(_, v)| *v),
            _ => None,
        }
    }

    /// Fields `voice.<name>` that signals understand, for error messages.
    pub fn fields() -> &'static [&'static str] {
        &["amp", "hit", "crowd.energy", "crowd.chill"]
    }
}

pub fn eval(e: &Expr, env: &SignalEnv) -> Result<f64, String> {
    match e {
        Expr::Num(n) => Ok(*n),
        Expr::Neg(inner) => Ok(-eval(inner, env)?),
        Expr::Bin(op, a, b) => {
            let a = eval(a, env)?;
            let b = eval(b, env)?;
            match op {
                crate::ast::BinOp::Add => Ok(a + b),
                crate::ast::BinOp::Sub => Ok(a - b),
                crate::ast::BinOp::Mul => Ok(a * b),
                crate::ast::BinOp::Div => {
                    if b.abs() < f64::EPSILON {
                        Ok(0.0)
                    } else {
                        Ok(a / b)
                    }
                }
                crate::ast::BinOp::Mod => {
                    if b.abs() < f64::EPSILON {
                        Ok(0.0)
                    } else {
                        Ok(a.rem_euclid(b))
                    }
                }
            }
        }
        Expr::Call(name, args) => {
            let v: Result<Vec<f64>, String> = args.iter().map(|a| eval(a, env)).collect();
            let v = v?;
            match (name.as_str(), v.len()) {
                ("sin", 1) => Ok(v[0].sin()),
                ("cos", 1) => Ok(v[0].cos()),
                ("tanh", 1) => Ok(v[0].tanh()),
                ("abs", 1) => Ok(v[0].abs()),
                ("floor", 1) => Ok(v[0].floor()),
                ("fract", 1) => Ok(v[0].fract()),
                ("min", 2) => Ok(v[0].min(v[1])),
                ("max", 2) => Ok(v[0].max(v[1])),
                ("pow", 2) => Ok(v[0].powf(v[1])),
                ("nz", 1) => Ok(hash_noise(v[0])),
                (n, _) => Err(format!(
                    "`{n}()` is not a signal function (try sin, cos, tanh, abs, floor, fract, min, max, pow, nz)"
                )),
            }
        }
        Expr::Member(voice, field) => env.get(voice, field).ok_or_else(|| {
            format!(
                "unknown signal `{voice}.{field}` — available: amp and hit for each track, \
                 crowd.energy and crowd.chill, plus time, bar, beat, bpm, crowd"
            )
        }),
        Expr::Sym(s) => match s.as_str() {
            "time" => Ok(env.time),
            "bar" => Ok(env.bar),
            "beat" => Ok(env.beat),
            "bpm" => Ok(env.bpm),
            "crowd" => Ok(env.crowd),
            "tau" => Ok(std::f64::consts::TAU),
            "pi" => Ok(std::f64::consts::PI),
            other => Err(format!(
                "`{other}` is not a signal — use a number, a math function, or a voice field"
            )),
        },
        Expr::Str(s) => Err(format!("expected a number, found the string \"{s}\"")),
        Expr::List(_) => Err("expected a number, found a list".into()),
    }
}

/// Deterministic smooth-ish noise in [-1, 1] from a time argument.
pub fn hash_noise(t: f64) -> f64 {
    let x = (t * 12.9898).sin() * 43758.5453;
    (x.fract() * 2.0 - 1.0).clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser;

    fn env() -> SignalEnv {
        SignalEnv {
            time: 2.0,
            bar: 4.0,
            beat: 1.0,
            bpm: 128.0,
            amps: vec![("kick".into(), 0.5)],
            hits: vec![("kick".into(), 0.9)],
            crowd: 0.25,
        }
    }

    fn expr(src: &str) -> Expr {
        parser::parse(&format!("x {src}")).unwrap().globals[0]
            .value
            .expr()
            .clone()
    }

    #[test]
    fn reads_voice_levels() {
        assert_eq!(eval(&expr("kick.amp"), &env()).unwrap(), 0.5);
        assert_eq!(eval(&expr("kick.hit"), &env()).unwrap(), 0.9);
    }

    #[test]
    fn maths_and_time() {
        let v = eval(&expr("time + beat * 2"), &env()).unwrap();
        assert_eq!(v, 4.0);
        let v = eval(&expr("sin(0) + bar"), &env()).unwrap();
        assert_eq!(v, 4.0);
    }

    #[test]
    fn the_crowd_is_a_signal() {
        assert_eq!(eval(&expr("crowd"), &env()).unwrap(), 0.25);
        assert_eq!(eval(&expr("crowd.energy"), &env()).unwrap(), 0.25);
        assert_eq!(eval(&expr("crowd.chill"), &env()).unwrap(), 0.75);
        assert_eq!(eval(&expr("1 + crowd * 2"), &env()).unwrap(), 1.5);
    }

    #[test]
    fn unknown_signal_is_an_error() {
        let e = eval(&expr("ghost.amp"), &env()).unwrap_err();
        assert!(e.contains("unknown signal"), "{e}");
    }
}
