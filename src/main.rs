//! Algorust CLI: render, play live, serve the editor, and set an agent loose.

use std::collections::HashMap;
use std::fs;
use std::io::IsTerminal;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use algorust::agent::{self, Director};
use algorust::engine::{self, Engine, Shared};
use algorust::measure;
use algorust::patch::{self, Patch};
use algorust::{VERSION, live, parser, server, wav};

const ACID: &str = include_str!("../examples/acid.pls");
const FIRESTARTER: &str = include_str!("../examples/firestarter.pls");
const BREATHE: &str = include_str!("../examples/breathe.pls");
const BREAKS: &str = include_str!("../examples/breaks.pls");
const HYPNO: &str = include_str!("../examples/hypnotic.pls");
const RAVE: &str = include_str!("../examples/rave.pls");
const IRON_PENDULUM: &str = include_str!("../examples/iron_pendulum.pls");
const SYNTHETIC_HELL: &str = include_str!("../examples/synthetic_hell.pls");
const METAL_PENDULUM: &str = include_str!("../examples/metal_pendulum.pls");
const HYBRID_STATIC: &str = include_str!("../examples/hybrid_static.pls");
const ICH_WILL: &str = include_str!("../examples/ich_will.pls");

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() {
        usage();
        std::process::exit(2);
    }
    let ctx = Ctx::parse(&argv[1..]);
    let code = match argv[0].as_str() {
        "check" => cmd_check(&ctx),
        "render" => cmd_render(&ctx),
        "play" => cmd_play(&ctx, false),
        "auto" => cmd_auto(&ctx),
        "serve" => cmd_serve(&ctx),
        "set" => cmd_set(&ctx),
        "tutorial" | "learn" => cmd_tutorial(&ctx),
        "ask" => cmd_ask(&ctx),
        "demo" => cmd_demo(&ctx),
        "help" | "-h" | "--help" => {
            usage();
            0
        }
        "version" | "-V" | "--version" => {
            println!("algorust {VERSION}");
            0
        }
        other => {
            eprintln!("unknown command `{other}`\n");
            usage();
            2
        }
    };
    std::process::exit(code);
}

// ---------------------------------------------------------------------------
// Argument parsing
// ---------------------------------------------------------------------------

struct Ctx {
    positional: Vec<String>,
    flags: HashMap<String, String>,
}

impl Ctx {
    fn parse(args: &[String]) -> Ctx {
        let mut positional = Vec::new();
        let mut flags = HashMap::new();
        let mut i = 0;
        while i < args.len() {
            let a = &args[i];
            if let Some(rest) = a.strip_prefix("--") {
                if let Some((k, v)) = rest.split_once('=') {
                    flags.insert(k.to_string(), v.to_string());
                } else if i + 1 < args.len() && !args[i + 1].starts_with('-') {
                    flags.insert(rest.to_string(), args[i + 1].clone());
                    i += 1;
                } else {
                    flags.insert(rest.to_string(), "true".into());
                }
            } else if let Some(short) = a.strip_prefix('-') {
                let long = match short {
                    "o" => "out",
                    "p" => "port",
                    "s" => "seconds",
                    "m" => "minutes",
                    other => other,
                };
                if i + 1 < args.len() && !args[i + 1].starts_with('-') {
                    flags.insert(long.to_string(), args[i + 1].clone());
                    i += 1;
                } else {
                    flags.insert(long.to_string(), "true".into());
                }
            } else {
                positional.push(a.clone());
            }
            i += 1;
        }
        Ctx { positional, flags }
    }

    fn file(&self) -> Option<&str> {
        self.positional.first().map(|s| s.as_str())
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.flags.get(key).map(|s| s.as_str())
    }

