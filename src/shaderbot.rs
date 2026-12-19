//! The shader agent: writes a music-reactive fragment shader from a sentence.
//!
//! The model is never trusted to produce a whole shader. It writes one
//! function, `vec2 shade(vec2 p, float t)`, and this module wraps it in the
//! fixed prologue (uniforms, noise, palette) and epilogue (colour mapping,
//! vignette, grain, flash). That keeps three things true at once: the palette
//! and look controls still work, a broken reply cannot take the renderer down,
//! and every generated shader is reactive because the audio reaches it as
//! `u_a[0]` (kick), `u_a[1]` (bass), `u_a[5]` (master).

use std::path::PathBuf;

use crate::settings::Settings;

/// What the model is told, and what a human would need to write one by hand.
pub const CONTRACT: &str = r#"You write GLSL for a live music visualiser.

Return ONLY this function, and nothing else:

  vec2 shade(vec2 p, float t)

  p: screen position, roughly -0.9..0.9 on the shorter axis, origin centred.
  t: time in seconds, already scaled by the patch's `speed`.

  Return: x = luminance (0..1.5, >1 will bloom), y = colour offset (any
  float, it is added to the palette hue, so 0.1 per unit is a visible shift).

Uniforms you may read (already declared, do not redeclare them):
  u_a[0] kick level   u_a[1] bass level   u_a[5] master level
  u_hue u_sat u_bright u_glow u_grain u_flash u_spin u_size u_zoom u_warp
  u_mouse (pointer parallax, roughly -1..1)   u_crowd (audience energy 0..1)
  u_time

Helpers already defined (use them, do not redefine):
  float hash(vec2)   float vnoise(vec2)   float fbm(vec2)   vec3 pal(float)
  float band(float x)          spectrum level (0..1) at log-spaced band x in 0..1
  float wave(float x)          waveform sample (-1..1) at x in 0..1
  float history(float x, float y)  spectrum history (y=0 newest, 1 oldest)
  sin cos abs fract floor mod smoothstep clamp mix step length dot normalize
  atan pow exp log sqrt min max

Rules:
- GLSL ES 1.00. No textures of your own (use `band`, `wave`, `history`), no
  derivatives, no `#version`, no `void main`, no `gl_FragColor`, no `discard`,
  no arrays you size yourself.
- Loops must have a constant bound, e.g. `for (int i = 0; i < 24; i++)`.
  Never index a uniform array with a computed index.
- It must react to the music: use u_a[0] (kick) and/or u_a[1] (bass) in the
  output. A shader that ignores them has failed the brief.
- Prefer structures that fill the frame. Do not return a hard-edged rectangle.
- Budget the brightness: most of the frame should sit below 0.35 luminance, with
  one or two bright regions. A big flat white area is a failed shader.
- Return detail, not a gradient: the frame is 1280 pixels wide and the eye
  needs texture, edges or repetition somewhere.
- Keep it under 40 lines. It runs 40 times a second on a laptop.
"#;

/// The renderer prologue. Everything after this is the generated body.
const PROLOGUE: &str = r#"precision highp float;
uniform vec2 u_res;
uniform float u_time, u_mode;
uniform float u_hue, u_sat, u_bright, u_speed, u_zoom, u_warp, u_glow, u_grain, u_flash, u_spin, u_size;
uniform float u_a[6];
uniform vec3 u_p0, u_p1, u_p2;
uniform sampler2D u_audio;
uniform vec2 u_mouse;
uniform float u_crowd;

float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123); }
float vnoise(vec2 p){
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  float a = hash(i), b = hash(i + vec2(1.0, 0.0)), c = hash(i + vec2(0.0, 1.0)), d = hash(i + vec2(1.0, 1.0));
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}
float fbm(vec2 p){
  float s = 0.0, a = 0.5;
  for (int i = 0; i < 4; i++) { s += a * vnoise(p); p *= 2.03; a *= 0.5; }
  return s;
}
vec3 pal(float t){
  t = fract(t);
  vec3 c = mix(u_p0, u_p1, smoothstep(0.0, 0.5, t));
  return mix(c, u_p2, smoothstep(0.5, 1.0, t));
}
// Audio texture: 32 bands wide, 64 rows high. Row 0 is the waveform; rows
// 1..63 are the band history with the newest row first.
vec2 audioCell(float x, float y, float rows){
  float px = (floor(clamp(x, 0.0, 0.999) * 32.0) + 0.5) / 32.0;
  float py = (floor(clamp(y, 0.0, 0.999) * rows) + 0.5) / 64.0;
  return vec2(px, py);
}
float band(float x){ return texture2D(u_audio, audioCell(x, 0.0, 1.0)).r; }
float wave(float x){ return texture2D(u_audio, vec2((floor(clamp(x, 0.0, 0.999) * 32.0) + 0.5) / 32.0, 0.5 / 64.0)).r * 2.0 - 1.0; }
float history(float x, float y){
  float px = (floor(clamp(x, 0.0, 0.999) * 32.0) + 0.5) / 32.0;
  float py = (floor(clamp(y, 0.0, 0.999) * 63.0) + 1.5) / 64.0;
  return texture2D(u_audio, vec2(px, py)).r;
}

