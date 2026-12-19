//! Live-coding server: an HTTP endpoint with an embedded editor/renderer, a
//! 60 fps SSE stream of engine state, and endpoints for eval / agent / hush.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use crate::agent::{self, Director};
use crate::engine::Shared;
use crate::json::{self, Json};
use crate::patch::{self, Patch};
use crate::settings::Settings;
use crate::signal::SignalEnv;
use crate::stage;

const INDEX_HTML: &str = include_str!("../assets/index.html");
const CROWD_HTML: &str = include_str!("../assets/crowd.html");

pub struct ServerOpts {
    pub host: String,
    pub port: u16,
}

pub fn serve(shared: Arc<Shared>, opts: ServerOpts) -> Result<(), String> {
    let listener = TcpListener::bind((opts.host.as_str(), opts.port))
        .map_err(|e| format!("cannot bind {}:{} — {e}", opts.host, opts.port))?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    println!("algorust live → http://{}", addr);

    start_director(shared.clone());
    start_critic(shared.clone());

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                let sh = shared.clone();
                thread::spawn(move || {
                    let _ = handle(s, sh);
                });
            }
            Err(e) => eprintln!("connection error: {e}"),
        }
    }
    Ok(())
}

type R<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn handle(mut stream: TcpStream, shared: Arc<Shared>) -> R<()> {
    stream.set_nodelay(true).ok();
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("/").to_string();

    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let t = line.trim_end();
        if t.is_empty() {
            break;
        }
        if let Some((k, v)) = t.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0u8; content_length.min(2_000_000)];
    if content_length > 0 {
        reader.read_exact(&mut body)?;
    }
    let body = String::from_utf8_lossy(&body).to_string();
    let route = path.split('?').next().unwrap_or("/").to_string();

    match (method.as_str(), route.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            send(
                &mut stream,
                200,
                "text/html; charset=utf-8",
                INDEX_HTML.as_bytes(),
            )?;
        }
        ("GET", "/api/shader") => {
            let c = shared
                .custom_shader
                .lock()
                .map(|c| c.clone())
                .unwrap_or_default();
            let mut o = Json::obj();
            o.set("source", Json::Str(c.body.clone()));
            o.set("full", Json::Str(crate::shaderbot::wrap(&c.body)));
            o.set("error", Json::Str(c.error.clone()));
            o.set("origin", Json::Str(c.origin.clone()));
            send_json(&mut stream, 200, &o)?;
        }
        ("POST", "/shader/write") => {
            let req = json::parse(&body)
                .ok()
                .and_then(|v| v.get("prompt").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .unwrap_or_default();
            let mut o = Json::obj();
            if req.trim().is_empty() {
                o.set("ok", Json::Bool(false));
                o.set("error", Json::Str("say what you want it to look like".into()));
                send_json(&mut stream, 200, &o)?;
                return Ok(());
            }
            let settings = snapshot_settings(&shared);
            let last_error = shared
                .custom_shader
                .lock()
                .map(|c| c.error.clone())
                .unwrap_or_default();
            let (body, origin) = crate::shaderbot::write(&req, &settings, &last_error);
            let ok = crate::shaderbot::validate(&body).is_ok();
            if let Ok(mut c) = shared.custom_shader.lock() {
                c.body = body.clone();
                c.origin = origin.clone();
                c.error.clear();
            }
            if ok {
                push_log(&shared, format!("shader · written by {origin}"));
            }
            o.set("ok", Json::Bool(ok));
            o.set("source", Json::Str(body.clone()));
            o.set("full", Json::Str(crate::shaderbot::wrap(&body)));
            o.set("origin", Json::Str(origin));
            o.set("error", Json::Str(if ok {
                String::new()
            } else {
                crate::shaderbot::validate(&body).unwrap_err()
            }));
            send_json(&mut stream, 200, &o)?;
        }
        ("POST", "/shader/suggest") => {
            let res = shader_suggest(&shared);
            send_json(&mut stream, 200, &res)?;
        }
        ("POST", "/shader/report") => {
            let err = json::parse(&body)
                .ok()
                .and_then(|v| v.get("error").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .unwrap_or_default();
            let mut o = Json::obj();
            let mut accepted = false;
            if let Ok(mut c) = shared.custom_shader.lock() {
                // Only keep the head of a driver log; it is not a novel.
                let short: String = err.chars().take(600).collect();
                if !short.trim().is_empty() {
                    c.error = short.clone();
                    accepted = true;
                    push_log(&shared, format!("shader · compile error: {}", first_line(&short)));
                }
            }
            o.set("ok", Json::Bool(accepted));
            send_json(&mut stream, 200, &o)?;
        }
        ("POST", "/shader/save") => {
            let src = json::parse(&body)
                .ok()
                .and_then(|v| v.get("source").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .unwrap_or_default();
            let mut o = Json::obj();
            match crate::shaderbot::validate(&src) {
                Ok(()) => {
                    let _ = crate::shaderbot::save(&src);
                    if let Ok(mut c) = shared.custom_shader.lock() {
                        c.body = src;
                        c.error.clear();
                        c.origin = "hand-written".into();
                    }
                    o.set("ok", Json::Bool(true));
                }
                Err(e) => {
                    o.set("ok", Json::Bool(false));
                    o.set("error", Json::Str(e));
                }
            }
            send_json(&mut stream, 200, &o)?;
        }
        ("GET", "/api/ref") => {
            let sections: Vec<Json> = crate::reference::SECTIONS
                .iter()
                .map(|sec| {
                    Json::Obj(vec![
                        ("title".into(), Json::Str(sec.title.into())),
                        ("blurb".into(), Json::Str(sec.blurb.into())),
                        (
                            "rows".into(),
                            Json::Arr(
                                sec.rows
                                    .iter()
                                    .map(|row| {
                                        Json::Obj(vec![
                                            ("key".into(), Json::Str(row.key.into())),
                                            ("text".into(), Json::Str(row.text.into())),
                                            ("insert".into(), Json::Str(row.insert.into())),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                    ])
                })
                .collect();
            let mut o = Json::obj();
            o.set("sections", Json::Arr(sections));
            send_json(&mut stream, 200, &o)?;
        }
        ("GET", "/crowd") | ("GET", "/crowd.html") => {
            send(
                &mut stream,
                200,
                "text/html; charset=utf-8",
                CROWD_HTML.as_bytes(),
            )?;
        }
        ("GET", "/api/crowd") => {
            send_json(&mut stream, 200, &crowd_json(&shared))?;
        }
        ("POST", "/crowd/tap") => {
            let v = json::parse(&body).ok();
            let who = v
                .as_ref()
                .and_then(|v| v.get("id").and_then(|s| s.as_str()))
                .unwrap_or("anonymous")
                .chars()
                .take(64)
                .collect::<String>();
            let weight = v
                .as_ref()
                .and_then(|v| v.get("weight").and_then(|n| n.as_f64()))
                .unwrap_or(1.0);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            if let Ok(mut c) = shared.crowd.lock() {
                c.tap(&who, now, weight);
            }
            send_json(&mut stream, 200, &crowd_json(&shared))?;
        }
        ("POST", "/critic/fill") => {
            let out = critic_fill(&shared);
            send_json(&mut stream, 200, &out)?;
        }
        ("GET", "/events") => {
            handle_events(stream, shared)?;
            return Ok(());
        }
        ("GET", "/api/source") => {
            let src = shared.source.lock().map(|s| s.clone()).unwrap_or_default();
            let mut o = Json::obj();
            o.set("source", Json::Str(src));
            o.set("status", Json::Str(status_of(&shared)));
            send_json(&mut stream, 200, &o)?;
        }
        ("GET", "/cheatsheet") => {
            send(
                &mut stream,
                200,
                "text/plain; charset=utf-8",
                agent::GRAMMAR.as_bytes(),
            )?;
        }
        ("GET", "/api/state") => {
            let frame = frame_json(&shared);
            send_json(&mut stream, 200, &frame)?;
        }
        ("GET", "/api/settings") => {
            let s = settings_json(&shared);
            send_json(&mut stream, 200, &s)?;
        }
        ("POST", "/api/settings") => {
            let res = save_settings(&shared, &body);
            send_json(&mut stream, 200, &res)?;
        }
        ("POST", "/api/settings/test") => {
            let res = test_settings(&shared);
            send_json(&mut stream, 200, &res)?;
        }
        ("POST", "/eval") => {
            let res = evaluate(&shared, &body);
            send_json(&mut stream, 200, &res)?;
        }
        ("POST", "/cue") => {
            let res = cue_source(&shared, &body);
            send_json(&mut stream, 200, &res)?;
        }
        ("GET", "/api/tutorial") => {
            let progress = shared
                .tutorial
                .lock()
                .map(|p| p.clone())
                .unwrap_or_default();
            let lessons = crate::tutorial::LESSONS
                .iter()
                .map(|l| {
                    Json::Obj(vec![
                        ("id".into(), Json::Num(l.id as f64)),
                        ("title".into(), Json::Str(l.title.into())),
                        ("idea".into(), Json::Str(l.idea.into())),
                        ("task".into(), Json::Str(l.task.into())),
                        ("hint".into(), Json::Str(l.hint.into())),
                        ("starter".into(), Json::Str(l.starter.into())),
                        ("focus".into(), Json::Str(l.focus.into())),
                        ("done".into(), Json::Bool(progress.is_done(l.id))),
                    ])
                })
                .collect();
            let mut o = Json::obj();
            o.set("lessons", Json::Arr(lessons));
            o.set("next", Json::Num(progress.next() as f64));
            o.set("done", Json::Num(progress.count() as f64));
            o.set(
                "total",
                Json::Num(crate::tutorial::LESSONS.len() as f64),
            );
            send_json(&mut stream, 200, &o)?;
        }
        ("POST", "/tutorial/check") => {
            let res = tutorial_check(&shared, &body);
            send_json(&mut stream, 200, &res)?;
        }
        ("POST", "/tutorial/reset") => {
            if let Ok(mut p) = shared.tutorial.lock() {
                p.done.clear();
                crate::tutorial::save_progress(&p);
            }
            push_log(&shared, "tutorial progress cleared".to_string());
            let mut o = Json::obj();
            o.set("ok", Json::Bool(true));
            send_json(&mut stream, 200, &o)?;
        }
        ("GET", "/api/scenes") => {
            let list = shared
                .scenes
                .lock()
                .map(|g| g.keys().cloned().collect::<Vec<_>>())
                .unwrap_or_default();
            let mut o = Json::obj();
            o.set(
                "scenes",
                Json::Arr(list.into_iter().map(Json::Str).collect()),
            );
            send_json(&mut stream, 200, &o)?;
        }
        ("POST", "/scene/save") => {
            let res = scene_save(&shared, &body);
            send_json(&mut stream, 200, &res)?;
        }
        ("POST", "/scene/load") => {
            let res = scene_load(&shared, &body);
            send_json(&mut stream, 200, &res)?;
        }
        ("POST", "/agent") => {
            let res = run_agent(&shared, &body);
            send_json(&mut stream, 200, &res)?;
        }
        ("POST", "/auto") => {
            let on = json::parse(&body)
                .ok()
                .and_then(|v| v.get("on").and_then(|b| b.as_bool()))
                .unwrap_or(!shared.auto.load(Ordering::Relaxed));
            shared.auto.store(on, Ordering::Relaxed);
            push_log(
                &shared,
                if on {
                    "agent: director engaged".into()
                } else {
                    "agent: manual control".into()
                },
            );
            let mut o = Json::obj();
            o.set("ok", Json::Bool(true));
            o.set("auto", Json::Bool(on));
            send_json(&mut stream, 200, &o)?;
        }
        ("POST", "/hush") => {
            // Panic: kill the voices and stay silent until RUN or MUTE.
            shared.hush.store(true, Ordering::Relaxed);
            shared.muted.store(true, Ordering::Relaxed);
            send_json(&mut stream, 200, &ok_json())?;
        }
        ("POST", "/mute") => {
            let on = json::parse(&body)
                .ok()
                .and_then(|v| v.get("on").and_then(|b| b.as_bool()))
                .unwrap_or(!shared.muted.load(Ordering::Relaxed));
            shared.muted.store(on, Ordering::Relaxed);
            let mut o = ok_json();
            o.set("muted", Json::Bool(on));
            send_json(&mut stream, 200, &o)?;
        }
        ("OPTIONS", _) => {
            write!(
                stream,
                "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\n\
                 Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
                 Access-Control-Allow-Headers: Content-Type\r\nContent-Length: 0\r\n\r\n"
            )?;
        }
        ("GET", "/favicon.ico") => {
            write!(
                stream,
                "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n"
            )?;
        }
        _ => {
            send(&mut stream, 404, "text/plain; charset=utf-8", b"not found")?;
        }
    }
    Ok(())
}

fn ok_json() -> Json {
    let mut o = Json::obj();
    o.set("ok", Json::Bool(true));
    o
}

fn status_of(shared: &Shared) -> String {
    shared.status.lock().map(|s| s.clone()).unwrap_or_default()
}

/// `GET /api/crowd` — the room, as numbers.
fn crowd_json(shared: &Shared) -> Json {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let (energy, people, total) = {
        let mut c = shared.crowd.lock().unwrap_or_else(|e| e.into_inner());
        let energy = c.energy(now);
        let people = c.people(now);
        (energy, people, c.total())
    };
    let mut o = Json::obj();
    o.set("energy", Json::Num(energy));
    o.set("chill", Json::Num(1.0 - energy));
    o.set("people", Json::Num(people as f64));
    o.set("taps", Json::Num(total as f64));
    o.set("now", Json::Num(now));
    o
}

/// The text of a "here is a fill" edit: a rim pattern added to the patch and
/// named in the section the set is currently in, or an error saying why not.
fn fill_source(src: &str, bar: f64) -> Result<String, String> {
    if src.contains("track fill") {
        return Err("there is already a `fill` track — write the variation yourself".into());
    }
    let block = "\ntrack fill {\n  euclid(7, 16)\n  sound rim\n  chance 0.65\n  vel \"1 .5 1 .8\"\n  gain 0.14\n}\n";

    // Name it in the section we are in, so it is not gated out by `arrange`.
    let mut out = String::with_capacity(src.len() + block.len() + 8);
    let mut changed = false;
    for line in src.lines() {
        let trimmed = line.trim_start();
        if !changed && trimmed.starts_with("bars") {
            if let Some(open) = line.find('"') {
                if let Some(close) = line[open + 1..].find('"') {
                    let span = &line[open + 1..open + 1 + close];
                    let mut parts = span.split_whitespace();
                    let range = parts.next().unwrap_or("");
                    let (a, b) = match range.split_once('-') {
                        Some((a, b)) => (a.parse::<f64>(), b.parse::<f64>()),
                        None => (range.parse::<f64>(), range.parse::<f64>().map(|n| n + 1.0)),
                    };
                    if let (Ok(a), Ok(b)) = (a, b) {
                        if bar >= a && bar < b {
                            out.push_str(&line[..open + 1 + close]);
                            out.push_str(" fill");
                            out.push_str(&line[open + 1 + close..]);
                            out.push('\n');
                            changed = true;
                            continue;
                        }
                    }
                }
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    if !src.ends_with('\n') && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(block);
    Ok(out)
}

/// `POST /critic/fill` — take the suggestion.
fn critic_fill(shared: &Shared) -> Json {
    let src = shared.source.lock().map(|s| s.clone()).unwrap_or_default();
    let bar = shared.meters().bar() as f64;
    let mut o = Json::obj();
    match fill_source(&src, bar) {
        Ok(next) => match crate::patch::compile(&next) {
            Ok(patch) => {
                if let Ok(mut slot) = shared.source.lock() {
                    *slot = next.clone();
                }
                if let Ok(mut p) = shared.patch.lock() {
                    *p = Some(patch.clone());
                }
                shared.queue_patch(patch);
                push_log(
                    shared,
                    format!("critic · bar {:.0} · added a fill", bar.floor()),
                );
                o.set("ok", Json::Bool(true));
                o.set("track", Json::Str("fill".into()));
                o.set("message", Json::Str("fill added — it lands on the next bar".into()));
            }
            Err(errs) => {
                o.set("ok", Json::Bool(false));
                o.set(
                    "error",
                    Json::Str(format!(
                        "the fill did not compile: {}",
                        errs.iter()
                            .map(|e| e.msg.clone())
                            .collect::<Vec<_>>()
                            .join("; ")
                    )),
                );
            }
        },
        Err(msg) => {
            o.set("ok", Json::Bool(false));
            o.set("error", Json::Str(msg));
        }
    }
    o
}

const CRITIC_LINES: &[&str] = &[
    "bar {b} · sixteen bars of the same thing. that is not a breakdown, that is a nap.",
    "bar {b} · i have heard this bar before. so has everyone else.",
    "bar {b} · nothing has changed since bar {c}. add something, or take something away.",
    "bar {b} · the arrangement has not moved for {n} bars. press FILL and i will fix it.",
];

/// Watches the set go by and says something when it stops moving.
pub fn start_critic(shared: Arc<Shared>) {
    println!("critic · watching for sections that do not move");
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            let meters = shared.meters();
            let bar = meters.bar() as f64;
            if bar < 8.0 {
                continue;
            }
            let (label, tracks, arranged) = {
                let patch = shared.patch.lock().ok().and_then(|p| p.clone());
                match patch {
                    Some(p) => (
                        p.arrange_at(bar).map(|a| a.label()).unwrap_or_default(),
                        p.tracks.len(),
                        p.arrangement.len(),
                    ),
                    None => continue,
                }
            };
            let signature = format!("{label}|{tracks}|{arranged}");
            let mut c = shared.critic.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(n) = c.observe(bar, &signature) {
                let line = CRITIC_LINES[(n as usize) % CRITIC_LINES.len()]
                    .replace("{b}", &format!("{:.0}", bar.floor()))
                    .replace("{c}", &format!("{:.0}", c.last_change_bar.floor()))
                    .replace("{n}", &format!("{:.0}", (bar - c.last_change_bar).floor()));
                c.said = line.clone();
                drop(c);
                push_log(&shared, format!("critic · {line}"));
            }
        }
    });
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or(s).chars().take(120).collect()
}

fn push_log(shared: &Shared, line: String) {
    if let Ok(mut l) = shared.log.lock() {
        l.push(line);
        if l.len() > 100 {
            l.remove(0);
        }
    }
}

fn settings_json(shared: &Shared) -> Json {
    match shared.settings.lock() {
        Ok(s) => s.public_json(),
        Err(e) => e.into_inner().public_json(),
    }
}

fn snapshot_settings(shared: &Shared) -> Settings {
    match shared.settings.lock() {
        Ok(s) => s.clone(),
        Err(e) => e.into_inner().clone(),
    }
}

/// Persists settings changed from the browser. An empty `api_key` clears it;
/// omitting the field leaves the saved key alone.
fn save_settings(shared: &Shared, body: &str) -> Json {
    let Ok(parsed) = json::parse(body) else {
        let mut o = Json::obj();
        o.set("ok", Json::Bool(false));
        o.set("error", Json::Str("expected a JSON body".into()));
        return o;
    };
    let mut s = snapshot_settings(shared);
    let mut touched = false;

    if let Some(k) = parsed.get("api_key").and_then(|v| v.as_str()) {
        let k = k.trim();
        if k.is_empty() {
            s.clear_key();
        } else if !k.is_ascii() || k.len() < 8 {
            return error_json("that does not look like an API key");
        } else {
            s.api_key = Some(k.to_string());
        }
        touched = true;
    }
    if let Some(b) = parsed.get("base").and_then(|v| v.as_str()) {
        let b = b.trim();
        if b.is_empty() {
            s.base = None;
        } else if b.starts_with("http://") || b.starts_with("https://") {
            s.base = Some(b.trim_end_matches('/').to_string());
        } else {
            return error_json("API base must start with http:// or https://");
        }
        touched = true;
    }
    if let Some(m) = parsed.get("model").and_then(|v| v.as_str()) {
        let m = m.trim();
        s.model = if m.is_empty() {
            None
        } else {
            Some(m.to_string())
        };
        touched = true;
    }
    if parsed
        .get("clear_key")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        s.clear_key();
        touched = true;
    }

    let mut o = Json::obj();
    if touched {
        let path = shared
            .settings_path
            .lock()
            .map(|p| p.clone())
            .unwrap_or_else(|_| Settings::path());
        if let Err(e) = s.save_to(&path) {
            return error_json(&e);
        }
        if let Ok(mut slot) = shared.settings.lock() {
            *slot = s.clone();
        }
        if let Ok(mut st) = shared.status.lock() {
            *st = s.describe();
        }
        push_log(shared, format!("settings saved · {}", s.describe()));
    }
    o.set("ok", Json::Bool(true));
    o.set("settings", s.public_json());
    o
}

/// `POST /shader/suggest` — the visual director: stage lines to apply and/or a
/// fresh custom-shader brief, from the model when configured or the offline
/// heuristic otherwise.
fn shader_suggest(shared: &Shared) -> Json {
    let stage = shared
        .patch
        .lock()
        .ok()
        .and_then(|p| p.as_ref().map(|p| p.stage.clone()))
        .unwrap_or_default();
    let body = shared
        .custom_shader
        .lock()
        .map(|c| c.body.clone())
        .unwrap_or_default();
    let settings = snapshot_settings(shared);
    let (ideas, origin) = crate::shaderbot::suggestions(&stage, &body, &settings);
    let arr = ideas
        .iter()
        .map(|s| {
            Json::Obj(vec![
                ("title".into(), Json::Str(s.title.clone())),
                ("why".into(), Json::Str(s.why.clone())),
                ("kind".into(), Json::Str(s.kind.clone())),
                ("patch".into(), Json::Str(s.patch.clone())),
                ("prompt".into(), Json::Str(s.prompt.clone())),
                (
                    "action".into(),
                    Json::Str(
                        if s.kind == "stage" {
                            "apply"
                        } else {
                            "prompt"
                        }
                        .into(),
                    ),
                ),
            ])
        })
        .collect();
    push_log(shared, format!("visual · {} ideas ({origin})", ideas.len()));
    Json::Obj(vec![
        ("ok".into(), Json::Bool(true)),
        ("origin".into(), Json::Str(origin)),
        ("suggestions".into(), Json::Arr(arr)),
    ])
}

fn errors_json(errs: &[crate::lexer::Error]) -> Json {
    Json::Arr(
        errs.iter()
            .map(|e| {
                Json::Obj(vec![
                    ("line".into(), Json::Num(e.line as f64)),
                    ("msg".into(), Json::Str(e.msg.clone())),
                ])
            })
            .collect(),
    )
}

fn error_json(msg: &str) -> Json {
    let mut o = Json::obj();
    o.set("ok", Json::Bool(false));
    o.set("error", Json::Str(msg.to_string()));
    o
}

/// One cheap request to prove the key actually works.
fn test_settings(shared: &Shared) -> Json {
    let s = snapshot_settings(shared);
    let llm = match agent::Llm::from_settings(&s) {
        Ok(l) => l,
        Err(e) => return error_json(&e),
    };
    let mut o = Json::obj();
    match llm.probe() {
        Ok(reply) => {
            o.set("ok", Json::Bool(true));
            o.set("model", Json::Str(llm.model.clone()));
            o.set("reply", Json::Str(reply));
            if let Ok(mut st) = shared.status.lock() {
                *st = format!("agent ok · {}", llm.model);
            }
        }
        Err(e) => {
            o.set("ok", Json::Bool(false));
            o.set("error", Json::Str(e));
        }
    }
    o
}

/// Bar number of the next bar line, which is where cued changes land.
/// Parses one OSC message: address, then the first float (or int) argument.
pub fn parse_osc(buf: &[u8]) -> Option<(String, f32)> {
    let end = buf.iter().position(|b| *b == 0)?;
    let addr = std::str::from_utf8(&buf[..end]).ok()?.to_string();
    let mut i = (end / 4 + 1) * 4;
    if i >= buf.len() {
        return None;
    }
    let tag_end = i + buf[i..].iter().position(|b| *b == 0)?;
    let tags = std::str::from_utf8(&buf[i..tag_end]).ok()?;
    i = (tag_end / 4 + 1) * 4;
    if i + 4 > buf.len() {
        return None;
    }
    let raw = [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]];
    if tags.contains('f') {
        Some((addr, f32::from_be_bytes(raw)))
    } else if tags.contains('i') {
        Some((addr, i32::from_be_bytes(raw) as f32))
    } else {
        None
    }
}

/// `/track/<name>/<param> <value>`, `/master/<param>`, `/hush`.
fn osc_apply(shared: &Shared, addr: &str, value: f32) {
    use crate::automation::{Param, Ramp};
    let path = addr.trim_start_matches('/');
    let mut parts = path.split('/');
    let head = parts.next().unwrap_or("");
    if head == "hush" {
        shared.hush.store(true, Ordering::Relaxed);
        return;
    }
    if head == "stage" {
        let key = parts.next().unwrap_or("");
        if crate::stage::NUMERIC.iter().any(|(n, _, _, _)| *n == key) {
            let mut overrides = shared.stage_osc.lock().unwrap_or_else(|e| e.into_inner());
            overrides.insert(key.to_string(), value as f64);
            drop(overrides);
            push_log(shared, format!("osc stage {key} {value:.2}"));
        }
        return;
    }
    let (track, param_name) = match head {
        "master" => (None, parts.next().unwrap_or("gain")),
        "track" => (
            Some(parts.next().unwrap_or("").to_string()),
            parts.next().unwrap_or("gain"),
        ),
        _ => (None, head),
    };
    let Some(param) = Param::from_name(param_name) else {
        return;
    };
    let patch = shared.patch.lock().ok().and_then(|p| p.clone());
    let from = patch
        .as_ref()
        .map(|p| {
            let t = track
                .as_deref()
                .and_then(|n| p.tracks.iter().find(|t| t.name == n));
            match param {
                Param::Master => p.master as f32,
                Param::Gain => t.map(|t| t.params.gain).unwrap_or(value),
                Param::Cutoff => t.map(|t| t.params.cutoff).unwrap_or(value),
                Param::Res => t.map(|t| t.params.res).unwrap_or(value),
                Param::Pan => t.map(|t| t.params.pan).unwrap_or(value),
                Param::Fenv => t.map(|t| t.params.fenv).unwrap_or(value),
                Param::SendDelay => t.map(|t| t.params.send_delay).unwrap_or(value),
                Param::SendRev => t.map(|t| t.params.send_rev).unwrap_or(value),
                Param::SendConv => t.map(|t| t.params.send_conv).unwrap_or(value),
                Param::Lfo => t.map(|t| t.params.lfo).unwrap_or(value),
                Param::LfoDepth => t.map(|t| t.params.lfo_depth).unwrap_or(value),
                Param::LfoCut => t.map(|t| t.params.lfo_cut).unwrap_or(value),
                Param::Drive => t.map(|t| t.params.drive).unwrap_or(value),
                Param::Glide => t.map(|t| t.params.glide).unwrap_or(value),
                Param::Pitch => t.map(|t| t.params.pitch).unwrap_or(value),
                Param::Crush => t.map(|t| t.params.crush).unwrap_or(value),
                Param::Chorus => t.map(|t| t.params.chorus).unwrap_or(value),
            }
        })
        .unwrap_or(value);
    let at = shared.meters().bar() as f64 * 4.0;
    shared.queue_ramps(vec![Ramp::new(
        track.as_deref(),
        param,
        from,
        value,
        at,
        at + 0.25,
    )]);
    push_log(shared, format!("osc {addr} {value:.2}"));
}

/// Listens for OSC on a UDP port. Errors are returned so `serve` can say so.
pub fn start_osc(shared: Arc<Shared>, port: u16) -> std::io::Result<()> {
    let sock = std::net::UdpSocket::bind(("127.0.0.1", port))?;
    thread::spawn(move || {
        let mut buf = [0u8; 1024];
        loop {
            if let Ok((n, _)) = sock.recv_from(&mut buf) {
                if let Some((addr, value)) = parse_osc(&buf[..n]) {
                    osc_apply(&shared, &addr, value);
                }
            }
        }
    });
    Ok(())
}

fn next_bar(shared: &Shared) -> f64 {
    let bar = shared.meters().bar() as f64;
    bar.floor() + 1.0
}

/// `POST /tutorial/check` with `{"id": 3, "source": "...", "mark": true}`.
fn tutorial_check(shared: &Shared, body: &str) -> Json {
    let v = json::parse(body).ok();
    let id = v
        .as_ref()
        .and_then(|v| v.get("id").and_then(|n| n.as_f64()))
        .unwrap_or(0.0) as usize;
    let src = v
        .as_ref()
        .and_then(|v| v.get("source").and_then(|s| s.as_str()))
        .unwrap_or_default();
    let mark = v
        .as_ref()
        .and_then(|v| v.get("mark").and_then(|b| b.as_bool()))
        .unwrap_or(true);
    let mut o = Json::obj();
    match crate::tutorial::requirements(id, src) {
        Ok(reqs) => {
            let items: Vec<Json> = reqs
                .iter()
                .map(|r| {
                    Json::Obj(vec![
                        ("label".into(), Json::Str(r.label.into())),
                        ("ok".into(), Json::Bool(r.ok)),
                        ("detail".into(), Json::Str(r.detail.clone())),
                    ])
                })
                .collect();
            o.set("items", Json::Arr(items));
            o.set("ok", Json::Bool(crate::tutorial::passed(&reqs)));
            o.set(
                "title",
                Json::Str(
                    crate::tutorial::lesson(id)
                        .map(|l| l.title.to_string())
                        .unwrap_or_default(),
                ),
            );
            let passed = crate::tutorial::passed(&reqs);
            o.set("error", Json::Str(crate::tutorial::first_gap(&reqs).unwrap_or_default()));
            if !passed {
                return o;
            }
            if mark {
                // Persist immediately: the learner may close the tab mid-lesson.
                if let Ok(mut p) = shared.tutorial.lock() {
                    if p.mark(id) {
                        crate::tutorial::save_progress(&p);
                        push_log(shared, format!("lesson {id} passed"));
                    }
                    o.set("done", Json::Num(p.count() as f64));
                    o.set("next", Json::Num(p.next() as f64));
                }
            }
        }
        Err(e) => {
            o.set("ok", Json::Bool(false));
            o.set("error", Json::Str(e));
        }
    }
    o
}

/// `POST /cue` with `{"source": "...", "at": 12}`: compile now, apply on a bar.
fn cue_source(shared: &Shared, body: &str) -> Json {
    let v = json::parse(body).ok();
    let src = v
        .as_ref()
        .and_then(|v| v.get("source").and_then(|s| s.as_str()))
        .unwrap_or_default();
    let at = v
        .as_ref()
        .and_then(|v| v.get("at").and_then(|a| a.as_f64()))
        .unwrap_or_else(|| next_bar(shared));
    let mut o = Json::obj();
    if src.trim().is_empty() {
        o.set("ok", Json::Bool(false));
        o.set("error", Json::Str("cue needs a `source`".into()));
        return o;
    }
    match patch::compile(src) {
        Ok(p) => {
            shared.cue_patch(p, at.max(0.0));
            o.set("ok", Json::Bool(true));
            o.set("at", Json::Num(at));
            push_log(shared, format!("cue armed for bar {at:.0}"));
        }
        Err(errs) => {
            o.set("ok", Json::Bool(false));
            o.set("errors", errors_json(&errs));
        }
    }
    o
}

fn scene_name(body: &str) -> String {
    json::parse(body)
        .ok()
        .and_then(|v| {
            v.get("name")
                .and_then(|n| n.as_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_default()
}

fn scene_save(shared: &Shared, body: &str) -> Json {
    let name = scene_name(body);
    let mut o = Json::obj();
    if name.trim().is_empty() {
        o.set("ok", Json::Bool(false));
        o.set("error", Json::Str("a scene needs a name".into()));
        return o;
    }
    let src = shared.source.lock().map(|s| s.clone()).unwrap_or_default();
    if let Ok(mut g) = shared.scenes.lock() {
        g.insert(name.clone(), src);
    }
    o.set("ok", Json::Bool(true));
    o.set("name", Json::Str(name.clone()));
    push_log(shared, format!("scene `{name}` saved"));
    o
}

fn scene_load(shared: &Shared, body: &str) -> Json {
    let name = scene_name(body);
    let mut o = Json::obj();
    let src = shared
        .scenes
        .lock()
        .ok()
        .and_then(|g| g.get(&name).cloned());
    match src {
        Some(src) => match patch::compile(&src) {
            Ok(p) => {
                let at = next_bar(shared);
                shared.cue_patch(p, at);
                o.set("ok", Json::Bool(true));
                o.set("at", Json::Num(at));
                push_log(shared, format!("scene `{name}` → bar {at:.0}"));
            }
            Err(e) => {
                o.set("ok", Json::Bool(false));
                o.set("errors", errors_json(&e));
            }
        },
        None => {
            o.set("ok", Json::Bool(false));
            o.set("error", Json::Str(format!("no scene `{name}`")));
        }
    }
    o
}

fn evaluate(shared: &Shared, source: &str) -> Json {
    // Accept raw source (text/plain) or a JSON-encoded string (fetch default).
    let source = if source.trim_start().starts_with('"') {
        json::parse(source)
            .ok()
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| source.to_string())
    } else {
        source.to_string()
    };
    let source = source.as_str();
    let mut o = Json::obj();
    match patch::compile(source) {
        Ok(p) => {
            shared.queue_patch(p.clone());
            if let Ok(mut slot) = shared.patch.lock() {
                *slot = Some(p.clone());
            }
            if let Ok(mut s) = shared.source.lock() {
                *s = source.to_string();
            }
            if let Ok(mut s) = shared.status.lock() {
                *s = format!("compiled · {} tracks · {} bpm", p.tracks.len(), p.bpm);
            }
            // Running code always brings the sound back after a hush.
            shared.muted.store(false, Ordering::Relaxed);
            o.set("ok", Json::Bool(true));
            o.set(
                "tracks",
                Json::Arr(p.tracks.iter().map(|t| Json::Str(t.name.clone())).collect()),
            );
            o.set("summary", Json::Str(p.summary()));
            o.set("bpm", Json::Num(p.bpm));
        }
        Err(errs) => {
            o.set("ok", Json::Bool(false));
            o.set(
                "errors",
                Json::Arr(
                    errs.iter()
                        .map(|e| {
                            Json::Obj(vec![
                                ("line".into(), Json::Num(e.line as f64)),
                                ("msg".into(), Json::Str(e.msg.clone())),
                            ])
                        })
                        .collect(),
                ),
            );
            o.set(
                "rendered",
                Json::Str(crate::parser::render_diagnostics(source, &errs)),
            );
        }
    }
    o
}

fn run_agent(shared: &Shared, body: &str) -> Json {
    let prompt = json::parse(body)
        .ok()
        .and_then(|v| {
            v.get("prompt")
                .and_then(|p| p.as_str())
                .map(|s| s.to_string())
        })
        .filter(|p| !p.trim().is_empty())
        .unwrap_or_else(|| "dark acid techno with a rolling bassline".to_string());

    let mut o = Json::obj();
    let settings = snapshot_settings(shared);
    let result = match agent::Llm::from_settings(&settings) {
        Ok(llm) => agent::generate(&prompt, &llm).map(|r| (r.0, r.1, "llm")),
        Err(_) => {
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(7);
            let (src, p) = agent::generate_offline(&prompt, seed);
            Ok((src, p, "offline"))
        }
    };
    match result {
        Ok((src, p, used)) => {
            shared.queue_patch(p.clone());
            if let Ok(mut slot) = shared.patch.lock() {
                *slot = Some(p);
            }
            if let Ok(mut s) = shared.source.lock() {
                *s = src.clone();
            }
            if let Ok(mut s) = shared.status.lock() {
                *s = format!("agent ({used}) wrote a new patch");
            }
            o.set("ok", Json::Bool(true));
            o.set("source", Json::Str(src));
            o.set("used", Json::Str(used.into()));
        }
        Err(e) => {
            o.set("ok", Json::Bool(false));
            o.set("error", Json::Str(e));
        }
    }
    o
}

fn frame_json(shared: &Shared) -> Json {
    let meters = shared.meters();
    let patch = shared.patch.lock().ok().and_then(|p| p.clone());
    let names: Vec<String> = patch
        .as_ref()
        .map(|p| p.tracks.iter().map(|t| t.name.clone()).collect())
        .unwrap_or_else(|| meters.names.clone());

    let mut amps = Vec::with_capacity(names.len());
    let mut hits = Vec::with_capacity(names.len());
    let mut tracks = Vec::with_capacity(names.len());
    let mut max_amp = 0.0f64;
    for (i, n) in names.iter().enumerate() {
        let a = meters.amp(i) as f64;
        let h = meters.hit(i) as f64;
        max_amp = max_amp.max(a);
        amps.push((n.clone(), a));
        hits.push((n.clone(), h));
        let gain = patch
            .as_ref()
            .and_then(|p| p.tracks.get(i))
            .map(|t| t.params.gain as f64)
            .unwrap_or(0.0);
        tracks.push(Json::Obj(vec![
            ("name".into(), Json::Str(n.clone())),
            ("amp".into(), Json::Num(a)),
            ("hit".into(), Json::Num(h)),
            ("gain".into(), Json::Num(gain)),
        ]));
    }
    amps.push(("master".into(), max_amp));
    hits.push(("master".into(), max_amp));

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let (crowd, people) = {
        let mut c = shared.crowd.lock().unwrap_or_else(|e| e.into_inner());
        (c.energy(now), c.people(now))
    };

    let bpm = patch
        .as_ref()
        .map(|p| p.bpm)
        .unwrap_or_else(|| meters.bpm() as f64);
    let env = SignalEnv {
        time: meters.time() as f64,
        bar: meters.bar() as f64,
        beat: meters.beat() as f64,
        bpm,
        amps,
        hits,
        crowd,
    };

    let frame = patch
        .as_ref()
        .map(|p| stage::evaluate(&p.stage, &env))
        .unwrap_or_else(|| stage::evaluate(&patch::Stage::default(), &env));

    // A patch cannot strobe the room past the limit, whatever it asks for.
    let mut frame = frame;
    // Manual stage controls from OSC (`/stage/<param> <value>`): numeric
    // uniforms only, clamped to the same range as the patch params.
    {
        let overrides = shared.stage_osc.lock().unwrap_or_else(|e| e.into_inner());
        for (k, v) in overrides.iter() {
            if let Some((_, slot)) = frame.uniforms.iter_mut().find(|(name, _)| name == k) {
                let range = crate::stage::NUMERIC.iter().find(|(n, _, _, _)| n == k);
                *slot = match range {
                    Some((_, _, lo, hi)) => v.clamp(*lo, *hi),
                    None => *v,
                };
            }
        }
    }
    let mut flash_limited = false;
    let mut flash_hz = 0.0;
    if let Some((_, v)) = frame.uniforms.iter_mut().find(|(k, _)| k == "flash") {
        let mut g = shared
            .flash_guard
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *v = g.apply(*v, env.time);
        flash_limited = g.limited;
        flash_hz = g.hz;
    }

    let mut o = Json::obj();
    o.set("t", Json::Num(env.time));
    o.set("bar", Json::Num(env.bar));
    o.set("beat", Json::Num(env.beat));
    o.set("bpm", Json::Num(env.bpm));
    o.set(
        "title",
        Json::Str(patch.as_ref().map(|p| p.title.clone()).unwrap_or_default()),
    );
    // Where we are in the written arrangement, so the editor can show it.
    let section = patch
        .as_ref()
        .and_then(|p| p.arrange_at(env.bar))
        .map(|a| a.label())
        .unwrap_or_default();
    o.set("section", Json::Str(section));
    o.set("shader", Json::Str(frame.shader));
    o.set("palette", Json::Str(frame.palette));
    o.set("layer", Json::Str(frame.layer));
    // Compact audio texture source: 32 log-spaced bands plus a 32-sample wave.
    {
        let m = shared.meters();
        o.set(
            "bands",
            Json::Arr((0..crate::engine::BANDS).map(|i| Json::Num(m.band(i) as f64)).collect()),
        );
        o.set(
            "wave",
            Json::Arr((0..crate::engine::WAVE).map(|i| Json::Num(m.wave(i) as f64)).collect()),
        );
    }
    o.set(
        "u",
        Json::Obj(
            frame
                .uniforms
                .iter()
                .map(|(k, v)| (k.clone(), Json::Num(*v)))
                .collect(),
        ),
    );
    o.set("crowd", Json::Num(crowd));
    o.set("people", Json::Num(people as f64));
    o.set("flash_limited", Json::Bool(flash_limited));
    o.set("flash_hz", Json::Num(flash_hz));
    {
        let c = shared.critic.lock().unwrap_or_else(|e| e.into_inner());
        let mut crit = Json::obj();
        crit.set("said", Json::Str(c.said.clone()));
        crit.set("bar", Json::Num(c.bar));
        crit.set("count", Json::Num(c.count as f64));
        o.set("critic", crit);
    }
    o.set("tracks", Json::Arr(tracks));
    o.set(
        "errors",
        Json::Arr(frame.errors.iter().map(|e| Json::Str(e.clone())).collect()),
    );
    o.set("auto", Json::Bool(shared.auto.load(Ordering::Relaxed)));
    o.set("muted", Json::Bool(shared.muted.load(Ordering::Relaxed)));
    o.set("status", Json::Str(status_of(shared)));
    o.set("agent", Json::Str(snapshot_settings(shared).describe()));
    o.set(
        "agent_log",
        Json::Arr(
            shared
                .log
                .lock()
                .map(|l| {
                    l.iter()
                        .rev()
                        .take(8)
                        .map(|s| Json::Str(s.clone()))
                        .collect()
                })
                .unwrap_or_default(),
        ),
    );
    o
}

fn handle_events(mut stream: TcpStream, shared: Arc<Shared>) -> R<()> {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\n\
         Cache-Control: no-cache\r\nConnection: keep-alive\r\n\
         Access-Control-Allow-Origin: *\r\n\r\n"
    )?;
    stream.flush()?;
    loop {
        let frame = frame_json(&shared);
        if write!(stream, "data: {}\n\n", frame.dump()).is_err() {
            break;
        }
        if stream.flush().is_err() {
            break;
        }
        thread::sleep(Duration::from_millis(16));
    }
    Ok(())
}

fn send(stream: &mut TcpStream, status: u16, content_type: &str, body: &[u8]) -> R<()> {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        _ => "OK",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\n\
         Content-Length: {}\r\nCache-Control: no-store\r\n\
         Access-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

fn send_json(stream: &mut TcpStream, status: u16, value: &Json) -> R<()> {
    send(
        stream,
        status,
        "application/json; charset=utf-8",
        value.dump().as_bytes(),
    )
}

/// One thread that lets the director take over while `shared.auto` is set.
fn start_director(shared: Arc<Shared>) {
    let clock = shared.clone();
    thread::spawn(move || {
        let mut director = Director::new(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(7),
        );
        let mut next = 0.0f64;
        let mut patch_cache: Option<Patch> = None;
        loop {
            thread::sleep(Duration::from_millis(250));
            if !shared.auto.load(Ordering::Relaxed) {
                next = 0.0;
                continue;
            }
            let bar = clock.meters().bar() as f64;
            if bar < next {
                continue;
            }
            let base = patch_cache
                .clone()
                .or_else(|| shared.patch.lock().ok().and_then(|p| p.clone()));
            let Some(mut p) = base else { continue };
            let total = Director::total_bars(30.0, p.bpm);
            let lines = director.tick(&mut p, bar, total);
            shared.queue_ramps(director.drain_ramps());
            if !lines.is_empty() {
                shared.queue_patch(p.clone());
                if let Ok(mut slot) = shared.patch.lock() {
                    *slot = Some(p.clone());
                }
                for line in lines {
                    push_log(&shared, line);
                }
            }
            patch_cache = Some(p);
            next = bar + 4.0;
        }
    });
}

#[cfg(test)]
mod critic_tests {
    use super::fill_source;

    const PATCH: &str = r#"bpm 128
track kick {
  seq "x...x...x...x..."
  sound kick
}
track hat {
  seq "x.x.x.x.x.x.x.x."
  sound hat
}
arrange {
  bars "0-4  kick"
  bars "4-16 kick hat"
}
"#;

    #[test]
    fn a_fill_joins_the_section_you_are_in() {
        let out = fill_source(PATCH, 9.0).unwrap();
        assert!(out.contains("track fill {"), "{out}");
        assert!(out.contains(r#"bars "4-16 kick hat fill""#), "{out}");
        // and only that line
        assert!(out.contains(r#"bars "0-4  kick""#), "{out}");
    }

    #[test]
    fn a_fill_before_the_arrangement_starts_lands_unlisted() {
        // Bar 0 is in the first section, so it goes there.
        let out = fill_source(PATCH, 1.0).unwrap();
        assert!(out.contains(r#"bars "0-4  kick fill""#), "{out}");
    }

    #[test]
    fn a_patch_without_an_arrangement_just_gets_the_track() {
        let src = "bpm 128\ntrack kick {\n  seq \"x...\"\n  sound kick\n}\n";
        let out = fill_source(src, 3.0).unwrap();
        assert!(out.contains("track fill {"), "{out}");
    }

    #[test]
    fn you_only_get_one_fill() {
        let once = fill_source(PATCH, 9.0).unwrap();
        assert!(fill_source(&once, 9.0).is_err());
    }

    #[test]
    fn the_fill_compiles() {
        let out = fill_source(PATCH, 9.0).unwrap();
        crate::patch::compile(&out).expect("the critic writes code that compiles");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_shared() -> Arc<Shared> {
        let p = patch::compile(agent::EXAMPLE).unwrap();
        let shared = Shared::new(&p);
        // Never read or write the user's real settings from a test.
        if let Ok(mut s) = shared.settings.lock() {
            *s = crate::settings::Settings::default();
        }
        if let Ok(mut path) = shared.settings_path.lock() {
            *path = std::env::temp_dir().join("algorust-server-test-settings.json");
        }
        shared
    }

    #[test]
    fn eval_reports_ok_and_errors() {
        let shared = temp_shared();
        let good = evaluate(&shared, "track a { euclid(4,16)\n sound kick }");
        assert_eq!(good.get("ok").unwrap().as_bool(), Some(true));
        assert_eq!(
            shared.swaps.load(Ordering::Relaxed),
            0,
            "swap happens in the engine, not here"
        );
        let bad = evaluate(&shared, "track a { nope 1 }");
        assert_eq!(bad.get("ok").unwrap().as_bool(), Some(false));
        assert!(!bad.get("rendered").unwrap().as_str().unwrap().is_empty());
    }

    #[test]
    fn frames_are_json_with_signals() {
        let shared = temp_shared();
        let f = frame_json(&shared);
        assert!(f.get("u").is_some());
        assert!(f.get("tracks").unwrap().as_array().unwrap().len() >= 3);
        assert_eq!(f.get("shader").unwrap().as_str(), Some("tunnel"));
        assert_eq!(f.get("bands").unwrap().as_array().unwrap().len(), crate::engine::BANDS);
        assert_eq!(f.get("wave").unwrap().as_array().unwrap().len(), crate::engine::WAVE);
        assert_eq!(f.get("layer").unwrap().as_str(), Some(""));
        let round = json::parse(&f.dump()).unwrap();
        assert_eq!(round.get("palette").unwrap().as_str(), Some("ultraviolet"));
    }

    #[test]
    fn agent_endpoint_falls_back_without_a_key() {
        let shared = temp_shared();
        // If this machine exports a key, the agent legitimately goes online and
        // the offline path cannot be asserted here.
        if !matches!(shared.settings.lock().unwrap().resolved().api_key, None) {
            return;
        }
        let res = run_agent(&shared, r#"{"prompt":"dark acid techno"}"#);
        assert_eq!(res.get("ok").unwrap().as_bool(), Some(true));
        assert_eq!(res.get("used").unwrap().as_str(), Some("offline"));
        assert!(res.get("source").unwrap().as_str().unwrap().contains("bpm"));
    }
}


#[cfg(test)]
mod osc_stage_tests {
    use super::*;

    #[test]
    fn osc_stage_overrides_numeric_uniforms() {
        let p = crate::patch::compile("stage {\n  shader tunnel\n}\n").unwrap();
        let shared = Shared::new(&p);
        osc_apply(&shared, "/stage/bloom", 1.4);
        osc_apply(&shared, "/stage/nope", 9.0);
        let f = frame_json(&shared);
        let u = f.get("u").unwrap();
        assert!((u.get("bloom").unwrap().as_f64().unwrap() - 1.4).abs() < 1e-6);
        let map = shared.stage_osc.lock().unwrap();
        assert!(map.contains_key("bloom"));
        assert!(!map.contains_key("nope"));
    }
}