    fn num(&self, key: &str, default: f64) -> f64 {
        self.get(key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    fn has(&self, key: &str) -> bool {
        self.flags.contains_key(key)
    }
}

fn usage() {
    let t = std::io::stdout().is_terminal();
    let (b, d, r) = if t {
        ("\x1b[1m", "\x1b[2m", "\x1b[0m")
    } else {
        ("", "", "")
    };
    println!("{b}algorust {VERSION}{r} — live-coding language, engine and rig for algoraves\n");
    println!("{b}USAGE{r}");
    println!("  algorust check  <file.pls>              compile and print the patch structure");
    println!("  algorust render <file.pls> [options]    render audio offline to WAV");
    println!("  algorust play   <file.pls>              play live, hot-reload on save");
    println!("  algorust auto   <file.pls> [options]    agent directs a full set");
    println!("  algorust serve  [file.pls] [options]    editor + visuals (no file = blank)");
    println!("  algorust ask    \"<prompt>\" [options]    agent writes a patch from words");
    println!("  algorust set    <file.set> [options]    render a whole set, crossfaded");
    println!("  algorust tutorial [--lesson n]        ten guided lessons, checked as you go");
    println!("  algorust demo   [acid|breaks|hypnotic|rave|firestarter|breathe|iron|metal]");
    println!("  algorust help\n");
    println!("{b}OPTIONS{r}");
    println!("  --out, -o <path>     output WAV (render/ask)      [default algorust.wav]");
    println!("  --seconds, -s <n>    render length                [default 16]");
    println!("  --minutes, -m <n>    set length in minutes (auto/render)");
    println!("  --tail <n>           extra seconds for reverb tails [default 1.5]");
    println!("  --sr <n>             sample rate                  [default 48000]");
    println!("  --seed <n>           override the patch seed");
    println!("  --port, -p <n>       server port                  [default 8080]");
    println!("  --host <ip>          server bind address          [default 127.0.0.1]");
    println!("  --no-audio           serve without opening the audio device");
    println!("  --report             print the section and loudness table");
    println!("  --lufs <n>           normalise to an integrated loudness target");
    println!("  --stems <dir>        also write one WAV per track plus master.wav");
    println!("  --analyze            stereo/spectrum/spectrogram/stem loudness report");
    println!("  --ref <path.wav>     reference WAV for loudness comparison");
    println!("  --ref-lufs <n>       loudness target for --analyze        [default -9]");
    println!("  --osc <n>            serve: listen for OSC on this UDP port");
    println!("  --max-flash-hz <n>   serve: strobe limit for `flash`      [default 3]");
    println!("  --epilepsy-ok        serve: lift the strobe limit");
    println!("  --play               play an `ask` result immediately\n");
    println!("{b}PULSE QUICK START{r}");
    println!("  bpm 132 / scale minor / inst / track / stage with `hue <- bass.amp`.");
    println!("  {d}Full cheat sheet: `algorust demo acid`, or the panel's “cheat sheet”.{r}\n");
    println!("{d}LLM agent: set PULSE_API_KEY (and optionally PULSE_API_BASE, PULSE_MODEL).{r}");
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

fn read_source(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read `{path}`: {e}"))
}

fn load(path: &str) -> Result<(String, Patch), String> {
    let src = read_source(path)?;
    match patch::compile(&src) {
        Ok(p) => Ok((src, p)),
        Err(errs) => Err(parser::render_diagnostics(&src, &errs)),
    }
}

fn cmd_check(ctx: &Ctx) -> i32 {
    let Some(path) = ctx.file() else {
        eprintln!("check needs a file: algorust check examples/acid.pls");
        return 2;
    };
    match load(path) {
        Ok((_, p)) => {
            println!("ok — {path}");
            print!("{}", p.summary());
            0
        }
        Err(msg) => {
            eprint!("{msg}");
            1
        }
    }
}

fn cmd_render(ctx: &Ctx) -> i32 {
    let Some(path) = ctx.file() else {
        eprintln!("render needs a file: algorust render examples/acid.pls -o out.wav");
        return 2;
    };
    let (_, patch) = match load(path) {
        Ok(v) => v,
        Err(msg) => {
            eprint!("{msg}");
            return 1;
        }
    };
    let seconds = if ctx.has("minutes") {
        ctx.num("minutes", 1.0) * 60.0
    } else {
        ctx.num("seconds", 16.0)
    };
    let tail = ctx.num("tail", 1.5);
    let sr = ctx.num("sr", 48000.0) as u32;
    let out = ctx.get("out").unwrap_or("algorust.wav");
    let patch = apply_seed(patch, ctx);

    println!("rendering {} · {:.1}s @ {} Hz", out, seconds + tail, sr);
    print!("{}", patch.summary());

    let started = Instant::now();
    let (mut samples, meters) = engine::render_offline(patch.clone(), seconds + tail, sr as f32);

    // Loudness target: scale, then re-limit so the ceiling still holds.
    if ctx.has("lufs") {
        let target = ctx.num("lufs", -9.0) as f32;
        let was = measure::lufs(&samples, sr as f32);
        measure::normalise(&mut samples, sr as f32, target, patch.ceiling);
        println!(
            "loudness {:.1} → {:.1} LUFS (target {:.1})",
            was,
            measure::lufs(&samples, sr as f32),
            target
        );
    }

    let stats = wav::analyse(&samples);
    if let Err(e) = wav::write_wav(Path::new(out), &samples, sr, 2) {
        eprintln!("could not write {out}: {e}");
        return 1;
    }

    // Stems: one pass, every track on its own file, plus the mix.
    if let Some(dir) = ctx.get("stems") {
        if let Err(e) = render_stems(&patch, Path::new(dir), seconds + tail, sr) {
            eprintln!("could not write stems to {dir}: {e}");
            return 1;
        }
        println!("stems → {dir} ({} tracks + master.wav)", patch.tracks.len());
    }

    if ctx.has("report") {
        println!(
            "\n{}",
            measure::report(&patch, &samples, sr as f32, seconds)
        );
    }

    if ctx.has("analyze") {
        let target = ctx.num("ref-lufs", -9.0) as f32;
        let mut ref_lufs: Option<f32> = None;
        if let Some(rpath) = ctx.get("ref") {
            match algorust::sample::load(Path::new(rpath)) {
                Ok(r) => {
                    let mut inter = Vec::with_capacity(r.data.len() * 2);
                    for i in 0..r.data.len() {
                        let l = r.data[i];
                        let right = r.data_r.as_ref().map(|ch| ch[i]).unwrap_or(l);
                        inter.push(l);
                        inter.push(right);
                    }
                    let lv = measure::lufs(&inter, r.rate);
                    if (r.rate - sr as f32).abs() > 1.0 {
                        println!(
                            "note: reference is {:.0} Hz (mix is {sr} Hz); LUFS coefficients assume 48 kHz",
                            r.rate
                        );
                    }
                    ref_lufs = Some(lv);
                }
                Err(e) => println!("could not read reference `{rpath}`: {e}"),
            }
        }
        print!(
            "\n{}",
            measure::analyze(&patch, &samples, sr as f32, seconds, target, ref_lufs)
        );
        if let Some(dir) = ctx.get("stems") {
            print!("{}", stem_table(&patch, Path::new(dir)));
        }
    }

    println!(
        "\npeak {:.3} · rms {:.3} · silent {:.0}% · {:.0} bars · {:.2}s to render",
        stats.peak,
        stats.rms,
        stats.silent_fraction * 100.0,
        meters.bar(),
        started.elapsed().as_secs_f32()
    );
    if stats.nan > 0 {
        eprintln!("warning: {} non-finite samples were produced", stats.nan);
    }
    if stats.peak < 0.01 {
        eprintln!("warning: the render is nearly silent — check your gains");
    }
    println!(
        "wrote {out} ({} KB)",
        fs::metadata(out).map(|m| m.len() / 1024).unwrap_or(0)
    );
    0
}

/// Per-stem loudness table, read back from the WAVs `--stems` wrote.
fn stem_table(patch: &Patch, dir: &Path) -> String {
    let mut rows: Vec<(f32, f32, String)> = Vec::new();
    let mut names: Vec<String> = patch.tracks.iter().map(|t| t.name.clone()).collect();
    names.push("master".into());
    for name in names {
        let safe: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let path = dir.join(format!("{safe}.wav"));
        let Ok(smp) = algorust::sample::load(&path) else {
            continue;
        };
        let n = smp.data.len().max(1);
        let mut ss = 0.0f64;
        let mut peak = 0.0f32;
        for i in 0..smp.data.len() {
            let l = smp.data[i];
            let r = smp.data_r.as_ref().map(|ch| ch[i]).unwrap_or(l);
            ss += (l * l + r * r) as f64;
            peak = peak.max(l.abs()).max(r.abs());
        }
        let rms = (ss / (2.0 * n as f64)).sqrt() as f32;
        let db = |x: f32| if x <= 1e-9 { -120.0 } else { 20.0 * x.log10() };
        rows.push((db(rms), db(peak), name));
    }
    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out = String::new();
    out.push_str("  stem loudness (sorted loudest first)\n");
    out.push_str("    track            rms       peak\n");
    for (r, p, name) in rows {
        out.push_str(&format!("    {:<15} {:6.1} dB {:6.1} dB\n", name, r, p));
    }
    out
}

/// Renders the mix and every track's contribution in one pass, writing stems
/// as it goes so a long song does not sit in memory.
fn render_stems(patch: &Patch, dir: &Path, seconds: f64, sr: u32) -> std::io::Result<()> {
    use algorust::wav::StreamWav;
    std::fs::create_dir_all(dir)?;
    let frames = (seconds * sr as f64) as u32;
    let shared = Shared::new(patch);
    let mut eng = Engine::new(patch.clone(), sr as f32, shared);
    let mut files = Vec::with_capacity(patch.tracks.len());
    for t in &patch.tracks {
        let safe: String = t
            .name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        files.push(StreamWav::create(
            &dir.join(format!("{safe}.wav")),
            frames,
            sr,
            2,
        )?);
    }
    let mut master = StreamWav::create(&dir.join("master.wav"), frames, sr, 2)?;
    let mut taps: Vec<(usize, f32, f32)> = Vec::new();
    let mut track_buf: Vec<Vec<f32>> = vec![Vec::with_capacity(8192); patch.tracks.len()];
    let mut mix: Vec<f32> = Vec::with_capacity(8192);
    for _ in 0..frames {
        let (l, r) = eng.next_stereo_collect(&mut taps);
        for (i, buf) in track_buf.iter_mut().enumerate() {
            match taps.iter().find(|(t, _, _)| *t == i) {
                Some((_, a, b)) => {
                    buf.push(*a);
                    buf.push(*b);
                }
                None => {
                    buf.push(0.0);
                    buf.push(0.0);
                }
            }
        }
        mix.push(l);
        mix.push(r);
        if mix.len() >= 8192 {
            master.write(&mix)?;
            mix.clear();
            for (i, f) in files.iter_mut().enumerate() {
                f.write(&track_buf[i])?;
                track_buf[i].clear();
            }
        }
    }
    if !mix.is_empty() {
        master.write(&mix)?;
        for (i, f) in files.iter_mut().enumerate() {
            f.write(&track_buf[i])?;
        }
    }
    master.finish()?;
    for f in files {
        f.finish()?;
    }
    Ok(())
}

/// A `.set` file is a list of patches with a bar count each; `algorust set`
/// renders them into one continuous file with equal-power crossfades.
fn cmd_set(ctx: &Ctx) -> i32 {
    let Some(path) = ctx.file().map(|s| s.to_string()) else {
        eprintln!("set needs a file: algorust set live.set --out dir");
        return 2;
    };
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("cannot read {path}: {e}");
            return 1;
        }
    };
    let root = Path::new(&path)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let out_dir = ctx.get("out").unwrap_or("set").to_string();
    let sr = ctx.num("sr", 48000.0) as u32;
    let mut entries: Vec<(String, f64)> = Vec::new();
    let mut xfade_bars = 2.0;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        let Some(file) = it.next() else { continue };
        if file == "xfade" {
            if let Some(v) = it.next().and_then(|v| v.parse::<f64>().ok()) {
                xfade_bars = v.clamp(0.0, 16.0);
            }
            continue;
        }
        let bars = it
            .next()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(32.0);
        entries.push((file.to_string(), bars.max(1.0)));
    }
    if entries.is_empty() {
        eprintln!("{path} lists no patches (one per line: <file.pls> <bars>)");
        return 1;
    }
    if let Err(e) = fs::create_dir_all(&out_dir) {
        eprintln!("cannot create {out_dir}: {e}");
        return 1;
    }
    println!("set of {} patches → {out_dir}", entries.len());
    let mut mixed: Vec<f32> = Vec::new();
    for (i, (file, bars)) in entries.iter().enumerate() {
        let full = root.join(file);
        let (_, patch) = match load(full.to_str().unwrap_or_default()) {
            Ok(v) => v,
            Err(msg) => {
                eprint!("{msg}");
                return 1;
            }
        };
        let bar_secs = 4.0 * 60.0 / patch.bpm;
        let seconds = bars * bar_secs;
        println!(
            "  {:>2}. {:<28} {:>5.0} bars · {:.0}s · {:.0} bpm",
            i + 1,
            file,
            bars,
            seconds,
            patch.bpm
        );
        let (samples, _) = engine::render_offline(patch.clone(), seconds, sr as f32);
        let safe: String = patch
            .title
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        let stem = Path::new(&out_dir).join(format!("{:02}_{}.wav", i + 1, safe.trim_matches('_')));
        let _ = wav::write_wav(&stem, &samples, sr, 2);
        let fade = (xfade_bars * bar_secs * sr as f64) as usize * 2;
        if mixed.is_empty() {
            mixed = samples;
        } else {
            crossfade(&mut mixed, &samples, fade);
        }
    }
    let out = Path::new(&out_dir).join("set.wav");
    if let Err(e) = wav::write_wav(&out, &mixed, sr, 2) {
        eprintln!("could not write {}: {e}", out.display());
        return 1;
    }
    let stats = wav::analyse(&mixed);
    println!(
        "\nwrote {} ({:.1} min, peak {:.3}, {:.1} LUFS)",
        out.display(),
        mixed.len() as f64 / 2.0 / sr as f64 / 60.0,
        stats.peak,
        measure::lufs(&mixed, sr as f32)
    );
    0
}