"#;

/// The shared tail: whatever the body draws is mapped through the palette, the
/// usual look controls, and the strobe-safe flash.
const EPILOGUE: &str = r#"
void main(){
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / min(u_res.x, u_res.y);
  vec2 p = uv * max(u_zoom, 0.05);
  float ca = cos(u_time * u_spin * 0.25), sa = sin(u_time * u_spin * 0.25);
  p = mat2(ca, -sa, sa, ca) * p;
  p += u_mouse * 0.12 * (0.4 + u_warp);
  float t = u_time * 0.4 * max(u_speed, 0.03);

  vec2 r = shade(p, t);
  float v = max(r.x, 0.0);
  // Soft clip: a generated shader that returns 2.0 should roll off into white
  // rather than flattening the frame, which is what most first drafts do.
  v = v / (1.0 + 0.42 * v);
  float band = r.y;

  vec3 col = pal(u_hue + band + v * 0.22) * v * (0.6 + u_bright);
  float lum = dot(col, vec3(0.299, 0.587, 0.114));
  col = mix(vec3(lum), col, clamp(u_sat, 0.0, 1.0));
  col += u_flash * vec3(0.55, 0.65, 0.9) * 0.6;
  col *= 1.0 - 0.55 * dot(uv, uv);
  float g = hash(gl_FragCoord.xy + fract(u_time) * 137.0) - 0.5;
  col += g * u_grain * 0.12;
  col = max(col, vec3(0.0));
  gl_FragColor = vec4(pow(col, vec3(0.92)), 1.0);
}
"#;

/// Prologue + body + epilogue: the source the browser compiles.
pub fn wrap(body: &str) -> String {
    format!("{PROLOGUE}{}\n\n{EPILOGUE}", body.trim())
}

/// Refuses the things that would break the renderer or the contract.
pub fn validate(body: &str) -> Result<(), String> {
    let t = body.trim();
    if t.is_empty() {
        return Err("the shader is empty".into());
    }
    if t.len() > 6000 {
        return Err(format!(
            "the shader is {} bytes; keep it under 6000",
            t.len()
        ));
    }
    if !t.contains("shade(") {
        return Err("there is no `vec2 shade(vec2 p, float t)` in it".into());
    }
    if !t.contains("vec2 shade") {
        return Err("`shade` must return vec2 (luminance, colour offset)".into());
    }
    for (token, why) in [
        ("void main", "the wrapper already has `main`"),
        ("gl_FragColor", "the wrapper writes the colour"),
        ("#version", "the wrapper chooses the version"),
        ("precision ", "the wrapper sets precision"),
        ("uniform ", "uniforms are declared for you"),
        ("attribute ", "there are no attributes"),
        ("texture2D", "textures are not available"),
        ("discard", "every pixel must be written"),
    ] {
        if t.contains(token) {
            return Err(format!("remove `{token}`: {why}"));
        }
    }
    let mut depth = 0i32;
    for c in t.chars() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return Err("a `}` closes more than was opened".into());
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(format!("{depth} unclosed `{{`"));
    }
    // Does it actually listen to the music? This is the brief, not a style note.
    let reactive = t.contains("u_a[")
        || t.contains("u_flash")
        || t.contains("u_a [")
        || t.contains("kick");
    if !reactive {
        return Err("it never reads the audio: use u_a[0] (kick) or u_a[1] (bass)".into());
    }
    Ok(())
}

