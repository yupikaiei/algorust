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
  audio     kick() bass() hat() snare() master() hitLevel() crowdLevel()
            band(x) spectrum 0..1 at band x   wave(x) waveform -1..1
            history(x,y) spectrum history (y=0 newest, 1 oldest)
  space     rot2(p,a)  toPolar(p)  fromPolar(r,a)  foldAngle(p,n)  mirrorX(p)
  fields    ringPulse(r,freq,speed)  gridLines(p,scale,width)  pulse(hz)
            warpFbm(p,t,amount)
  shapes    sdCircle(p,r)  sdBox(p,b)  sdSegment(p,a,b)
            fillShape(d,soft)  stroke(d,width)  glowFalloff(d,k)
  look      hash(p)  vnoise(p)  fbm(p)  pal(hue)  TAU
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
- Compose in layers: a field (ringPulse / warpFbm / gridLines), a shape
  (sdCircle / sdBox / fillShape / stroke), and a glow (glowFalloff). Reuse the
  helpers instead of re-deriving noise, polar coordinates, SDFs or audio.
- Budget the brightness: most of the frame should sit below 0.35 luminance, with
  one or two bright regions. A big flat white area is a failed shader.
- Return detail, not a gradient: the frame is 1280 pixels wide and the eye
  needs texture, edges or repetition somewhere.
- Keep it under 30 lines. It runs 40 times a second on a laptop.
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

/// Reusable GLSL abstraction layer shared by generated shaders (and mirrored
/// in the editor's built-in shader so hand-written and built-in shaders speak
/// the same language). Each helper is pure and works in GLSL ES 1.00.
pub const LIBRARY: &str = r#"
const float TAU = 6.28318530718;
float kick(){ return u_a[0]; }
float bass(){ return u_a[1]; }
float hat(){ return u_a[2]; }
float snare(){ return u_a[3]; }
float master(){ return u_a[5]; }
float hitLevel(){ return clamp(u_a[0] * 1.4 + u_a[1] * 0.9, 0.0, 1.0); }
float crowdLevel(){ return u_crowd; }

vec2 rot2(vec2 p, float a){
  float c = cos(a), s = sin(a);
  return mat2(c, -s, s, c) * p;
}
vec2 toPolar(vec2 p){ return vec2(length(p), atan(p.y, p.x)); }
vec2 fromPolar(float r, float a){ return r * vec2(cos(a), sin(a)); }
vec2 foldAngle(vec2 p, float n){
  float r = length(p);
  float a = atan(p.y, p.x);
  float w = TAU / max(n, 1.0);
  a = abs(mod(a + w * 0.5, w) - w * 0.5);
  return r * vec2(cos(a), sin(a));
}
vec2 mirrorX(vec2 p){ return vec2(abs(p.x), p.y); }

float pulse(float hz){ return 0.5 + 0.5 * sin(u_time * hz * TAU); }
float ringPulse(float r, float freq, float speed){
  float w = sin(r * freq - u_time * speed);
  return pow(0.5 + 0.5 * w, 2.5);
}
float gridLines(vec2 p, float scale, float width){
  vec2 f = abs(fract(p * scale + 0.5) - 0.5);
  return smoothstep(width, 0.0, min(f.x, f.y));
}
float sdCircle(vec2 p, float r){ return length(p) - r; }
float sdBox(vec2 p, vec2 b){
  vec2 d = abs(p) - b;
  return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
}
float sdSegment(vec2 p, vec2 a, vec2 b){
  vec2 pa = p - a, ba = b - a;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-4), 0.0, 1.0);
  return length(pa - ba * h);
}
float fillShape(float d, float soft){ return smoothstep(soft, 0.0, d); }
float stroke(float d, float width){ return smoothstep(width, 0.0, abs(d)); }
float glowFalloff(float d, float k){
  float x = max(d, 0.0) * k;
  return 1.0 / (1.0 + x * x);
}
float warpFbm(vec2 p, float t, float amount){
  vec2 q = p + amount * vec2(fbm(p + vec2(t * 0.17, 0.0)), fbm(p + vec2(4.1, 1.7) - vec2(0.0, t * 0.13)));
  return fbm(q);
}
"#;

