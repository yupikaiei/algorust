//! Evaluates a `stage` block into per-frame shader uniforms.

use crate::patch::{Stage, StageValue};
use crate::signal::{self, SignalEnv};

/// Numeric stage parameters: name, default, min, max.
pub const NUMERIC: &[(&str, f64, f64, f64)] = &[
    ("hue", 0.55, 0.0, 1.0),
    ("sat", 0.80, 0.0, 1.0),
    ("bright", 0.65, 0.0, 2.0),
    ("speed", 1.0, 0.0, 8.0),
    ("zoom", 1.0, 0.05, 8.0),
    ("warp", 0.5, 0.0, 4.0),
    ("glow", 0.45, 0.0, 2.0),
    ("grain", 0.15, 0.0, 1.0),
    ("flash", 0.0, 0.0, 1.0),
    ("spin", 0.0, -8.0, 8.0),
    ("size", 1.0, 0.05, 8.0),
    ("bloom", 0.55, 0.0, 3.0),
    ("trails", 0.32, 0.0, 0.97),
    ("glitch", 0.10, 0.0, 1.0),
    ("aberration", 0.25, 0.0, 2.0),
    ("scan", 0.12, 0.0, 1.0),
    ("particles", 0.35, 0.0, 1.5),
    ("layer_mix", 0.0, 0.0, 1.0),
    ("overlay", 0.0, 0.0, 1.0),
];

#[derive(Debug, Clone)]
pub struct Frame {
    pub shader: String,
    pub palette: String,
    /// Optional second built-in shader rendered as an additive layer.
    pub layer: String,
    pub uniforms: Vec<(String, f64)>,
    pub errors: Vec<String>,
}

impl Frame {
    pub fn get(&self, key: &str) -> f64 {
        self.uniforms
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| *v)
            .unwrap_or(0.0)
    }
}

pub fn evaluate(stage: &Stage, env: &SignalEnv) -> Frame {
    let mut uniforms = Vec::with_capacity(NUMERIC.len());
    let mut errors = Vec::new();

    for (key, default, lo, hi) in NUMERIC {
        let mut value = *default;
        if let Some(p) = stage.params.iter().find(|p| p.key == *key) {
            match &p.value {
                StageValue::Num(n) => value = *n,
                StageValue::Route(e) => match signal::eval(e, env) {
                    Ok(v) => value = v,
                    Err(msg) => errors.push(format!("stage {}: {}", p.key, msg)),
                },
                StageValue::Text(_) => errors.push(format!("stage `{}` expects a number", p.key)),
            }
        }
        uniforms.push(((*key).to_string(), value.clamp(*lo, *hi)));
    }

    Frame {
        shader: stage.shader.clone(),
        palette: stage.palette.clone(),
        layer: stage.text("layer").unwrap_or("").to_string(),
        uniforms,
        errors,
    }
}

/// Shader names the bundled renderer understands.
pub const SHADERS: &[&str] = &[
    "tunnel", "bars", "grid", "rings", "plasma", "warp", "bulbs", "fractal", "voronoi", "march",
    "kaleido", "terrain", "glitch", "none",
];
pub const PALETTES: &[&str] = &[
    "ultraviolet",
    "acid",
    "ember",
    "ice",
    "mono",
    "rave",
    "toxic",
    "sunset",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch;

    #[test]
    fn signals_drive_uniforms() {
        let src = r#"
track kick { euclid(4, 16)
  sound kick }
stage {
  shader tunnel
  hue <- kick.amp * 2
  zoom 2.5
}
"#;
        let p = patch::compile(src).unwrap();
        let env = SignalEnv {
            time: 1.0,
            amps: vec![("kick".into(), 0.3)],
            hits: vec![],
            ..Default::default()
        };
        let f = evaluate(&p.stage, &env);
        assert!((f.get("hue") - 0.6).abs() < 1e-9);
        assert!((f.get("zoom") - 2.5).abs() < 1e-9);
        assert_eq!(f.shader, "tunnel");
        assert!(f.errors.is_empty());
    }

    #[test]
    fn bad_signal_reports_but_keeps_going() {
        let src = r#"
track kick { euclid(4, 16)
  sound kick }
stage { hue <- ghost.amp }
"#;
        let p = patch::compile(src).unwrap();
        let f = evaluate(&p.stage, &SignalEnv::default());
        assert_eq!(f.errors.len(), 1);
        assert!((f.get("hue") - 0.55).abs() < 1e-9, "falls back to default");
    }
}

#[cfg(test)]
mod post_tests {
    use super::*;
    use crate::patch;

    #[test]
    fn post_and_layer_defaults_are_exposed() {
        let src = "stage { shader tunnel }\n";
        let p = patch::compile(src).unwrap();
        let f = evaluate(&p.stage, &SignalEnv::default());
        assert!(f.get("bloom") > 0.0);
        assert!(f.get("trails") > 0.0);
        assert!(f.uniforms.iter().any(|(k, _)| k == "particles"));
        assert_eq!(f.layer, "");
    }

    #[test]
    fn a_secondary_layer_and_post_params_compile() {
        let src = "stage {\n  shader plasma\n  layer rings\n  layer_mix 0.4\n  bloom 1.2\n  trails 0.5\n  glitch 0.2\n  aberration 0.4\n  scan 0.2\n  particles 0.6\n  overlay 0.3\n}\n";
        let p = patch::compile(src).unwrap();
        let f = evaluate(&p.stage, &SignalEnv::default());
        assert_eq!(f.layer, "rings");
        assert!((f.get("layer_mix") - 0.4).abs() < 1e-9);
        assert!((f.get("bloom") - 1.2).abs() < 1e-9);
        assert!((f.get("overlay") - 0.3).abs() < 1e-9);
        assert!(f.errors.is_empty());
    }
}

