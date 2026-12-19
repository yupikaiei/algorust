//! End-to-end tests: the CLI binary, offline rendering and the live server.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use algorust::{engine, patch, wav};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_algorust")
}

fn tmp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("algorust-e2e");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// A settings file path that is never the user's real one, so tests can't read
/// or clobber a saved API key.
fn isolated_config(name: &str) -> std::path::PathBuf {
    let p = tmp(name);
    let _ = std::fs::remove_file(&p);
    p
}

#[test]
fn every_example_compiles() {
    // Enumerate the directory: a new example must be covered automatically.
    let mut paths: Vec<String> = std::fs::read_dir("examples")
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "pls").unwrap_or(false))
        .filter_map(|p| p.to_str().map(|s| s.to_string()))
        .collect();
    paths.sort();
    assert!(
        paths.len() >= 4,
        "expected bundled examples, found {paths:?}"
    );
    for path in paths {
        let out = Command::new(bin()).args(["check", &path]).output().unwrap();
        assert!(
            out.status.success(),
            "{path} failed to compile:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("ok"), "{stdout}");
    }
}

#[test]
fn render_produces_a_valid_wav() {
    let out = tmp("render.wav");
    let res = Command::new(bin())
        .args([
            "render",
            "examples/acid.pls",
            "--seconds",
            "3",
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stderr)
    );

    let bytes = std::fs::read(&out).unwrap();
    assert!(bytes.len() > 200_000, "wav too small: {}", bytes.len());
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(u16::from_le_bytes([bytes[22], bytes[23]]), 2, "stereo");
    assert_eq!(
        u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]),
        48000
    );

    // The audio must actually contain signal, not silence or a broken stream.
    let mut peak = 0i32;
    let mut non_zero = 0usize;
    for chunk in bytes[44..].chunks_exact(2) {
        let s = i16::from_le_bytes([chunk[0], chunk[1]]) as i32;
        peak = peak.max(s.abs());
        if s.abs() > 32 {
            non_zero += 1;
        }
    }
    assert!(peak > 8000, "peak too low: {peak}");
    assert!(non_zero > 50_000, "mostly silent: {non_zero} loud samples");
}

#[test]
fn arrangement_mutes_unlisted_tracks() {
    // Two bars of kick alone, then two bars with hats on top. A 120 bpm bar is
    // 2 s, so the seam sits at 4 s in the render.
    let src = r#"
title "arrange test"
bpm 120
master 0.8
track kick {
  seq "x.x.x.x."
  step 1/4
  sound kick
  gain 0.9
}
track hat {
  seq "xxxxxxxx"
  step 1/8
  sound hat
  gain 0.5
}
arrange {
  bars "0-2 kick"
  bars "2-4 kick hat"
}
"#;
    let patch = tmp("arrange.pls");
    std::fs::write(&patch, src).unwrap();
    let out = tmp("arrange.wav");
    let res = Command::new(bin())
        .args([
            "render",
            patch.to_str().unwrap(),
            "--seconds",
            "8",
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stderr)
    );

    let bytes = std::fs::read(&out).unwrap();
    let samples: Vec<f32> = bytes[44..]
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
        .collect();
    // A first-difference filter is a crude high-pass: hats live up there,
    // kicks do not.
    let bright = |a: usize, b: usize| {
        let s: f32 = samples[a..b]
            .windows(2)
            .map(|w| (w[1] - w[0]).powi(2))
            .sum();
        (s / (b - a) as f32).sqrt()
    };
    // 120 bpm: a bar is 2 s, so 2 bars = 192_000 interleaved samples.
    let quiet = bright(0, 192_000); // bars 1-2: kick only
    let loud = bright(384_000, 576_000); // bars 3-4: kick plus hats
    assert!(
        loud > quiet * 1.5,
        "hats should lift the top end: quiet {quiet:.4} loud {loud:.4}"
    );
    assert!(
        quiet > 0.0005,
        "the kick must still be audible in bars 1-2: {quiet:.4}"
    );
}

