//! The language, written for a human to read *while* they type.
//!
//! The agent prompt (`agent::GRAMMAR`) is written for a model; this is the same
//! language as a searchable list of things you can click into the editor.

pub struct RefRow {
    /// The keyword, so a search for `cut` finds `cutoff`.
    pub key: &'static str,
    /// What it does, in one line.
    pub text: &'static str,
    /// What gets inserted when you click it.
    pub insert: &'static str,
}

pub struct RefSection {
    pub title: &'static str,
    pub blurb: &'static str,
    pub rows: &'static [RefRow],
}

const fn r(key: &'static str, text: &'static str, insert: &'static str) -> RefRow {
    RefRow { key, text, insert }
}

pub const SECTIONS: &[RefSection] = &[
    RefSection {
        title: "Top level",
        blurb: "One setting per line, before the blocks.",
        rows: &[
            r("bpm", "tempo, 60–200", "bpm 128"),
            r("swing", "0.5 straight, 0.56 house, 0.7 heavy", "swing 0.56"),
            r("master", "master gain, usually 0.85", "master 0.85"),
            r("root", "root note in Hz: 55 = A1, 44 = F1", "root 55"),
            r("scale", "major minor dorian phrygian lydian mixolydian penta pentaminor", "scale minor"),
            r("seed", "random seed, so a patch renders the same twice", "seed 7"),
            r("delay_sync", "delay time in beats (0.75 = dotted 8th)", "delay_sync 0.75"),
            r("title", "what the editor calls this patch", "title \"untitled\""),
        ],
    },
    RefSection {
        title: "A track",
        blurb: "A name, a rhythm, a sound. Everything else is optional.",
        rows: &[
            r("track", "the block: name, then { … }", "track kick {\n  seq \"x...x...x...x...\"\n  step 1/16\n  sound kick\n  gain 1.0\n}"),
            r("seq", "one character per step: x hit, X accent, . rest", "seq \"x...x...x...x...\""),
            r("euclid", "hits spread evenly: euclid(hits, steps, rot)", "euclid(5, 16)"),
            r("sound", "kick snare hat openhat clap tom rim sub crash zap", "sound hat"),
            r("step", "note value per step, 1/16 is the default grid", "step 1/16"),
            r("len", "how long a note holds, in note values", "len 1/8"),
            r("gain", "this track's level, 0–1", "gain 0.8"),
            r("pan", "-1 left … 1 right", "pan -0.2"),
            r("pitch", "semitones from the written note", "pitch -12"),
            r("mute", "1 silences the track without deleting it", "mute 0"),
        ],
    },
    RefSection {
        title: "Synthesis",
        blurb: "A waveform through a filter, shaped by an envelope.",
        rows: &[
            r("osc", "sine saw square tri supersaw fm noise vox", "osc saw"),
            r("unison", "voices per note, 1–8", "unison 3"),
            r("detune", "semitone spread of the unison voices", "detune 0.12"),
            r("cutoff", "filter corner in Hz, 20–20000", "cutoff 1200"),
            r("res", "resonance, 0–1; high values whistle", "res 0.5"),
            r("fenv", "how far the filter envelope opens, in octaves", "fenv 1.5"),
            r("drive", "saturation into the filter, 0–8", "drive 0.4"),
            r("attack", "seconds to full level", "attack 0.004"),
            r("decay", "seconds to the sustain level", "decay 0.12"),
            r("sustain", "held level, 0–1", "sustain 0.35"),
            r("release", "seconds to fall to silence", "release 0.15"),
            r("notes", "scale degrees: 0 root, 2 third, 4 fifth; . rest, - hold", "notes \"0 0 2 0 4 0 2 0\""),
            r("chord", "chord degrees, or a name: m7 maj7 sus4 pow", "chord \"0 7\""),
            r("inst", "reuse a preset, then override any parameter", "inst acid"),
            r("crush", "bitcrush 0..1: lower rate and bit depth", "crush 0.35"),
            r("chorus", "moving delay thickness 0..1", "chorus 0.4"),
        ],
    },
    RefSection {
        title: "Groove and motion",
        blurb: "What stops a loop from sounding like a loop.",
        rows: &[
            r("swing", "delays the off-beats: the single biggest feel change", "swing 0.6"),
            r("chance", "probability a hit plays, 0–1", "chance 0.85"),
            r("humanize", "random timing offset per hit, in ms", "humanize 4"),
            r("vel", "per-step velocity pattern", "vel \"1 .5 1 .8\""),
            r("glide", "portamento time between notes, seconds", "glide 0.08"),
            r("lfo", "pitch wobble in semitones", "lfo 0.4"),
            r("lfo_depth", "how deep the wobble goes", "lfo_depth 0.5"),
            r("lfo_cut", "filter wobble in octaves — the wah", "lfo_cut 0.8"),
            r("duck", "sidechain under the kick, 0–1", "duck 0.5"),
            r("pump", "this track also triggers the sidechain (sampled kick)", "pump 1"),
            r("lfo_shape", "sine tri saw square random", "lfo_shape tri"),
        ],
    },
    RefSection {
        title: "Automation",
        blurb: "Glides a parameter across bars; every value in between is played.",
        rows: &[
            r("automate", "the block", "automate {\n  bars \"0-16 cutoff 200 -> 4000\"\n}"),
            r("bars", "range, parameter, start -> end", "bars \"32-48 cutoff 800 -> 6000\""),
            r("cutoff", "the usual sweep (riser)", "bars \"0-8 cutoff 300 -> 5000\""),
            r("fenv", "filter envelope opening", "bars \"0-8 fenv 0.5 -> 3\""),
            r("gain", "a fader ride on one track", "bars \"48-56 bass gain 0.6 -> 0.8\""),
            r("master", "a level ride over the whole mix", "bars \"48-64 master gain 0.9 -> 0.96\""),
        ],
    },
    RefSection {
        title: "Arrangement",
        blurb: "Which tracks play in which bars. Everything unlisted is silent.",
        rows: &[
            r("arrange", "the block", "arrange {\n  bars \"0-8  kick bass\"\n  bars \"8-24 kick bass hat\"\n}"),
            r("bars", "bar range, then the tracks that play", "bars \"8-24 kick bass hat\""),
            r("variant", "a second pattern in the same track plays as name#2", "bars \"40-48 hat#2\""),
        ],
    },
    RefSection {
        title: "Visuals",
        blurb: "A shader and its uniforms; `<-` makes a uniform a signal. The renderer is a WebGL2 (WebGL1 fallback) pipeline with FBO bloom, feedback trails, chromatic aberration, scanlines, glitch, layers and GPGPU particles. Custom shaders get kick(), bass(), hitLevel(), band(), ringPulse(), gridLines(), sdCircle(), fillShape(), glowFalloff(), warpFbm() and more; IDEAS suggests stage tweaks or shader prompts.",
        rows: &[
            r("stage", "the block", "stage {\n  shader tunnel\n  palette ember\n  flash <- kick.hit * 0.6\n}"),
            r(
                "shader",
                "tunnel bars grid rings plasma warp bulbs fractal voronoi march kaleido terrain glitch custom none",
                "shader fractal",
            ),
            r("palette", "ultraviolet acid ember ice mono rave toxic sunset", "palette ember"),
            r("hue", "0–1 around the colour wheel", "hue 0.62"),
            r("sat", "0 grey, 1 full colour", "sat 0.9"),
            r("bright", "exposure, 0–2", "bright 0.8"),
            r("speed", "how fast the shader moves", "speed 1.2"),
            r("zoom", "camera distance", "zoom 1.4"),
            r("warp", "the shader's own bend parameter", "warp 0.6"),
            r("glow", "shader glow amount", "glow 0.5"),
            r("grain", "film grain", "grain 0.2"),
            r("flash", "white flash; route a hit into it", "flash <- kick.hit * 0.7"),
            r("spin", "rotation speed", "spin 0.3"),
            r("size", "feature size", "size 1.2"),
            r("bloom", "post-process bloom strength (0–3), half-res bright/blur", "bloom <- 0.6 + crowd * 0.4"),
            r("trails", "feedback-trail decay, 0–0.97 (ping-pong FBOs)", "trails 0.4"),
            r("glitch", "composite glitch slices, 0–1 (reacts to kick)", "glitch 0.15"),
            r("aberration", "radial chromatic aberration", "aberration 0.3"),
            r("scan", "CRT scanline amount, 0–1", "scan 0.12"),
            r("particles", "GPGPU curl-noise particle layer (WebGL2 float FBOs)", "particles 0.5"),
            r("layer", "second built-in shader rendered as an additive layer", "layer rings"),
            r("layer_mix", "opacity of the second layer, 0–1", "layer_mix 0.18"),
            r("overlay", "additive custom-shader overlay on top of a built-in base", "overlay 0.3"),
        ],
    },
    RefSection {
        title: "Signals",
        blurb: "Numbers that move. Only after `<-` in `stage`.",
        rows: &[
            r("kick.hit", "spikes to 1 on every kick", "flash <- kick.hit * 0.6"),
            r("track.amp", "that track's level right now", "glow <- bass.amp * 1.5"),
            r("crowd", "how hard the room is tapping, 0–1 (`/crowd` page)", "zoom <- 1 + crowd * 0.8"),
            r("crowd.chill", "the inverse: rises as the room goes quiet", "hue <- 0.5 + crowd.chill * 0.3"),
            r("crowd.energy", "same as `crowd`, spelled out", "flash <- crowd.energy * 0.9"),
            r("bar", "bars since the set started", "hue <- fract(bar * 0.12)"),
            r("beat", "beats since the set started", "zoom <- 1 + abs(sin(beat * 3.14)) * 0.3"),
            r("time", "seconds since the set started", "warp <- 0.5 + sin(time) * 0.2"),
            r("bpm", "the current tempo", "speed <- bpm / 128"),
            r("math", "sin cos tanh abs floor fract min max pow nz", "glow <- abs(sin(time * 2))"),
        ],
    },
    RefSection {
        title: "Master chain",
        blurb: "The last thing that touches the mix, and then the limiter.",
        rows: &[
            r("eq_low", "low shelf gain in dB", "eq_low 1.5"),
            r("eq_high", "high shelf gain in dB", "eq_high 1.0"),
            r("glue", "bus compression, 0–1", "glue 0.3"),
            r("ceiling", "limiter ceiling, 0.8–1.0", "ceiling 0.95"),
            r("ir", "convolution reverb impulse response WAV (stereo supported); send with `conv`", "ir \"samples/iron/plate_ir.wav\""),
            r("render", "then measure it: render --report", "algorust render song.pls --report"),
        ],
    },
    RefSection {
        title: "Track mix",
        blurb: "Per-track mix bus: shelves, compression and the second reverb send.",
        rows: &[
            r("comp", "compressor 0..1 on this track (8 ms / 150 ms)", "comp 0.35"),
            r("eq_low", "track low shelf in dB (+/-12)", "eq_low 1.2"),
            r("eq_high", "track high shelf in dB (+/-12)", "eq_high 1.5"),
            r("conv", "convolution reverb send 0..1 (needs top-level `ir`)", "conv 0.35"),
        ],
    },
    RefSection {
        title: "Samples and loops",
        blurb: "Play a WAV as an instrument.",
        rows: &[
            r("sample", "a WAV on disk (stereo kept); repeat the line for a round-robin bank", "sample \"samples/break.wav\""),
            r("loop", "1 makes it loop for the note length", "loop 1"),
            r("stretch", "WSOLA time-stretch ratio, pitch preserved (>1 longer)", "stretch 1.25"),
            r("tempo", "source BPM; stretches sample to the patch tempo (pitch preserved)", "tempo 136.9"),
            r("autoslice", "1 = detect transients and slice on them", "autoslice 1"),
            r("slice", "split the sample into N equal slices", "slice 16"),
            r("slices", "per-step slice index pattern", "slices \"0 2 1 3\""),
            r("offset", "play from this fraction of the sample (0..1)", "offset 0.25"),
            r("span", "play this fraction of the sample (0..1)", "span 0.5"),
            r("pitch", "semitones, or a rate multiplier", "pitch -3"),
        ],
    },
    RefSection {
        title: "From the outside",
        blurb: "The same engine, driven by something other than the editor.",
        rows: &[
            r("osc", "serve --osc 9000, then:", "/track/hat/cutoff 4200"),
            r("osc master", "master gain from a controller", "/master/gain 0.9"),
            r("osc hush", "silence everything", "/hush"),
            r("crowd page", "the audience taps; `crowd` drives the patch", "open /crowd on a phone"),
            r("cue", "apply the editor on the next bar line", "POST /cue"),
            r("critic", "it says something after 16 static bars", "POST /critic/fill"),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::SECTIONS;

    #[test]
    fn every_row_has_something_to_insert() {
        for s in SECTIONS {
            for row in s.rows {
                assert!(!row.key.is_empty(), "{} has a nameless row", s.title);
                assert!(
                    !row.insert.trim().is_empty(),
                    "{}/{} inserts nothing",
                    s.title,
                    row.key
                );
                assert!(!row.text.trim().is_empty(), "{}/{} explains nothing", s.title, row.key);
            }
        }
    }

    #[test]
    fn no_section_repeats_a_key() {
        for s in SECTIONS {
            let mut seen: Vec<&str> = Vec::new();
            for row in s.rows {
                assert!(!seen.contains(&row.key), "{} repeats {}", s.title, row.key);
                seen.push(row.key);
            }
        }
    }

    #[test]
    fn the_core_vocabulary_is_covered() {
        let all: Vec<&str> = SECTIONS.iter().flat_map(|s| s.rows.iter().map(|r| r.key)).collect();
        for k in [
            "bpm", "track", "seq", "notes", "osc", "cutoff", "duck", "automate", "arrange",
            "stage", "flash", "crowd", "glue", "ceiling", "sample", "euclid",
        ] {
            assert!(all.contains(&k), "the reference never mentions `{k}`");
        }
    }
}