/// Keeps `flash` inside a rate the room can survive.
///
/// A strobe is only a strobe if it stops: the whole effect is the contrast
/// between dark and light, and past roughly three flashes a second it stops
/// being a light show and becomes a health hazard. The guard counts rising
/// edges over a one-second window and dims the uniform once the patch exceeds
/// the limit, so a patch written as `flash <- beat` cannot hurt anyone by
/// accident. `--epilepsy-ok` turns the limit off for people who know.
#[derive(Debug, Clone)]
pub struct FlashGuard {
    pub max_hz: f64,
    edges: Vec<f64>,
    last: f64,
    pub limited: bool,
    pub hz: f64,
}

impl FlashGuard {
    pub fn new(max_hz: f64) -> Self {
        Self {
            max_hz,
            edges: Vec::new(),
            last: 0.0,
            limited: false,
            hz: 0.0,
        }
    }

    /// Returns the value to use, and records whether it had to be cut.
    pub fn apply(&mut self, value: f64, now: f64) -> f64 {
        const ON: f64 = 0.5;
        if self.last < ON && value >= ON {
            self.edges.push(now);
        }
        self.last = value;
        self.edges.retain(|t| now - *t <= 1.0);
        self.hz = self.edges.len() as f64;
        self.limited = self.hz > self.max_hz;
        if self.limited { value.min(0.35) } else { value }
    }
}

#[cfg(test)]
mod shader_names {
    use super::SHADERS;

    /// The renderer picks a branch by `SHADERS.indexOf(name)`, so the JS array
    /// and the Rust list have to be the same names in the same order. This is
    /// the only thing that keeps the two from drifting apart.
    #[test]
    fn the_editor_agrees_about_shader_names_and_order() {
        let html = include_str!("../assets/index.html");
        let start = html.find("const SHADERS = [").expect("the editor defines SHADERS");
        let end = html[start..].find("];").expect("the array closes");
        let list = &html[start..start + end];
        let js: Vec<String> = list
            .split(['"', '\''])
            .enumerate()
            .filter(|(i, _)| i % 2 == 1)
            .map(|(_, s)| s.to_string())
            .collect();
        assert_eq!(
            js,
            SHADERS.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "assets/index.html and src/stage.rs disagree about the shader list"
        );
    }

    #[test]
    fn the_editor_has_the_simple_node_board() {
        let html = include_str!("../assets/index.html");
        for needle in [
            "id=\"nodeboard\"",
            "id=\"btn-simple\"",
            "id=\"graph-links\"",
            "id=\"graph-nodes\"",
            "const NB_TRACK_DEFS",
            "function graphToSource()",
            "function nbTemplate(",
            "function nbFitView()",
            "function nbLink(",
            "function nbOnPointerDown(",
            "function nbApply(",
            "nbSetStatus",
        ] {
            assert!(html.contains(needle), "assets/index.html should contain {needle:?}");
        }
    }

    #[test]
    fn the_editor_has_the_webgl_pipeline() {
        let html = include_str!("../assets/index.html");
        for needle in [
            "getContext(\"webgl2\"",
            "const FS_TRAIL",
            "const FS_BRIGHT",
            "const FS_BLUR",
            "const FS_COMP",
            "const FS_SIM",
            "const VS_POINTS",
            "uniform sampler2D u_audio",
            "float band(float x)",
            "float wave(float x)",
            "float history(float x, float y)",
            "uniform vec2 u_mouse",
            "requestMIDIAccess",
            "preserveDrawingBuffer",
            "audioHist",
            "layer_mix",
        ] {
            assert!(html.contains(needle), "assets/index.html should contain {needle:?}");
        }
    }

    #[test]
    fn every_shader_has_a_branch_in_the_fragment_shader() {
        let html = include_str!("../assets/index.html");
        // Every shader but the last has a `u_mode < n.5` test; the last is the
        // final `else`, so the count is names minus one.
        let branches = html.matches("u_mode <").count();
        assert_eq!(
            branches,
            SHADERS.len() - 1,
            "expected {} mode tests, found {branches}",
            SHADERS.len() - 1
        );
    }
}

#[cfg(test)]
mod flash_tests {
    use super::FlashGuard;

    #[test]
    fn a_slow_flash_passes_through() {
        let mut g = FlashGuard::new(3.0);
        // One flash per second for four seconds.
        let v = g.apply(0.9, 0.0);
        assert_eq!(v, 0.9);
        g.apply(0.0, 0.4);
        g.apply(0.9, 1.0);
        g.apply(0.0, 1.4);
        g.apply(0.9, 2.0);
        assert!(!g.limited, "{} flashes/s", g.hz);
    }

    #[test]
    fn a_strobe_is_dimmed() {
        let mut g = FlashGuard::new(3.0);
        // Ten flashes a second.
        let mut last = 0.0;
        for i in 0..40 {
            let t = i as f64 * 0.05;
            last = g.apply(if i % 2 == 0 { 1.0 } else { 0.0 }, t);
        }
        assert!(g.limited, "{} flashes/s", g.hz);
        assert!(last <= 0.35, "{last}");
    }

    #[test]
    fn epilepsy_ok_removes_the_limit() {
        let mut g = FlashGuard::new(f64::MAX);
        for i in 0..40 {
            g.apply(if i % 2 == 0 { 1.0 } else { 0.0 }, i as f64 * 0.05);
        }
        assert!(!g.limited);
    }
}