/// Names exported by [`LIBRARY`], used by tests to keep the editor copy in sync.
pub const HELPER_NAMES: &[&str] = &[
    "kick()", "bass()", "hat()", "snare()", "master()", "hitLevel()", "crowdLevel()",
    "rot2(", "toPolar(", "fromPolar(", "foldAngle(", "mirrorX(", "pulse(", "ringPulse(",
    "gridLines(", "sdCircle(", "sdBox(", "sdSegment(", "fillShape(", "stroke(",
    "glowFalloff(", "warpFbm(",
];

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
    format!("{PROLOGUE}{LIBRARY}{}\n\n{EPILOGUE}", body.trim())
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
        || t.contains("kick")
        || t.contains("bass(")
        || t.contains("hat(")
        || t.contains("snare(")
        || t.contains("master(")
        || t.contains("hitLevel(")
        || t.contains("crowdLevel(")
        || t.contains("band(")
        || t.contains("wave(")
        || t.contains("history(");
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
  float rings = ringPulse(r, k, 3.0) * (0.75 + kick() * 0.5);
  float fall = 0.9 / (1.0 + r * 2.2);
  float core = fillShape(r - 0.35, 0.35) * (0.25 + hitLevel() * 0.9);
  return vec2(rings * fall + core, r * 0.25 + bass() * 0.1);
}}"#
        );
    }
    if pick(&["star", "space", "warp", "speed", "travel", "hyperspace"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  vec2 pl = toPolar(p);
  float r = pl.x + 1e-4;
  float a = pl.y / TAU + 0.5;
  float depth = fract(1.0 / r * {jitter:.3} - t * 0.5);
  float star = fillShape(r - 0.4, 0.4) * pow(1.0 - depth, 5.0);
  float streak = stroke(fract(a * 48.0 + t * 0.6) - 0.5, 0.03) * 1.2;
  return vec2(star * (0.6 + streak) + star * hitLevel() * 0.6, a * 0.35 + depth * 0.25);
}}"#
        );
    }
    if pick(&["grid", "floor", "retro", "horizon", "synth", "road"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  vec2 q = p;
  q.y += 0.30;
  if (q.y > 0.0) {{
    float sun = fillShape(sdCircle(vec2(q.x * 1.05, (q.y - 0.15) * 1.35), 0.21), 0.06);
    float sky = fillShape(q.y - 0.85, 0.85);
    return vec2(0.05 + 0.12 * sky + sun * (0.9 + bass() * 0.3), 0.6 + q.y * 0.5);
  }}
  float z = 1.0 / max(-q.y, 0.004);
  float line = gridLines(vec2(q.x * z * 0.6, z * 0.9 - t * 1.1), 1.0, 0.07);
  float fade = fillShape(0.35 - z * 0.05, 0.35);
  return vec2(line * (0.45 + fade) + stroke(q.y, 0.1) * 0.2, 0.12 + fade * 0.5 + kick() * 0.05);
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
      o = 0.5 + 0.42 * sin(t * 1.3 + 6.2831 * o + kick() * 3.0);
      float d = length(g + o - f);
      if (d < d1) {{ d2 = d1; d1 = d; }} else if (d < d2) {{ d2 = d; }}
    }}
  }}
  float edge = smoothstep(0.02, 0.12, d2 - d1);
  return vec2(stroke(d2 - d1 - 0.06, 0.06) * 0.9 + fillShape(d1 - 0.4, 0.4) * 0.5, d1 * 0.5);
}}"#,
            scale = 3.0 + jitter * 3.0
        );
    }
    if pick(&["cloud", "smoke", "fog", "noise", "liquid", "oil", "plasma"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  vec2 q = p * ({scale:.2} + u_warp * 1.5);
  float f = warpFbm(q, t, 1.0);
  float f2 = fbm(q * 1.7 - vec2(t * 0.2, 0.0));
  float body = fillShape(0.5 - (f + f2 * 0.4 + bass() * 0.25), 0.25);
  return vec2(body * (0.7 + 0.5 * f2), f * 0.8 + f2 * 0.3);
}}"#,
            scale = 1.6 + jitter
        );
    }
    if pick(&["bar", "spectrum", "equaliser", "equalizer", "meter", "column"]) {
        return format!(
            r#"vec2 shade(vec2 p, float t) {{
  float count = {bars:.0} + u_size * 6.0;
  float x = p.x * count;
  float cell = floor(x);
  float f = fract(x);
  float h = 0.12 + 0.45 * band(clamp((cell + 0.5) / count, 0.0, 0.999))
          + bass() * 0.4 + 0.15 * sin(t * 2.0 + cell * 0.7)
          + kick() * 0.25 * hash(vec2(cell, t));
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
  vec2 pl = toPolar(q);
  float r = pl.x;
  float warp = warpFbm(vec2(pl.y * 1.5 + t * 0.3, r * 2.0 - t * 0.6), t, 0.6);
  float body = fillShape(r + warp * 0.5 - (0.6 + kick() * 0.12), 0.35);
  float veins = pow(0.5 + 0.5 * sin(r * {veins:.1} - t * 4.0 + warp * 8.0), 3.0);
  return vec2(body * (0.7 + 0.6 * warp) + veins * body * 0.5, warp * 0.7 + r * 0.15);
}}"#,
        scale = 2.0 + jitter * 1.5,
        veins = 12.0 + (jitter * 18.0).round()
    )
}