/// Pulls the GLSL out of a model reply: fences, stray prose, apologies.
pub fn extract(reply: &str) -> String {
    let mut s = reply.to_string();
    // Prefer a fenced block.
    if let Some(start) = s.find("```") {
        let after = &s[start + 3..];
        let after = after.strip_prefix("glsl").or_else(|| after.strip_prefix("c")).unwrap_or(after);
        let after = after.trim_start_matches('\n');
        let body = match after.find("```") {
            Some(end) => &after[..end],
            None => after,
        };
        s = body.to_string();
    }
    // Start at the function and stop at the last brace, so commentary around it dies.
    if let Some(i) = s.find("vec2 shade") {
        s = s[i..].to_string();
    }
    if let Some(last) = s.rfind('}') {
        s.truncate(last + 1);
    }
    s.trim().to_string()
}

/// A deterministic shader for when there is no model to ask. Chosen by what the
/// sentence asks for, then parameterised by the seed so "write me one" gives
/// something different each time.
pub fn compose(request: &str, seed: u64) -> String {
    let q = request.to_lowercase();
    let pick = |words: &[&str]| words.iter().any(|w| q.contains(w));
    // Spread the seed's high bits, so "write me one" does not hand back the
    // same shader twice for two different sentences.
    let jitter = ((seed.wrapping_mul(2654435761) >> 7) % 1000) as f32 / 1000.0;

    if pick(&["ring", "ripple", "pulse", "concentric", "wave"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  float r = length(p);
  float k = 5.0 + u_size * 7.0 + {jitter:.3} * 3.0;
  float w = sin(r * k - t * 3.0 - u_a[0] * 5.0);
  float rings = pow(0.5 + 0.5 * w, 2.5);
  float fall = 0.9 / (1.0 + r * 2.2);
  float core = smoothstep(0.35, 0.0, r) * (0.25 + u_a[0] * 0.9);
  return vec2(rings * fall + core, r * 0.25 + u_a[1] * 0.1);
}}"#
        );
    }
    if pick(&["star", "space", "warp", "speed", "travel", "hyperspace"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  float r = length(p) + 1e-4;
  float a = atan(p.y, p.x) / 6.28318 + 0.5;
  float depth = fract(1.0 / r * {jitter:.3} - t * 0.5);
  float star = smoothstep(0.4, 0.0, r) * pow(1.0 - depth, 5.0);
  float streak = smoothstep(0.03, 0.0, abs(fract(a * 48.0 + t * 0.6) - 0.5) - 0.46);
  float kick = u_a[0] * 0.6 + u_a[1] * 0.3;
  return vec2(star * (0.6 + streak * 1.8) + star * kick, a * 0.35 + depth * 0.25);
}}"#
        );
    }
    if pick(&["grid", "floor", "retro", "horizon", "synth", "road"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  vec2 q = p;
  q.y += 0.30;
  if (q.y > 0.0) {{
    float sun = smoothstep(0.26, 0.19, length(vec2(q.x * 1.05, (q.y - 0.15) * 1.35)));
    float sky = smoothstep(0.85, 0.0, q.y);
    return vec2(0.05 + 0.12 * sky + sun * (0.9 + u_a[1] * 0.3), 0.6 + q.y * 0.5);
  }}
  float z = 1.0 / max(-q.y, 0.004);
  float fx = q.x * z * 0.6;
  float gx = abs(fract(fx + 0.5) - 0.5);
  float gz = abs(fract(z * 0.9 - t * 1.1) - 0.5);
  float line = smoothstep(0.09, 0.0, min(gx, gz));
  float fade = smoothstep(0.0, 0.35, z * 0.05);
  return vec2(line * (0.45 + fade) + smoothstep(0.1, 0.0, abs(q.y)) * 0.2, 0.12 + fade * 0.5);
}}"#
        );
    }
    if pick(&["cell", "voronoi", "crystal", "shatter", "crack", "facet"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  vec2 q = p * ({scale:.1} + u_size * 4.0) + vec2(t * 0.3, t * 0.2);
  vec2 c = floor(q);
  vec2 f = fract(q);
  float d1 = 1e9, d2 = 1e9;
  for (int y = -1; y <= 1; y++) {{
    for (int x = -1; x <= 1; x++) {{
      vec2 g = vec2(float(x), float(y));
      vec2 o = vec2(hash(c + g), hash(c + g + 7.1));
      o = 0.5 + 0.42 * sin(t * 1.3 + 6.2831 * o + u_a[0] * 3.0);
      float d = length(g + o - f);
      if (d < d1) {{ d2 = d1; d1 = d; }} else if (d < d2) {{ d2 = d; }}
    }}
  }}
  float edge = smoothstep(0.02, 0.12, d2 - d1);
  return vec2((1.0 - edge) * 0.9 + (1.0 - smoothstep(0.0, 0.4, d1)) * 0.5, d1 * 0.5);
}}"#,
            scale = 3.0 + jitter * 3.0
        );
    }
    if pick(&["cloud", "smoke", "fog", "noise", "liquid", "oil", "plasma"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  vec2 q = p * ({scale:.2} + u_warp * 1.5);
  float f = fbm(q + vec2(t * 0.25, t * 0.15));
  float f2 = fbm(q * 1.7 - vec2(t * 0.2, 0.0));
  float body = smoothstep(0.25, 0.75, f + f2 * 0.4 + u_a[1] * 0.25);
  return vec2(body * (0.7 + 0.5 * f2), f * 0.8 + f2 * 0.3);
}}"#,
            scale = 1.6 + jitter
        );
    }
    if pick(&["bar", "spectrum", "equaliser", "equalizer", "meter", "column"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  float x = p.x * ({bars:.0} + u_size * 6.0);
  float cell = floor(x);
  float f = fract(x);
  float h = 0.15 + 0.5 * hash(vec2(cell, 3.0)) + u_a[1] * 0.55
          + 0.2 * sin(t * 2.0 + cell * 0.7) + u_a[0] * 0.3 * hash(vec2(cell, t));
  float edge = smoothstep(0.014, 0.0, abs(f - 0.5) - 0.36);
  float v = smoothstep(h, h - 0.02, abs(p.y)) * edge;
  return vec2(v, cell * 0.02 + abs(p.y) * 0.2);
}}"#,
            bars = 8.0 + (jitter * 10.0).round()
        );
    }
    // The default: a breathing, melting blob that kicks.
    format!(
        r#"vec2 shade(vec2 p, float t) {{
  vec2 q = p * ({scale:.2} + u_warp);
  float r = length(q);
  float a = atan(q.y, q.x);
  float warp = fbm(vec2(a * 1.5 + t * 0.3, r * 2.0 - t * 0.6));
  float body = smoothstep(0.95 + u_a[0] * 0.25, 0.25, r + warp * 0.5);
  float veins = pow(0.5 + 0.5 * sin(r * {veins:.1} - t * 4.0 + warp * 8.0), 3.0);
  return vec2(body * (0.7 + 0.6 * warp) + veins * body * 0.5, warp * 0.7 + r * 0.15);
}}"#,
        scale = 2.0 + jitter * 1.5,
        veins = 12.0 + (jitter * 18.0).round()
    )
}