#[test]
fn a_track_can_play_a_sample() {
    // Render a break with the engine, then play that file back as a sample.
    let dir = tmp("samples");
    std::fs::create_dir_all(&dir).unwrap();
    let break_wav = dir.join("break.wav");
    let r = Command::new(bin())
        .args([
            "render",
            "examples/breaks.pls",
            "--seconds",
            "2",
            "--out",
            break_wav.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(r.status.success());

    let src = format!(
        "title \"sample test\"\nbpm 120\nmaster 0.8\ntrack brk {{\n  sample \"{}\"\n  seq \"x\"\n  step 1/1\n  gain 0.9\n}}\n",
        break_wav.display()
    );
    let patch_file = dir.join("samp.pls");
    std::fs::write(&patch_file, src).unwrap();
    let out = dir.join("samp.wav");
    let r = Command::new(bin())
        .args([
            "render",
            patch_file.to_str().unwrap(),
            "--seconds",
            "6",
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let bytes = std::fs::read(&out).unwrap();
    let mut peak = 0i32;
    for chunk in bytes[44..].chunks_exact(2) {
        peak = peak.max(i16::from_le_bytes([chunk[0], chunk[1]]).unsigned_abs() as i32);
    }
    assert!(peak > 6000, "the sample should be audible, peak {peak}");
}

#[test]
fn osc_moves_a_parameter() {
    use algorust::automation::Param;
    use algorust::engine::Shared;
    use std::net::UdpSocket;

    let patch = algorust::patch::compile(
        "bpm 120\ntrack hat {\n  seq \"x...\"\n  sound hat\n  gain 0.2\n}",
    )
    .unwrap();
    let shared = Shared::new(&patch);
    let port = 9317;
    algorust::server::start_osc(shared.clone(), port).unwrap();
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();

    let mut packet = Vec::new();
    packet.extend_from_slice(b"/track/hat/cutoff\0");
    while packet.len() % 4 != 0 {
        packet.push(0);
    }
    packet.extend_from_slice(b",f\0");
    while packet.len() % 4 != 0 {
        packet.push(0);
    }
    packet.extend_from_slice(&3000f32.to_be_bytes());
    sock.send_to(&packet, ("127.0.0.1", port)).unwrap();

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        let got = shared
            .pending_ramps
            .lock()
            .map(|g| {
                g.iter()
                    .any(|r| r.param == Param::Cutoff && r.track.as_deref() == Some("hat"))
            })
            .unwrap_or(false);
        if got {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "no ramp arrived from osc"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[test]
fn render_is_deterministic() {
    let a = tmp("det-a.wav");
    let b = tmp("det-b.wav");
    let run = |dst: &std::path::PathBuf| {
        let out = Command::new(bin())
            .args([
                "render",
                "examples/breaks.pls",
                "--seconds",
                "2",
                "--seed",
                "42",
                "--out",
                dst.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(out.status.success());
        std::fs::read(dst).unwrap()
    };
    let first = run(&a);
    let second = run(&b);
    assert_eq!(first, second, "same seed must render identical audio");
}

#[test]
fn compile_errors_are_reported_with_lines() {
    let path = tmp("broken.pls");
    std::fs::write(&path, "bpm 130\ntrack a {\n  gain banana\n}\n").unwrap();
    let out = Command::new(bin())
        .args(["check", path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error:"), "{stderr}");
    assert!(stderr.contains("line 3"), "{stderr}");
}

#[test]
fn sequencer_lands_on_the_beat_grid() {
    // One kick per beat at 120 bpm = every 0.5 s exactly.
    let src = "bpm 120\ntrack kick {\n  seq \"x\"\n  step 1/4\n  sound kick\n  gain 1.0\n}\n";
    let p = patch::compile(src).unwrap();
    let sr = 48000.0;
    let (samples, _) = engine::render_offline(p, 3.0, sr);
    let mono: Vec<f32> = samples.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect();

    // Find attacks: the RMS of a 10 ms window jumps sharply at every kick.
    let win = 480;
    let rms: Vec<f32> = mono
        .chunks(win)
        .map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt())
        .collect();
    let mut onsets: Vec<f64> = Vec::new();
    let max = rms.iter().cloned().fold(0.0f32, f32::max);
    for i in 1..rms.len() - 1 {
        let is_peak = rms[i] > max * 0.55 && rms[i] >= rms[i - 1] && rms[i] > rms[i + 1];
        if is_peak {
            let t = i as f64 * win as f64 / sr as f64;
            if onsets.last().map(|p| t - p > 0.2).unwrap_or(true) {
                onsets.push(t);
            }
        }
    }
    assert!(onsets.len() >= 5, "expected ~6 kicks, found {onsets:?}");
    // Skip the first transient: its peak lands inside the initial attack ramp.
    let gaps: Vec<f64> = onsets.windows(2).skip(1).map(|p| p[1] - p[0]).collect();
    let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
    assert!(
        (mean - 0.5).abs() < 0.01,
        "a beat at 120 bpm is 0.5 s, measured {mean:.3} s from {onsets:?}"
    );
    for gap in &gaps {
        assert!(
            (gap - 0.5).abs() < 0.04,
            "each kick should be one beat apart, saw {gap:.3} s ({onsets:?})"
        );
    }
}

#[test]
fn offline_agent_set_renders() {
    let out = tmp("set.wav");
    let res = Command::new(bin())
        .args([
            "auto",
            "examples/acid.pls",
            "--minutes",
            "0.25",
            "--seed",
            "5",
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stderr)
    );
    let stdout = String::from_utf8_lossy(&res.stdout);
    assert!(
        stdout.contains("intro"),
        "director should announce sections:\n{stdout}"
    );
    assert!(stdout.contains("drop"), "{stdout}");
    let meta = std::fs::metadata(&out).unwrap();
    assert!(meta.len() > 500_000, "set wav too small: {}", meta.len());
}

#[test]
fn ask_writes_a_patch_without_an_api_key() {
    let out = tmp("asked.pls");
    let mut cmd = Command::new(bin());
    cmd.args(["ask", "dark acid techno at 140", "--seed", "3", "--out"])
        .arg(&out)
        .env("ALGORUST_CONFIG", isolated_config("ask-settings.json"))
        .env_remove("PULSE_API_KEY")
        .env_remove("DEEPSEEK_API_KEY")
        .env_remove("OPENAI_API_KEY");
    let res = cmd.output().unwrap();
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stderr)
    );
    let src = std::fs::read_to_string(&out).unwrap();
    assert!(src.contains("track kick"), "{src}");
    assert!(patch::compile(&src).is_ok());
}

// ---------------------------------------------------------------------------
// HTTP server
// ---------------------------------------------------------------------------

struct Server {
    child: Child,
    port: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start_server() -> Server {
    start_server_tagged("default", 18100).0
}

/// Spawns a server with its own settings file and port range, so tests can run
/// in parallel without touching the user's real saved key.
fn start_server_tagged(tag: &str, base_port: u16) -> (Server, std::path::PathBuf) {
    let port = base_port + (std::process::id() % 300) as u16;
    let cfg = isolated_config(&format!("{tag}-settings.json"));
    let child = Command::new(bin())
        .args([
            "serve",
            "examples/acid.pls",
            "--no-audio",
            "--port",
            &port.to_string(),
        ])
        .env("ALGORUST_CONFIG", &cfg)
        .env_remove("PULSE_API_KEY")
        .env_remove("DEEPSEEK_API_KEY")
        .env_remove("OPENAI_API_KEY")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let server = Server { child, port };
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if let Ok((200, _)) = try_get(port, "/api/state") {
            return (server, cfg);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("server did not come up on port {port}");
}

fn raw_request(port: u16, method: &str, path: &str, body: &str) -> Option<(u16, String)> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    let status = buf
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())?;
    let body = buf
        .split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_default();
    Some((status, body))
}

fn try_get(port: u16, path: &str) -> Result<(u16, String), ()> {
    raw_request(port, "GET", path, "").ok_or(())
}

#[test]
fn server_evaluates_and_streams_state() {
    let server = start_server();
    let (code, html) = try_get(server.port, "/").unwrap();
    assert_eq!(code, 200);
    assert!(html.contains("algorust"), "index served");
    assert!(html.contains("<canvas"), "visual canvas present");

    // Compiling a new patch over HTTP swaps it into the running engine.
    let body = "bpm 145\ntrack kick { euclid(4,16)\n sound kick }\n";
    let (code, res) = raw_request(server.port, "POST", "/eval", body).unwrap();
    assert_eq!(code, 200);
    assert!(res.contains("\"ok\":true"), "{res}");

    let (_, state) = try_get(server.port, "/api/state").unwrap();
    assert!(
        state.contains("\"bpm\":145"),
        "engine adopted the new bpm: {state}"
    );

    // Compile errors come back as structured diagnostics, not a crash.
    let (_, bad) = raw_request(server.port, "POST", "/eval", "track x {\n nope 1\n}").unwrap();
    assert!(bad.contains("\"ok\":false"), "{bad}");
    assert!(bad.contains("unknown parameter"), "{bad}");

    // A JSON-quoted body (what fetch() sends by default) is unwrapped too.
    let quoted = "\"bpm 128\\ntrack k { euclid(4,16)\\n sound kick }\\n\"";
    let (_, jq) = raw_request(server.port, "POST", "/eval", quoted).unwrap();
    assert!(jq.contains("\"ok\":true"), "json body should compile: {jq}");

    // The agent endpoint works with no key (offline composer).
    let (_, agent) = raw_request(
        server.port,
        "POST",
        "/agent",
        r#"{"prompt":"dark acid techno"}"#,
    )
    .unwrap();
    assert!(agent.contains("\"ok\":true"), "{agent}");

    // Frames advance over SSE.
    let mut stream = TcpStream::connect(("127.0.0.1", server.port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(stream, "GET /events HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
    let mut buf = [0u8; 4096];
    let mut acc = String::new();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2) && acc.matches("data: {").count() < 3 {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => acc.push_str(&String::from_utf8_lossy(&buf[..n])),
            Err(_) => break,
        }
    }
    assert!(
        acc.matches("data: {").count() >= 3,
        "expected live frames, got: {acc}"
    );
}

#[test]
fn settings_round_trip_over_http() {
    let (server, cfg) = start_server_tagged("roundtrip", 18500);

    let (_, before) = try_get(server.port, "/api/settings").unwrap();
    assert!(before.contains("\"has_key\":false"), "{before}");

    let key = "sk-test-1234567890abcdef";
    let body = format!(
        r#"{{"api_key":"{key}","base":"https://api.deepseek.com/v1","model":"deepseek-chat"}}"#
    );
    let (_, saved) = raw_request(server.port, "POST", "/api/settings", &body).unwrap();
    assert!(saved.contains("\"ok\":true"), "{saved}");
    assert!(saved.contains("\"has_key\":true"), "{saved}");
    assert!(saved.contains("sk-…cdef"), "key should be masked: {saved}");
    assert!(
        !saved.contains(key),
        "the raw key must never leave the server: {saved}"
    );

    // Persisted, private, and visible to the engine's state stream — masked.
    let on_disk = std::fs::read_to_string(&cfg).expect("settings file written");
    assert!(on_disk.contains(key), "key should be stored for later runs");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&cfg).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "settings file must be private");
    }
    let (_, state) = try_get(server.port, "/api/state").unwrap();
    assert!(state.contains("deepseek-chat"), "{state}");
    assert!(!state.contains(key), "state stream must not leak the key");

    // Clearing wipes it again.
    let (_, cleared) = raw_request(
        server.port,
        "POST",
        "/api/settings",
        r#"{"clear_key":true}"#,
    )
    .unwrap();
    assert!(cleared.contains("\"has_key\":false"), "{cleared}");
    assert!(
        !std::fs::read_to_string(&cfg)
            .unwrap_or_default()
            .contains(key)
    );
}

#[test]
fn settings_reject_a_bad_base_url() {
    let (server, _) = start_server_tagged("badbase", 18900);
    let (_, res) = raw_request(
        server.port,
        "POST",
        "/api/settings",
        r#"{"base":"ftp://example.com"}"#,
    )
    .unwrap();
    assert!(res.contains("\"ok\":false"), "{res}");
    assert!(res.contains("http"), "{res}");
}

#[test]
fn wav_stats_helper_matches_a_render() {
    let p = patch::compile("bpm 128\ntrack k { euclid(4,16)\n sound kick }").unwrap();
    let (samples, meters) = engine::render_offline(p, 1.0, 48000.0);
    let stats = wav::analyse(&samples);
    assert_eq!(stats.nan, 0);
    assert!(stats.peak > 0.05 && stats.peak <= 1.0);
    assert!(meters.bar() > 0.0);
}


#[test]
fn shader_suggest_endpoint_returns_ideas_offline() {
    let (server, _) = start_server_tagged("suggest", 18300);
    let (code, res) = raw_request(server.port, "POST", "/shader/suggest", "{}").unwrap();
    assert_eq!(code, 200);
    assert!(res.contains("\"ok\":true"), "{res}");
    assert!(res.contains("\"suggestions\""), "{res}");
    assert!(res.contains("\"kind\":\"stage\""), "{res}");
    assert!(res.contains("\"kind\":\"shader\""), "{res}");
    assert!(res.contains("composer"), "{res}");
}