/// One visual suggestion from the director: either lines to apply to the
/// patch's `stage` block, or a prompt for the shader writer.
#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    pub title: String,
    pub why: String,
    /// "stage" or "shader"
    pub kind: String,
    /// Stage lines for kind == "stage" (e.g. "bloom 0.85\ntrails 0.45").
    pub patch: String,
    /// Natural-language prompt for kind == "shader".
    pub prompt: String,
}

/// What the suggestion model is told to return.
pub const SUGGEST_CONTRACT: &str = r#"You are the visual director for a live music rig.
Look at the current stage settings and suggest 3-4 concrete ways to make the
next look more striking. Return ONLY a JSON array of objects, no prose, no
markdown fences:

[
  {"title":"...", "why":"...", "kind":"stage", "patch":"bloom 0.85\ntrails 0.45", "prompt":""},
  {"title":"...", "why":"...", "kind":"shader", "patch":"", "prompt":"a sentence for the shader writer"}
]

Rules:
- kind "stage": patch is one or more `key value` lines for a Pulse stage block.
  Allowed keys: shader palette hue sat bright speed zoom warp glow grain flash
  spin size bloom trails glitch aberration scan particles layer layer_mix overlay.
  `layer` takes a built-in shader name (tunnel bars grid rings plasma warp bulbs
  fractal voronoi march kaleido terrain glitch none) and layer_mix is 0..1.
  Do not repeat the value that is already set unless it is a small refinement.
- kind "shader": prompt is one vivid sentence for a helper-based GLSL shader
  (kicker/bass reactive, bands available). Give at least one of these.
- Prefer additive layers, bloom/trails, particle density, a different layer
  shader, or a fresh shader idea that complements the current one.
- Keep titles under 60 chars and why under 180 chars. 3-4 items total."#;

impl Suggestion {
    fn stage(title: &str, why: impl Into<String>, patch: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            why: why.into(),
            kind: "stage".into(),
            patch: patch.into(),
            prompt: String::new(),
        }
    }
    fn shader(title: &str, why: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            why: why.into(),
            kind: "shader".into(),
            patch: String::new(),
            prompt: prompt.into(),
        }
    }
}

/// Keeps only valid `key value` stage lines from a model reply.
fn clean_stage_patch(raw: &str) -> String {
    let mut out = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        let key = it.next().unwrap_or("");
        let value = it.next().unwrap_or("");
        if value.is_empty() || !crate::patch::STAGE_PARAMS.contains(&key) {
            continue;
        }
        if line.len() > 80 || value.starts_with("<-") {
            continue;
        }
        out.push(format!("{key} {value}"));
        if out.len() >= 4 {
            break;
        }
    }
    out.join("\n")
}