/// Where the generated shader lives between sessions.
pub fn path() -> PathBuf {
    Settings::path()
        .parent()
        .map(|p| p.join("shader-custom.glsl"))
        .unwrap_or_else(|| PathBuf::from("shader-custom.glsl"))
}

pub fn load() -> String {
    std::fs::read_to_string(path()).unwrap_or_default()
}

pub fn save(body: &str) -> Result<(), String> {
    let p = path();
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, wrap(body)).map_err(|e| e.to_string())
}

/// The model prompt for one request: the contract, the brief, and (on a retry)
/// what went wrong last time.
pub fn user_prompt(request: &str, last_error: &str, previous: &str) -> String {
    let mut s = format!("Write the shader for this request:\n\n{request}\n");
    if !previous.trim().is_empty() && !last_error.trim().is_empty() {
        s.push_str("\nYour previous attempt failed:\n");
        s.push_str(last_error.trim());
        s.push_str("\n\nIt was:\n");
        s.push_str(previous.trim());
        s.push_str("\n\nFix it and return the whole function again.\n");
    }
    s
}

/// Ask the model, validate, retry once with the complaint, then give up and
/// compose something that at least works.
pub fn write(request: &str, settings: &Settings, last_error: &str) -> (String, String) {
    let previous = load();
    let previous_body = strip_wrapper(&previous);
    let llm = match crate::agent::Llm::from_settings(settings) {
        Ok(l) => Some(l),
        Err(_) => None,
    };
    if let Some(llm) = llm {
        for attempt in 0..2 {
            let err = if attempt == 0 { "" } else { &last_error };
            let prompt = user_prompt(request, err, if attempt == 0 { "" } else { &previous_body });
            match llm.complete(CONTRACT, &prompt) {
                Ok(reply) => {
                    let body = extract(&reply);
                    if validate(&body).is_ok() {
                        if save(&body).is_err() {
                            return (body, "model, unsaved".into());
                        }
                        return (body, format!("model ({})", llm.model));
                    }
                }
                Err(e) => {
                    return (
                        composed_and_saved(request),
                        format!("composer (model unavailable: {})", first_line(&e)),
                    );
                }
            }
        }
    }
    (
        composed_and_saved(request),
        "composer (no API key, or the model kept breaking the contract)".into(),
    )
}