/// Equal-power crossfade: the tail of `into` and the head of `next` overlap.
fn crossfade(into: &mut Vec<f32>, next: &[f32], frames: usize) {
    let n = (frames * 2).min(into.len()).min(next.len());
    if n == 0 {
        into.extend_from_slice(next);
        return;
    }
    let start = into.len() - n;
    for i in 0..n / 2 {
        let t = (i as f32 / (n / 2) as f32) * std::f32::consts::FRAC_PI_2;
        let (a, b) = (t.cos(), t.sin());
        into[start + 2 * i] = into[start + 2 * i] * a + next[2 * i] * b;
        into[start + 2 * i + 1] = into[start + 2 * i + 1] * a + next[2 * i + 1] * b;
    }
    into.extend_from_slice(&next[n..]);
}

/// `algorust tutorial` — a guided course, one file per lesson.
fn cmd_tutorial(ctx: &Ctx) -> i32 {
    use algorust::tutorial::{self, LESSONS};

    if ctx.has("list") {
        for l in LESSONS {
            println!("{:>2}. {}", l.id, l.title);
        }
        return 0;
    }

    // `--check N [file]`: non-interactive, used by tests and by editors.
    if let Some(raw) = ctx.get("check") {
        let Ok(id) = raw.parse::<usize>() else {
            eprintln!("--check needs a lesson number");
            return 2;
        };
        let path = match ctx.file().map(std::path::PathBuf::from) {
            Some(p) => p,
            None => match tutorial::ensure_starter(id) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("cannot create the lesson file: {e}");
                    return 1;
                }
            },
        };
        let src = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("cannot read {}: {e}", path.display());
                return 1;
            }
        };
        return match tutorial::requirements(id, &src) {
            Ok(reqs) => {
                for r in &reqs {
                    if r.ok {
                        println!("  ✓ {}", r.label);
                    } else if r.detail.is_empty() {
                        println!("  ✗ {}", r.label);
                    } else {
                        println!("  ✗ {} ({})", r.label, r.detail);
                    }
                }
                if tutorial::passed(&reqs) {
                    println!(
                        "\n✓ lesson {id} passed — {}",
                        tutorial::lesson(id).unwrap().title
                    );
                    0
                } else {
                    println!("\nnot yet — {} thing(s) to fix", reqs.iter().filter(|r| !r.ok).count());
                    1
                }
            }
            Err(e) => {
                println!("{e}");
                1
            }
        };
    }

    let start = ctx
        .get("lesson")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or_else(|| tutorial::load_progress().next())
        .clamp(1, LESSONS.len());

    println!(
        "algorust tutorial — {} lessons, your files go in ./tutorial",
        LESSONS.len()
    );
    println!(
        "edit the file in any editor, save, then press Enter here. q quits, h hints, r renders.\n"
    );

    let mut id = start;
    while let Some(l) = tutorial::lesson(id) {
        let path = match tutorial::ensure_starter(id) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("cannot write {}: {e}", tutorial::lesson_path(id).display());
                return 1;
            }
        };
        println!("── lesson {}/{} · {}\n", l.id, LESSONS.len(), l.title);
        println!("{}\n", l.idea);
        println!("TASK: {}\n", l.task);
        println!("file: {}\n", path.display());

        let mut passed = false;
        loop {
            print!("[enter] check · [h]int · [r]ender · [s]kip · [q]uit > ");
            use std::io::Write as _;
            let _ = std::io::stdout().flush();
            let mut line = String::new();
            if std::io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
                println!();
                return 0;
            }
            match line.trim() {
                "q" => {
                    let p = tutorial::load_progress();
                    tutorial::save_progress(&p);
                    println!("progress saved — rerun to continue at lesson {id}");
                    return 0;
                }
                "s" => {
                    println!("skipping lesson {id}\n");
                    break;
                }
                "h" => {
                    println!("hint: {}\n", l.hint);
                    continue;
                }
                "r" => {
                    if let Err(e) = render_lesson(id, &path) {
                        println!("cannot render: {e}\n");
                    }
                    continue;
                }
                _ => {}
            }

            let src = match fs::read_to_string(&path) {
                Ok(s) => s,
                Err(e) => {
                    println!("cannot read {}: {e}\n", path.display());
                    continue;
                }
            };
            match tutorial::check(id, &src) {
                Ok(()) => {
                    println!("✓ {}", l.title);
                    if let Err(e) = render_lesson(id, &path) {
                        println!("  (render failed: {e})");
                    }
                    let mut p = tutorial::load_progress();
                    p.mark(id);
                    tutorial::save_progress(&p);
                    println!();
                    passed = true;
                    break;
                }
                Err(e) => println!("not yet: {e}\n"),
            }
        }
        let _ = passed;
        id += 1;
    }

    println!(
        "That is all ten. Next: `algorust serve examples/firestarter.pls` and read the source of the two studies."
    );
    0
}