/// Parses the model's JSON reply into suggestions, dropping unsafe lines.
fn parse_suggestions(reply: &str) -> Option<Vec<Suggestion>> {
    let mut text = reply.trim();
    if let Some(a) = text.find('[') {
        if let Some(b) = text.rfind(']') {
            text = &text[a..=b];
        }
    }
    let v = crate::json::parse(text).ok()?;
    let arr = v.as_array()?;
    let mut out = Vec::new();
    for item in arr.iter().take(5) {
        let title = item.get("title").and_then(|x| x.as_str()).unwrap_or("").trim();
        let why = item.get("why").and_then(|x| x.as_str()).unwrap_or("").trim();
        let kind = item.get("kind").and_then(|x| x.as_str()).unwrap_or("stage").trim();
        let mut clean_title: String = title.chars().take(70).collect();
        if clean_title.is_empty() {
            clean_title = "visual idea".into();
        }
        let clean_why: String = why.chars().take(200).collect();
        if kind == "shader" {
            let prompt: String = item
                .get("prompt")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .chars()
                .take(240)
                .collect();
            if !prompt.is_empty() {
                out.push(Suggestion::shader(&clean_title, clean_why, prompt));
            }
        } else {
            let raw = item.get("patch").and_then(|x| x.as_str()).unwrap_or("");
            let patch = clean_stage_patch(raw);
            if !patch.is_empty() {
                out.push(Suggestion::stage(&clean_title, clean_why, patch));
            }
        }
        if out.len() >= 4 {
            break;
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

fn secondary_shader(base: &str) -> &'static str {
    match base {
        "tunnel" => "rings",
        "bars" => "plasma",
        "grid" => "rings",
        "rings" => "plasma",
        "plasma" => "voronoi",
        "warp" => "grid",
        "bulbs" => "voronoi",
        "fractal" => "warp",
        "voronoi" => "plasma",
        "march" => "rings",
        "kaleido" => "terrain",
        "terrain" => "kaleido",
        "glitch" => "plasma",
        _ => "rings",
    }
}

fn palette_mood(palette: &str) -> &'static str {
    match palette {
        "ultraviolet" => "deep ultraviolet",
        "acid" => "acid green",
        "ember" => "molten ember",
        "ice" => "icy blue",
        "rave" => "hot pink and cyan",
        "toxic" => "toxic lime",
        "sunset" => "sunset orange",
        "mono" => "monochrome",
        _ => "electric",
    }
}

/// Deterministic suggestions when there is no model to ask. They look at what
/// the stage already has and suggest the next useful thing.
pub fn compose_suggestions(stage: &crate::patch::Stage, custom_body: &str, seed: u64) -> Vec<Suggestion> {
    // Evaluate routes too (`bloom <- 0.65 + crowd * 0.4`) so the director
    // reasons about the value the stage will actually show, not just literals.
    let frame = crate::stage::evaluate(stage, &crate::signal::SignalEnv::default());
    let num = |k: &str, d: f64| {
        if frame.uniforms.iter().any(|(name, _)| name == k) {
            frame.get(k)
        } else {
            d
        }
    };
    let base = stage.shader.as_str();
    let palette = stage.palette.as_str();
    let layer = if frame.layer.is_empty() {
        stage.text("layer").unwrap_or("")
    } else {
        frame.layer.as_str()
    };
    let has_layer = !layer.is_empty() && layer != "none";
    let mut out: Vec<Suggestion> = Vec::new();
    let mood = palette_mood(palette);
    let second = secondary_shader(base);

    if !has_layer {
        out.push(Suggestion::stage(
            &format!("Add a {} layer", second),
            format!("`{base}` carries the base; an additive `{second}` layer underneath lifts the depth and reacts to the same audio."),
            format!("layer {second}\nlayer_mix 0.18"),
        ));
    } else if num("layer_mix", 0.0) < 0.12 {
        out.push(Suggestion::stage(
            "Bring the second layer forward",
            format!("`layer_mix` is {:.2}; raise it to 0.2 so the `{layer}` layer is visible instead of just tinting edges.", num("layer_mix", 0.0)),
            "layer_mix 0.2",
        ));
    }
    let bloom = num("bloom", 0.55);
    if bloom < 0.75 {
        out.push(Suggestion::stage(
            "More halo",
            format!("Bloom is {bloom:.2}. 0.9 gives bright hits a wider halo and makes the palette read from the back of the room."),
            "bloom 0.9",
        ));
    }
    let trails = num("trails", 0.32);
    if trails < 0.38 {
        out.push(Suggestion::stage(
            "Longer feedback trails",
            format!("Trails are {trails:.2}; 0.45 leaves motion ghosts on hits without turning to mud."),
            "trails 0.45",
        ));
    }
    if num("particles", 0.35) < 0.45 {
        out.push(Suggestion::stage(
            "Denser particle field",
            format!("Particles are {:.2}. 0.55 turns the curl field into a visible star-stream around the kick.", num("particles", 0.35)),
            "particles 0.55",
        ));
    }
    if num("aberration", 0.25) < 0.3 {
        out.push(Suggestion::stage(
            "More edge separation",
            "Aberration 0.4 adds subtle RGB fringing at the edges, which reads as depth at low cost.",
            "aberration 0.4",
        ));
    }
    if num("glitch", 0.10) < 0.15 {
        out.push(Suggestion::stage(
            "Tighter glitch hits",
            format!("Glitch is {:.2}; 0.18 lets kick slices cut through the composite on every hit.", num("glitch", 0.10)),
            "glitch 0.18",
        ));
    }
    if custom_body.trim().is_empty() {
        out.push(Suggestion::shader(
            "Write a custom motif",
            format!("The stage is running `{base}` alone. A custom shader layer gives the set its own signature shape."),
            format!("a {mood} layered ring-and-SDF motif that blooms on the kick and drifts with warpFbm"),
        ));
    } else if num("overlay", 0.0) < 0.15 {
        out.push(Suggestion::stage(
            "Show the custom shader",
            "A custom shader is saved but `overlay` is low. 0.3 mixes it over the built-in base as a signature layer.",
            "overlay 0.3",
        ));
    }
    // Keep one shader idea in the mix so the list always offers writing code.
    if !out.iter().any(|x| x.kind == "shader") {
        let motif = match seed % 4 {
            0 => "a field of glowing concentric rings that knead the bass",
            1 => "a folding kaleidoscope of warped noise that twists on each hit",
            2 => "a soft SDF monolith with a glowing rim that pulses to the kick",
            _ => "a starfield tunnel with streak highlights driven by the snare",
        };
        let idea = Suggestion::shader(
            "Try a new custom shader",
            format!("A {mood} helper-based shader gives `{base}` a second visual voice; write it in ~20 lines."),
            format!("{motif}, {mood}, layered field + shape + glow"),
        );
        if out.len() < 4 {
            out.push(idea);
        } else {
            // Reserve the last slot for code, so every idea list can be acted on.
            out[3] = idea;
        }
    }
    if let Some(pos) = out.iter().position(|x| x.kind == "shader") {
        if pos >= 4 {
            let idea = out.remove(pos);
            out.truncate(3);
            out.push(idea);
        }
    }
    out.truncate(4);
    out
}

fn stage_user_prompt(stage: &crate::patch::Stage, custom_body: &str) -> String {
    let frame = crate::stage::evaluate(stage, &crate::signal::SignalEnv::default());
    let mut s = String::new();
    s.push_str("Current stage:\n");
    s.push_str(&format!("  shader {}\n  palette {}\n", stage.shader, stage.palette));
    if !frame.layer.is_empty() {
        s.push_str(&format!("  layer {}\n", frame.layer));
    }
    let keys = [
        "bloom", "trails", "glitch", "aberration", "scan", "particles", "layer_mix", "overlay",
        "zoom", "warp", "glow", "speed",
    ];
    for k in keys {
        s.push_str(&format!("  {k} {:.2}\n", frame.get(k)));
    }
    if custom_body.trim().is_empty() {
        s.push_str("Custom shader: none saved yet.\n");
    } else {
        s.push_str("Custom shader (body, trimmed):\n");
        s.push_str(&custom_body.chars().take(900).collect::<String>());
        s.push_str("\n");
    }
    s.push_str("\nSuggest the best next visual refinements for this stage.\n");
    s
}

/// Asks the configured model for visual suggestions, falling back to the
/// deterministic director when there is no key or the reply is unusable.
pub fn suggestions(
    stage: &crate::patch::Stage,
    custom_body: &str,
    settings: &crate::settings::Settings,
) -> (Vec<Suggestion>, String) {
    let seed = seed_of(&format!("{}|{}|{}", stage.shader, stage.palette, custom_body));
    let mut had_key = false;
    if let Ok(llm) = crate::agent::Llm::from_settings(settings) {
        had_key = true;
        let user = stage_user_prompt(stage, custom_body);
        match llm.complete(SUGGEST_CONTRACT, &user) {
            Ok(reply) => {
                if let Some(list) = parse_suggestions(&reply) {
                    return (list, format!("model ({})", llm.model));
                }
            }
            Err(e) => {
                let list = compose_suggestions(stage, custom_body, seed);
                return (
                    list,
                    format!("composer (model unavailable: {})", first_line(&e)),
                );
            }
        }
    }
    let list = compose_suggestions(stage, custom_body, seed);
    let origin = if had_key {
        "composer (model reply had no usable ideas)"
    } else {
        "composer (no API key; heuristic visual director)"
    };
    (list, origin.into())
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
            let reactive = body.contains("u_a[")
                || body.contains("kick()")
                || body.contains("bass()")
                || body.contains("hitLevel()")
                || body.contains("band(")
                || body.contains("snare()");
            assert!(reactive, "{req} is not reactive");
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
    fn helper_library_is_present_in_wrapper_and_editor() {
        let full = wrap("vec2 shade(vec2 p, float t){ return vec2(hitLevel()); }");
        let html = include_str!("../assets/index.html");
        for name in HELPER_NAMES {
            assert!(full.contains(name), "wrapper is missing helper {name}");
            assert!(html.contains(name), "editor built-in shader is missing helper {name}");
        }
        assert!(full.contains("float warpFbm("));
        assert!(html.contains("float glowFalloff("));
    }

    #[test]
    fn validation_accepts_helper_only_shaders() {
        let body = "vec2 shade(vec2 p, float t) {\n  float g = glowFalloff(sdCircle(p, 0.3), 5.0);\n  return vec2(g * (0.6 + bass()), ringPulse(length(p), 8.0, 3.0));\n}";
        validate(body).unwrap();
    }

    #[test]
    fn offline_suggestions_are_actionable() {
        let stage = crate::patch::Stage::default();
        let list = compose_suggestions(&stage, "", 7);
        assert!(list.len() >= 3, "expected a few ideas, got {}", list.len());
        assert!(list.iter().any(|s| s.kind == "stage"));
        assert!(list.iter().any(|s| s.kind == "shader"));
        for s in &list {
            if s.kind == "stage" {
                assert!(!s.patch.is_empty(), "{s:?}");
                for line in s.patch.lines() {
                    let key = line.split_whitespace().next().unwrap();
                    assert!(
                        crate::patch::STAGE_PARAMS.contains(&key),
                        "bad stage key {key} in {line:?}"
                    );
                }
            } else {
                assert!(!s.prompt.is_empty(), "{s:?}");
            }
        }
    }

    #[test]
    fn suggestions_read_routed_values() {
        let src = "stage {\n  shader tunnel\n  bloom <- 1.5\n}\n";
        let p = crate::patch::compile(src).unwrap();
        let list = compose_suggestions(&p.stage, "", 3);
        assert!(!list.iter().any(|s| s.patch.contains("bloom 0.9")), "{list:?}");
    }

    #[test]
    fn model_suggestion_json_is_cleaned_and_bounded() {
        let reply = "Here you go:\n```json\n[\n {\"title\":\"Glow harder\",\"why\":\"more halo\",\"kind\":\"stage\",\"patch\":\"bloom 0.9\nDROP TABLE x\nlayer voronoi\",\"prompt\":\"\"},\n {\"title\":\"Try a new shader\",\"why\":\"variety\",\"kind\":\"shader\",\"patch\":\"\",\"prompt\":\"a ring field that pulses\"}\n]\n```";
        let list = parse_suggestions(reply).expect("parsed");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].kind, "stage");
        assert_eq!(list[0].patch, "bloom 0.9\nlayer voronoi");
        assert_eq!(list[1].kind, "shader");
        assert!(list[1].prompt.contains("ring"));
    }

    #[test]
    fn keywords_pick_different_shaders() {
        let rings = compose("rings", 0);
        let stars = compose("a starfield", 0);
        let grid = compose("retro grid", 0);
        assert_ne!(rings, stars);
        assert_ne!(stars, grid);
        assert!(rings.contains("ringPulse("), "{rings}");
        assert!(stars.contains("toPolar("), "{stars}");
        assert!(grid.contains("1.0 / max(-q.y"), "{grid}");
        assert!(rings.contains("kick()"));
        assert!(stars.contains("hitLevel()"));
    }
}