fn composed_and_saved(request: &str) -> String {
    let body = compose(request, seed_of(request));
    let _ = save(&body);
    body
}

/// A stable seed from the request, so the same sentence gives the same shader.
fn seed_of(s: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or(s).chars().take(80).collect()
}

/// Recovers the body from a wrapped shader (so a retry can see just the function).
pub fn strip_wrapper(full: &str) -> String {
    if let Some(i) = full.find("vec2 shade") {
        let body = &full[i..];
        if let Some(j) = body.find("\nvoid main()") {
            return body[..j].trim().to_string();
        }
        return body.trim().to_string();
    }
    full.to_string()
}

/// The model call, with the origin recorded for the UI.
pub fn describe(origin: &str) -> String {
    origin.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_produces_a_complete_shader() {
        let full = wrap("vec2 shade(vec2 p, float t){ return vec2(1.0, 0.0); }");
        assert!(full.starts_with("precision highp float;"));
        assert!(full.contains("uniform float u_a[6];"));
        assert!(full.contains("vec2 shade(vec2 p, float t)"));
        assert!(full.trim_end().ends_with('}'));
        assert!(full.contains("gl_FragColor"));
        assert_eq!(full.matches("void main()").count(), 1);
    }

    #[test]
    fn the_contract_survives_a_round_trip() {
        let body = compose("rings that pulse with the kick", 7);
        let full = wrap(&body);
        assert_eq!(strip_wrapper(&full), body.trim());
    }

    #[test]
    fn validation_rejects_the_classics() {
        for bad in [
            "void main(){ gl_FragColor = vec4(1.0); }",
            "vec2 shade(vec2 p, float t){ return vec2(1.0); }",
            "vec2 shade(vec2 p, float t){ return vec2(u_a[0]); ",
            "vec3 shade(vec2 p, float t){ return vec3(1.0); }",
            "vec2 shade(vec2 p, float t){ return vec2(0.0); }",
        ] {
            assert!(validate(bad).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn validation_accepts_a_reactive_shader() {
        for req in [
            "rings",
            "a starfield",
            "retro grid",
            "voronoi cells",
            "smoke",
            "spectrum bars",
            "something weird",
        ] {
            let body = compose(req, 3);
            validate(&body).unwrap_or_else(|e| panic!("{req}: {e}\n{body}"));
            assert!(body.contains("u_a["), "{req} is not reactive");
        }
    }

    #[test]
    fn extraction_survives_fences_and_chatter() {
        let reply = "Sure! Here you go:\n\n```glsl\nvec2 shade(vec2 p, float t){\n  return vec2(u_a[0], 0.0);\n}\n```\n\nHope that helps.";
        let body = extract(reply);
        assert_eq!(body, "vec2 shade(vec2 p, float t){\n  return vec2(u_a[0], 0.0);\n}");
        validate(&body).unwrap();
    }

    #[test]
    fn the_composer_varies_with_the_seed() {
        let a = compose("something weird", 1);
        let b = compose("something weird", 2);
        assert_ne!(a, b);
        // ...but is stable for the same seed
        assert_eq!(a, compose("something weird", 1));
    }

    #[test]
    fn keywords_pick_different_shaders() {
        let rings = compose("rings", 0);
        let stars = compose("a starfield", 0);
        let grid = compose("retro grid", 0);
        assert_ne!(rings, stars);
        assert_ne!(stars, grid);
        assert!(rings.contains("sin(r * k"));
        assert!(stars.contains("atan(p.y, p.x)"));
        assert!(grid.contains("1.0 / max(-q.y"));
    }
}