/// Renders eight bars of a lesson file next to it, so the learner can hear it.
fn render_lesson(_id: usize, path: &Path) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let patch = patch::compile(&text).map_err(|errs| {
        errs.iter()
            .map(|e| format!("line {}: {}", e.line, e.msg))
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    let bars = 8.0;
    let seconds = bars * 4.0 * 60.0 / patch.bpm;
    let (samples, _) = engine::render_offline(patch, seconds + 1.0, 48_000.0);
    let out = path.with_extension("wav");
    wav::write_wav(&out, &samples, 48_000, 2).map_err(|e| e.to_string())?;
    println!("  ↳ {}", out.display());
    println!("    play it: algorust play {}", out.display());
    Ok(())
}

fn cmd_play(ctx: &Ctx, auto: bool) -> i32 {
    let Some(path) = ctx.file().map(|s| s.to_string()) else {
        eprintln!("play needs a file: algorust play examples/acid.pls");
        return 2;
    };
    let (src, patch) = match load(&path) {
        Ok(v) => v,
        Err(msg) => {
            eprint!("{msg}");
            return 1;
        }
    };
    let patch = apply_seed(patch, ctx);
    print!("{}", patch.summary());
    let shared = Shared::new(&patch);
    *shared.source.lock().unwrap() = src;
    shared.auto.store(auto, Ordering::Relaxed);

    if ctx.has("no-audio") {
        println!("--no-audio: run `algorust serve {path}` for the visuals instead");
        return 1;
    }

    let _audio = match live::start(shared.clone(), patch) {
        Ok(a) => {
            println!("audio: {} · {} Hz · {} ch", a.device, a.sr, a.channels);
            a
        }
        Err(e) => {
            eprintln!("audio unavailable: {e}");
            eprintln!(
                "hint: use `algorust render` for offline audio, or build with --features audio"
            );
            return 1;
        }
    };
    if auto {
        println!(
            "agent is directing the set\n{}",
            agent::describe_sections(30.0, shared.meters().bpm() as f64)
        );
        spawn_live_director(shared.clone());
    }
    println!("playing — edit {path} and save to hot-swap. Ctrl+C to stop.\n");

    let mut last = modified(&path);
    let mut tick = Instant::now();
    let mut printed_log = 0usize;
    loop {
        thread::sleep(Duration::from_millis(250));
        if modified(&path) != last {
            last = modified(&path);
            match load(&path) {
                Ok((src, p)) => {
                    *shared.source.lock().unwrap() = src;
                    if let Ok(mut slot) = shared.patch.lock() {
                        *slot = Some(p.clone());
                    }
                    shared.queue_patch(p.clone());
                    println!("↻ reloaded {} — {} tracks", path, p.tracks.len());
                }
                Err(msg) => eprintln!("✗ not reloaded\n{msg}"),
            }
        }
        if tick.elapsed() > Duration::from_millis(2000) {
            tick = Instant::now();
            println!("{}", meter_line(&shared));
        }
        let log = shared.log.lock().map(|l| l.clone()).unwrap_or_default();
        while printed_log < log.len() {
            println!("  ⚡ {}", log[printed_log]);
            printed_log += 1;
        }
    }
}

/// What `serve` opens when you name no file: a blank slate with the first
/// move written down, nothing loaded, nothing playing.
const BLANK_PATCH: &str = r#"# untitled patch — nothing is loaded yet
#
# add a track and press RUN (or CUE to land it on the next bar):
#
# track kick {
#   seq "x...x...x...x..."
#   step 1/16
#   sound kick
#   gain 1.0
# }
"#;

fn cmd_serve(ctx: &Ctx) -> i32 {
    let (src, patch, watch) = match ctx.file() {
        Some(path) => {
            let path = path.to_string();
            match load(&path) {
                Ok((src, patch)) => (src, patch, Some(path)),
                Err(msg) => {
                    eprint!("{msg}");
                    return 1;
                }
            }
        }
        None => match crate::patch::compile(BLANK_PATCH) {
            Ok(patch) => {
                println!("new patch — nothing loaded, nothing playing");
                (BLANK_PATCH.to_string(), patch, None)
            }
            Err(e) => {
                eprintln!("blank patch does not compile: {e:?}");
                return 1;
            }
        },
    };
    let patch = apply_seed(patch, ctx);
    let port = ctx.num("port", 8080.0) as u16;
    let host = ctx.get("host").unwrap_or("127.0.0.1").to_string();
    let shared = Shared::new(&patch);
    if ctx.has("osc") {
        let osc_port = ctx.num("osc", 9000.0) as u16;
        match server::start_osc(shared.clone(), osc_port) {
            Ok(()) => println!("osc → udp 127.0.0.1:{osc_port} (e.g. /track/hat/cutoff 3000)"),
            Err(e) => eprintln!("osc unavailable on {osc_port}: {e}"),
        }
    }
    *shared.source.lock().unwrap() = src;
    println!(
        "{}",
        shared
            .settings
            .lock()
            .map(|s| s.describe())
            .unwrap_or_default()
    );

    if !ctx.has("no-audio") {
        let _audio = match live::start(shared.clone(), patch.clone()) {
            Ok(a) => {
                println!("audio: {} · {} Hz · {} ch", a.device, a.sr, a.channels);
                Some(a)
            }
            Err(e) => {
                eprintln!("audio unavailable ({e}) — running a silent engine for the visuals");
                if let Ok(mut s) = shared.status.lock() {
                    *s = "no audio device · visuals clock only".into();
                }
                live::start_virtual(shared.clone(), patch.clone());
                None
            }
        };
        serve_loop(shared, watch, host, port);
    } else {
        println!("--no-audio: visuals driven by an internal clock");
        live::start_virtual(shared.clone(), patch.clone());
        serve_loop(shared, watch, host, port);
    }
    0
}

fn serve_loop(shared: Arc<Shared>, path: Option<String>, host: String, port: u16) {
    // Hot-reload the file while the server runs. A blank patch has no file to
    // watch, so there is nothing to reload.
    if let Some(path) = path.clone() {
        let shared = shared.clone();
        thread::spawn(move || {
            let mut last = modified(&path);
            loop {
                thread::sleep(Duration::from_millis(400));
                if modified(&path) != last {
                    last = modified(&path);
                    match load(&path) {
                        Ok((src, p)) => {
                            *shared.source.lock().unwrap() = src;
                            if let Ok(mut slot) = shared.patch.lock() {
                                *slot = Some(p.clone());
                            }
                            shared.queue_patch(p);
                            println!("↻ reloaded {}", path);
                        }
                        Err(msg) => eprintln!("✗ not reloaded\n{msg}"),
                    }
                }
            }
        });
    }

    println!("editor → open the printed URL. Ctrl+C to stop.");
    if let Err(e) = server::serve(shared, server::ServerOpts { host, port }) {
        eprintln!("{e}");
    }
}

fn cmd_auto(ctx: &Ctx) -> i32 {
    let Some(path) = ctx.file().map(|s| s.to_string()) else {
        eprintln!("auto needs a file: algorust auto examples/acid.pls --out set.wav");
        return 2;
    };
    if ctx.has("out") {
        cmd_auto_offline(ctx, &path)
    } else {
        cmd_play(ctx, true)
    }
}

fn cmd_auto_offline(ctx: &Ctx, path: &str) -> i32 {
    let (_, patch) = match load(path) {
        Ok(v) => v,
        Err(msg) => {
            eprint!("{msg}");
            return 1;
        }
    };
    let minutes = ctx.num("minutes", 8.0);
    let sr = ctx.num("sr", 48000.0) as f32;
    let out = ctx.get("out").unwrap_or("algorust-set.wav");
    let seed = ctx.num("seed", 7.0) as u64;
    let total = Director::total_bars(minutes, patch.bpm);
    let mut p = patch.clone();
    let shared = Shared::new(&p);
    let mut engine = Engine::new(p.clone(), sr, shared.clone());
    let samples_per_bar = (4.0 * 60.0 / p.bpm * sr as f64) as usize;
    let total_samples = (minutes * 60.0 * sr as f64) as usize;
    let mut out_buf: Vec<f32> = Vec::with_capacity(total_samples * 2);
    let mut director = Director::new(seed);
    let mut bar = 0.0;
    let started = Instant::now();

    println!(
        "agent set · {:.1} minutes · {:.0} bars @ {:.0} bpm",
        minutes, total, p.bpm
    );
    println!("{}", agent::describe_sections(minutes, p.bpm));
    while bar < total {
        let lines = director.tick(&mut p, bar, total);
        shared.queue_ramps(director.drain_ramps());
        if !lines.is_empty() {
            for l in &lines {
                println!("{l}");
            }
            shared.queue_patch(p.clone());
        }
        for _ in 0..samples_per_bar {
            let (l, r) = engine.next_stereo();
            out_buf.push(l);
            out_buf.push(r);
        }
        bar += 1.0;
    }
    let stats = wav::analyse(&out_buf);
    // Sets should end, not stop: fade the last 3 seconds.
    let frames = out_buf.len() / 2;
    let fade = (3.0 * sr as f64) as usize;
    if fade > 0 && frames > fade {
        for i in 0..fade {
            let g = i as f32 / fade as f32;
            let idx = frames - fade + i;
            out_buf[idx * 2] *= g;
            out_buf[idx * 2 + 1] *= g;
        }
    }
    if let Err(e) = wav::write_wav(Path::new(out), &out_buf, sr as u32, 2) {
        eprintln!("could not write {out}: {e}");
        return 1;
    }
    println!(
        "\n{} moves · peak {:.3} · rms {:.3} · rendered in {:.1}s · wrote {out} ({} KB)",
        director.moves,
        stats.peak,
        stats.rms,
        started.elapsed().as_secs_f32(),
        fs::metadata(out).map(|m| m.len() / 1024).unwrap_or(0)
    );
    0
}

fn cmd_ask(ctx: &Ctx) -> i32 {
    let prompt = ctx.positional.join(" ");
    if prompt.trim().is_empty() {
        eprintln!("ask needs a prompt: algorust ask \"dark acid techno at 140\"");
        return 2;
    }
    let seed = ctx.num("seed", now_seed() as f64) as u64;
    let (src, used) = match agent::Llm::from_env() {
        Ok(llm) => match agent::generate(&prompt, &llm) {
            Ok((src, _)) => (src, "llm"),
            Err(e) => {
                eprintln!("agent error: {e}\nfalling back to the offline composer");
                (agent::generate_offline(&prompt, seed).0, "offline")
            }
        },
        Err(e) => {
            println!("note: {e} — using the offline composer");
            (agent::generate_offline(&prompt, seed).0, "offline")
        }
    };
    let out = ctx.get("out").map(|s| s.to_string());
    if let Some(path) = &out {
        if let Err(e) = fs::write(path, &src) {
            eprintln!("could not write {path}: {e}");
            return 1;
        }
    }
    println!("{src}");
    match patch::compile(&src) {
        Ok(p) => {
            eprintln!(
                "---\nagent ({used}) · {} tracks · {} bpm",
                p.tracks.len(),
                p.bpm
            );
            if let Some(path) = &out {
                eprintln!("wrote {path} — run `algorust play {path}`");
            }
        }
        Err(errs) => {
            eprintln!("{}", parser::render_diagnostics(&src, &errs));
            return 1;
        }
    }
    if ctx.has("play") {
        let path = match out {
            Some(p) => p,
            None => {
                let p = "algorust-ask.pls".to_string();
                if let Err(e) = fs::write(&p, &src) {
                    eprintln!("could not write {p}: {e}");
                    return 1;
                }
                p
            }
        };
        let flags = HashMap::new();
        let ctx2 = Ctx {
            positional: vec![path],
            flags,
        };
        return cmd_play(&ctx2, false);
    }
    0
}

fn cmd_demo(ctx: &Ctx) -> i32 {
    let name = ctx.file().unwrap_or("list");
    let text = match name {
        "acid" => ACID,
        "breaks" => BREAKS,
        "hypnotic" | "hypno" => HYPNO,
        "rave" => RAVE,
        "firestarter" | "fire" => FIRESTARTER,
        "breathe" => BREATHE,
        "iron" | "iron_pendulum" | "pendulum" => IRON_PENDULUM,
        "metal" | "metal_pendulum" | "pendulum_metal" | "mix" => METAL_PENDULUM,
        "synthetic_hell" | "synthetic" | "hell" => SYNTHETIC_HELL,
        "linkin" | "linkin_park" | "hybrid" | "hybrid_static" | "nu" | "numetal" | "nu_metal" => HYBRID_STATIC,
        "ichwill" | "ich_will" | "ich-will" | "rammstein" => ICH_WILL,
        "list" => {
            println!(
                "demo patches:\n  acid         rolling 303 acid techno\n  breaks       chopped breakbeat\n  hypnotic     minimal, dubby, slow-burn\n  rave         hard 4/4 rave with supersaw stabs\n  firestarter  a full Prodigy-style song with a written arrangement\n  breathe      the slower, heavier one: sub-bass riff, filtered intro\n  iron         Prodigy x Pendulum: 174 bpm dnb, punk riff, hoover rave section\n  metal        Synthetic Hell — Real Metal / Dubstep Mix: 174 bpm, no synths — real drums, bass, guitars and death-metal vocals\n  synthetic_hell  the earlier all-sample metal take at 128 bpm\n  linkin       Hybrid Static — nu-metal / rap-rock in the spirit of Linkin Park: 96 bpm, D minor, real rap verses, screams, clean/distorted guitars and scratches\n  ichwill      Ich Will (Instrumental) — Rammstein-style industrial metal instrumental: 128 bpm, D minor, stomping EBM pulse, drop-D chug and octave lead, no vocals"
            );
            return 0;
        }
        other => {
            eprintln!(
                "unknown demo `{other}` — try acid, breaks, hypnotic, rave, firestarter, breathe, iron, metal, linkin, ichwill"
            );
            return 2;
        }
    };
    print!("{text}");
    0
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn apply_seed(mut p: Patch, ctx: &Ctx) -> Patch {
    if let Some(s) = ctx.get("seed").and_then(|v| v.parse::<u64>().ok()) {
        p.seed = s;
    }
    p
}

fn now_seed() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(7)
}

fn modified(path: &str) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn meter_line(shared: &Shared) -> String {
    let m = shared.meters();
    let bars = "▁▂▃▄▅▆▇█";
    let mut s = format!("bar {:>3}  ", m.bar().floor() as i64);
    for (i, name) in m.names.iter().enumerate() {
        let v = (m.amp(i) * 1.4).min(1.0);
        let level = ((v * 7.0).round() as usize).min(7);
        let short: String = name.chars().take(6).collect();
        s.push_str(&format!(
            "{:<6} {}  ",
            short,
            bars.chars().nth(level).unwrap_or(' ')
        ));
    }
    s
}

fn spawn_live_director(shared: Arc<Shared>) {
    thread::spawn(move || {
        let mut director = Director::new(now_seed());
        let mut next = 0.0f64;
        loop {
            thread::sleep(Duration::from_millis(200));
            let bar = shared.meters().bar() as f64;
            if bar < next {
                continue;
            }
            let Some(mut p) = shared.patch.lock().ok().and_then(|p| p.clone()) else {
                continue;
            };
            let total = Director::total_bars(30.0, p.bpm);
            let lines = director.tick(&mut p, bar, total);
            shared.queue_ramps(director.drain_ramps());
            if !lines.is_empty() {
                shared.queue_patch(p.clone());
                if let Ok(mut slot) = shared.patch.lock() {
                    *slot = Some(p);
                }
                if let Ok(mut log) = shared.log.lock() {
                    for l in lines {
                        log.push(l);
                    }
                }
            }
            next = bar + 4.0;
        }
    });
}
