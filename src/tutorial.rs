//! A guided course: ten lessons that go from one kick to a mixed, mastered,
//! arranged track with visuals. Each lesson has a starter patch that does not
//! yet satisfy it, a list of requirements that are checked against the compiled
//! patch (not the text), and a hint. Progress is a small file, so
//! `algorust tutorial` and the in-app pane resume where you left off.

use std::path::{Path, PathBuf};

use crate::patch::{NoteStep, Patch, StageValue};

pub struct Lesson {
    pub id: usize,
    pub title: &'static str,
    /// The idea behind the lesson, in two or three sentences.
    pub idea: &'static str,
    /// What the learner has to change.
    pub task: &'static str,
    pub hint: &'static str,
    /// A substring of the starter to select and scroll to when the lesson
    /// opens, so the learner lands on the line that matters.
    pub focus: &'static str,
    pub starter: &'static str,
    pub check: fn(&Patch, &str) -> Vec<Requirement>,
}

/// One graded requirement. The pane shows these as a checklist that ticks as
/// the learner types, which is easier to follow than a single error string.
#[derive(Debug, Clone)]
pub struct Requirement {
    pub label: &'static str,
    pub ok: bool,
    pub detail: String,
}

pub fn req(label: &'static str, ok: bool, detail: impl Into<String>) -> Requirement {
    Requirement {
        label,
        ok,
        detail: detail.into(),
    }
}

fn track<'a>(p: &'a Patch, name: &str) -> Option<&'a crate::patch::Track> {
    p.tracks.iter().find(|t| t.name == name)
}

fn hits(t: &crate::patch::Track) -> usize {
    t.steps.iter().filter(|s| s.on).count()
}

fn any_track(p: &Patch, f: impl Fn(&crate::patch::Track) -> bool) -> bool {
    p.tracks.iter().any(|t| f(t))
}

fn distinct_degrees(t: &crate::patch::Track) -> usize {
    let mut seen: Vec<i32> = Vec::new();
    if let Some(notes) = &t.notes {
        for n in notes {
            if let NoteStep::Deg(d) = n {
                if !seen.contains(d) {
                    seen.push(*d);
                }
            }
        }
    }
    seen.len()
}

fn lesson1(p: &Patch, _src: &str) -> Vec<Requirement> {
    let tempo_ok = (100.0..=190.0).contains(&p.bpm);
    let mut out = vec![req(
        "a tempo between 100 and 190",
        tempo_ok,
        format!("bpm is {}", p.bpm),
    )];
    match track(p, "kick") {
        None => out.push(req("a track called `kick`", false, "no `kick` track yet")),
        Some(k) => {
            let h = hits(k);
            out.push(req("a track called `kick`", true, ""));
            out.push(req(
                "the kick hits four times per bar",
                h >= 4,
                format!("it hits {h} time(s) in {} steps", k.steps.len()),
            ));
        }
    }
    out
}

fn lesson2(p: &Patch, src: &str) -> Vec<Requirement> {
    let mut out = lesson1(p, src);
    match track(p, "hat") {
        None => out.push(req("a track called `hat`", false, "no `hat` track yet")),
        Some(h) => {
            let n = hits(h);
            out.push(req("a track called `hat`", true, ""));
            out.push(req(
                "eight hats per bar (eighths)",
                n >= 8,
                format!("the hat hits {n} time(s)"),
            ));
        }
    }
    out.push(req(
        "swing above 0.5",
        p.swing > 0.5,
        format!("swing is {:.2}", p.swing),
    ));
    out
}

fn lesson3(p: &Patch, _src: &str) -> Vec<Requirement> {
    let pitched: Vec<&crate::patch::Track> = p
        .tracks
        .iter()
        .filter(|t| t.params.drum.is_none() && t.notes.is_some())
        .collect();
    let mut out = vec![req(
        "a pitched track with `notes`",
        !pitched.is_empty(),
        "no non-drum track has a `notes` list",
    )];
    let best = pitched.iter().map(|t| distinct_degrees(t)).max().unwrap_or(0);
    out.push(req(
        "at least three different degrees",
        best >= 3,
        format!("the melody uses {best} distinct degree(s)"),
    ));
    out
}

fn lesson4(p: &Patch, _src: &str) -> Vec<Requirement> {
    let pitched = || p.tracks.iter().filter(|t| t.params.drum.is_none());
    let drive = pitched().any(|t| t.params.drive >= 0.2);
    let dark = pitched().any(|t| t.params.cutoff <= 3000.0);
    let env = pitched().any(|t| t.params.decay >= 0.05 && t.params.attack > 0.0);
    vec![
        req("`drive` at 0.2 or more", drive, "no pitched track has drive yet"),
        req("`cutoff` at 3000 Hz or less", dark, "every pitched track is still open"),
        req("an `attack` and a `decay`", env, "no envelope shaping yet"),
    ]
}

fn lesson5(p: &Patch, src: &str) -> Vec<Requirement> {
    vec![
        req("use `euclid(hits, steps)`", src.contains("euclid("), "no euclid pattern in the patch"),
        req(
            "`chance` below 1.0 on some track",
            any_track(p, |t| t.chance < 1.0),
            "every track plays every hit",
        ),
    ]
}

fn lesson6(p: &Patch, _src: &str) -> Vec<Requirement> {
    vec![
        req(
            "a kick to key from",
            any_track(p, |t| t.params.drum == Some(crate::patch::Drum::Kick)),
            "no kick track",
        ),
        req(
            "`duck` above 0 on the bass",
            any_track(p, |t| t.params.duck > 0.0),
            "no track ducks under the kick",
        ),
    ]
}

fn lesson7(p: &Patch, _src: &str) -> Vec<Requirement> {
    use crate::automation::Param;
    let cutoff = p.automation.iter().find(|a| a.param == Param::Cutoff);
    let sweep = cutoff.filter(|a| a.end - a.start >= 2.0);
    vec![
        req(
            "an `automate` block",
            !p.automation.is_empty(),
            "no automation lines yet",
        ),
        req(
            "it moves `cutoff`",
            cutoff.is_some(),
            "the automate block names another parameter",
        ),
        req(
            "the move spans two bars or more",
            sweep.is_some(),
            match cutoff {
                Some(a) => format!("it spans {:.0} bar(s)", a.end - a.start),
                None => "add `cutoff 200 -> 4000`".into(),
            },
        ),
        req(
            "it opens up (ends higher than it starts)",
            cutoff.map(|a| a.to > a.from).unwrap_or(false),
            match cutoff {
                Some(a) => format!("{:.0} → {:.0}", a.from, a.to),
                None => String::new(),
            },
        ),
    ]
}

fn lesson8(p: &Patch, _src: &str) -> Vec<Requirement> {
    let end = p.arrangement.iter().map(|a| a.end).fold(0.0f64, f64::max);
    let gap = {
        let mut bar = 0.0;
        let mut found = None;
        while bar < end {
            if p.arrange_at(bar).is_none() {
                found = Some(bar);
                break;
            }
            bar += 1.0;
        }
        found
    };
    let thinned = p.arrangement.iter().any(|a| a.tracks.len() < p.tracks.len());
    vec![
        req(
            "at least three sections",
            p.arrangement.len() >= 3,
            format!("there are {} line(s)", p.arrangement.len()),
        ),
        req("at least eight bars", end >= 8.0, format!("the map ends at bar {end:.0}")),
        req(
            "every bar belongs to a section",
            gap.is_none(),
            match gap {
                Some(b) => format!("bar {b:.0} belongs to no section, so it plays nothing"),
                None => String::new(),
            },
        ),
        req(
            "at least one section leaves a track out",
            thinned,
            "every section names every track",
        ),
    ]
}

fn lesson9(p: &Patch, _src: &str) -> Vec<Requirement> {
    let routed = p
        .stage
        .params
        .iter()
        .any(|s| matches!(s.value, StageValue::Route(_)));
    vec![
        req("a routed signal (`<-`) in `stage`", routed, "no uniform is driven by the music"),
        req(
            "a real shader",
            p.stage.shader != "none",
            format!("shader is `{}`", p.stage.shader),
        ),
    ]
}

fn lesson10(p: &Patch, src: &str) -> Vec<Requirement> {
    let mut out = lesson8(p, src);
    out.extend(lesson9(p, src));
    out.push(req("`glue` above 0", p.glue > 0.0, format!("glue is {:.2}", p.glue)));
    out.push(req(
        "a limiter ceiling between 0.8 and 1.0",
        (0.8..=1.0).contains(&p.ceiling),
        format!("ceiling is {:.2}", p.ceiling),
    ));
    out.push(req(
        "a level ride in `automate`",
        p.automation
            .iter()
            .any(|a| matches!(a.param, crate::automation::Param::Master | crate::automation::Param::Gain)),
        "no master or gain automation",
    ));
    out
}

pub const LESSONS: &[Lesson] = &[
    Lesson {
        id: 1,
        title: "A bar and a kick",
        idea: "Everything is measured in bars of four beats. A track is a name, a rhythm and a sound. \
`seq` is one character per step: `x` hits, `.` rests, `X` accents.",
        task: "Make the kick hit four times per bar: 16 steps with a hit every fourth one. Set `bpm` to something between 100 and 190.",
        hint: "`seq \"x...x...x...x...\"` — four x in sixteen characters.",
        focus: "seq \"x.......x.......\"",
        starter: r#"title "lesson 1"
bpm 128
scale minor

track kick {
  seq "x.......x......."
  step 1/16
  sound kick
  gain 1.0
}
"#,
        check: lesson1,
    },
    Lesson {
        id: 2,
        title: "Hats and swing",
        idea: "A hat on every eighth note is what makes a four-on-the-floor feel fast. Swing pushes the off-beats \
later; 0.5 is straight, 0.56 is a house shuffle.",
        task: "Add a `hat` track with eight hits across 16 steps, and set `swing 0.56` at the top.",
        hint: "`seq \"x.x.x.x.x.x.x.x.\"` is eighths, and `sound hat` makes it a hat.",
        focus: "seq \"x.......x.......\"\n  step 1/16\n  sound hat",
        starter: r#"title "lesson 2"
bpm 128
scale minor

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.0
}

track hat {
  seq "x.......x......."
  step 1/16
  sound hat
  gain 0.2
}
"#,
        check: lesson2,
    },
    Lesson {
        id: 3,
        title: "A bass line in a key",
        idea: "`scale` sets the note pool and `root` its lowest note. `notes` is a list of scale degrees, one per \
step: 0 is the root, 2 is the third, 4 the fifth. `.` is a rest.",
        task: "Give the bass at least three different degrees and make it a pitched voice (an `osc`, not a drum).",
        hint: "`notes \"0 0 2 0 4 0 2 0\"`, with `osc square` and `cutoff 600`.",
        focus: "notes \"0 0 0 0 0 0 0 0\"",
        starter: r#"title "lesson 3"
bpm 128
scale minor
root 55

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.0
}

track bass {
  osc square
  seq "x.x.x.x.x.x.x.x."
  notes "0 0 0 0 0 0 0 0"
  step 1/16
  cutoff 600
  gain 0.6
}
"#,
        check: lesson3,
    },
    Lesson {
        id: 4,
        title: "Shape the tone",
        idea: "A raw oscillator is boring. `cutoff` and `res` are the filter, `drive` saturates it, and \
`attack`/`decay`/`sustain`/`release` shape the note over time.",
        task: "On the bass, bring `cutoff` to 3000 or lower, add `drive 0.4`, and give it an `attack` and a `decay`.",
        hint: "`cutoff 800`, `res 0.5`, `drive 0.5`, `attack 0.003`, `decay 0.12`, `sustain 0.2`, `release 0.08`.",
        focus: "  gain 0.6",
        starter: r#"title "lesson 4"
bpm 128
scale minor
root 55

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.0
}

track bass {
  osc saw
  seq "x.x.x.x.x.x.x.x."
  notes "0 0 2 0 4 0 2 0"
  step 1/16
  gain 0.6
}
"#,
        check: lesson4,
    },
    Lesson {
        id: 5,
        title: "Euclid, chance, humanize",
        idea: "`euclid(hits, steps)` spreads a number of hits as evenly as possible — the trick behind most \
non-4/4 percussion. `chance` drops hits at random; `humanize` moves them off the grid by a few milliseconds.",
        task: "Replace one percussion pattern with `euclid(...)`, and add `chance 0.8` to a track.",
        hint: "`euclid(5, 16)` on a rim or shaker is a classic; `chance 0.85` keeps it from repeating.",
        focus: "seq \"x.x.x.x.x.x.x.x.\"",
        starter: r#"title "lesson 5"
bpm 128
scale minor
root 55

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.0
}

track shaker {
  seq "x.x.x.x.x.x.x.x."
  step 1/16
  sound rim
  gain 0.08
}
"#,
        check: lesson5,
    },
    Lesson {
        id: 6,
        title: "Make room: sidechain",
        idea: "The bass and the kick fight for the same low end. `duck 0.5` makes the bass drop under every kick \
and come back in 90 ms — that pumping is the sound of dance music.",
        task: "Put `duck 0.5` on the bass track.",
        hint: "One line inside the bass block: `duck 0.5` (0 is off, 1 is a full duck).",
        focus: "  gain 0.6",
        starter: r#"title "lesson 6"
bpm 128
scale minor
root 55

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.1
}

track bass {
  osc square
  seq "x.x.x.x.x.x.x.x."
  notes "0 0 2 0 4 0 2 0"
  step 1/16
  cutoff 700
  drive 0.4
  attack 0.003
  decay 0.12
  sustain 0.2
  release 0.08
  gain 0.6
}
"#,
        check: lesson6,
    },
    Lesson {
        id: 7,
        title: "Move it: automation",
        idea: "A static loop is a loop. `automate` glides a parameter across a bar range, and every value in \
between is played — that is how a riser, a sweep or a fade is written.",
        task: "Add an `automate` block with a `cutoff` sweep that spans at least two bars.",
        hint: "`automate { bars \"0-16 cutoff 200 -> 4000\" }` — the second number is where it ends up.",
        focus: "# bars \"0-16 cutoff 200 -> 4000\"",
        starter: r#"title "lesson 7"
bpm 128
scale minor
root 55

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.1
}

track bass {
  osc saw
  seq "x.x.x.x.x.x.x.x."
  notes "0 0 2 0 4 0 2 0"
  step 1/16
  cutoff 700
  drive 0.4
  duck 0.5
  gain 0.6
}

automate {
  # bars "0-16 cutoff 200 -> 4000"
}
"#,
        check: lesson7,
    },
    Lesson {
        id: 8,
        title: "Write a song: arrangement",
        idea: "`arrange` says exactly which tracks play in each bar range. Everything else is silent, so \
sections are subtraction as much as addition.",
        task: "Write at least three sections, covering every bar from 0 to the end, and leave at least one track out of one section.",
        hint: "Intro with kick and bass, then add hats, then everything; eight bars is enough.",
        focus: "# bars \"0-4   kick bass\"",
        starter: r#"title "lesson 8"
bpm 128
scale minor
root 55

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.1
}

track hat {
  seq "x.x.x.x.x.x.x.x."
  step 1/16
  sound hat
  gain 0.2
}

track bass {
  osc saw
  seq "x.x.x.x.x.x.x.x."
  notes "0 0 2 0 4 0 2 0"
  step 1/16
  cutoff 700
  drive 0.4
  duck 0.5
  gain 0.6
}

arrange {
  # bars "0-4   kick bass"
  # bars "4-8   kick hat bass"
}
"#,
        check: lesson8,
    },
    Lesson {
        id: 9,
        title: "Make it move: visuals",
        idea: "The `stage` block is a shader plus uniforms. A uniform set with `<-` is a signal: it is evaluated \
sixty times a second from the live meters, so visuals follow the music instead of being drawn by hand.",
        task: "Inside `stage`, route at least one signal (e.g. `flash <- kick.hit * 0.6`) and keep a real shader.",
        hint: "`kick.hit` spikes on every kick, `bass.amp` follows the bass level, `bar` counts bars.",
        focus: "# flash <- kick.hit * 0.6",
        starter: r#"title "lesson 9"
bpm 128
scale minor
root 55

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.1
}

track bass {
  osc saw
  seq "x.x.x.x.x.x.x.x."
  notes "0 0 2 0 4 0 2 0"
  step 1/16
  cutoff 700
  drive 0.4
  duck 0.5
  gain 0.6
}

stage {
  shader tunnel
  palette ember
  hue 0.06
  # flash <- kick.hit * 0.6
}
"#,
        check: lesson9,
    },
    Lesson {
        id: 10,
        title: "Finish it: mix and master",
        idea: "The last step is not more notes. It is a master chain (shelves, glue, a limiter), a level ride, \
and then measuring: `algorust render --report` tells you whether the chorus actually lifts.",
        task: "Set `glue 0.3` and a `ceiling`, add a `master gain` ride to the automation, then run `algorust render yourfile.pls --report`.",
        hint: "`glue 0.3`, `ceiling 0.95`, and `bars \"48-64 master gain 0.9 -> 0.96\"` in the automate block.",
        focus: "automate {",
        starter: r#"title "lesson 10"
bpm 128
scale minor
root 55

track kick {
  seq "x...x...x...x..."
  step 1/16
  sound kick
  gain 1.1
}

track hat {
  seq "x.x.x.x.x.x.x.x."
  step 1/16
  sound hat
  gain 0.2
}

track bass {
  osc saw
  seq "x.x.x.x.x.x.x.x."
  notes "0 0 2 0 4 0 2 0"
  step 1/16
  cutoff 700
  drive 0.4
  duck 0.5
  gain 0.6
}

arrange {
  bars "0-4   kick bass"
  bars "4-8   kick hat bass"
  bars "8-16  kick hat bass"
}

automate {
  bars "0-16 cutoff 300 -> 3000"
}

stage {
  shader tunnel
  palette ember
  flash <- kick.hit * 0.6
  glow 0.4
}
"#,
        check: lesson10,
    },
];

pub fn lesson(id: usize) -> Option<&'static Lesson> {
    LESSONS.iter().find(|l| l.id == id)
}

/// Compiles the source and runs the lesson's checklist.
pub fn requirements(id: usize, src: &str) -> Result<Vec<Requirement>, String> {
    let Some(lesson) = lesson(id) else {
        return Err(format!("there is no lesson {id}"));
    };
    match crate::patch::compile(src) {
        Ok(p) => Ok((lesson.check)(&p, src)),
        Err(errs) => Err(errs
            .iter()
            .map(|e| format!("line {}: {}", e.line, e.msg))
            .collect::<Vec<_>>()
            .join("\n")),
    }
}

/// Everything the lesson asks for, all satisfied.
pub fn passed(reqs: &[Requirement]) -> bool {
    !reqs.is_empty() && reqs.iter().all(|r| r.ok)
}

/// The first unmet requirement, phrased for the learner.
pub fn first_gap(reqs: &[Requirement]) -> Option<String> {
    let miss = reqs.iter().find(|r| !r.ok)?;
    Some(if miss.detail.is_empty() {
        miss.label.to_string()
    } else {
        format!("{} — {}", miss.label, miss.detail)
    })
}

/// Compiles the source and grades it: Ok(()) when every requirement holds.
pub fn check(id: usize, src: &str) -> Result<(), String> {
    let reqs = requirements(id, src)?;
    if passed(&reqs) {
        Ok(())
    } else {
        Err(first_gap(&reqs).unwrap_or_else(|| "not yet".into()))
    }
}

/// Where a lesson's working file lives.
pub fn lesson_path(id: usize) -> PathBuf {
    Path::new("tutorial").join(format!("lesson-{id:02}.pls"))
}

/// Writes the starter only if the file does not exist yet: the learner's edits
/// are the point, so never overwrite them.
pub fn ensure_starter(id: usize) -> std::io::Result<PathBuf> {
    let path = lesson_path(id);
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let body = lesson(id).map(|l| l.starter).unwrap_or("");
        std::fs::write(&path, body)?;
    }
    Ok(path)
}

/// Which lessons are done. Persisted so the app and the CLI agree.
#[derive(Debug, Clone, Default)]
pub struct Progress {
    pub done: std::collections::BTreeSet<usize>,
}

impl Progress {
    pub fn is_done(&self, id: usize) -> bool {
        self.done.contains(&id)
    }

    pub fn mark(&mut self, id: usize) -> bool {
        self.done.insert(id)
    }

    /// The lesson to open next: the first one not done.
    pub fn next(&self) -> usize {
        (1..=LESSONS.len()).find(|id| !self.done.contains(id)).unwrap_or(LESSONS.len())
    }

    pub fn count(&self) -> usize {
        self.done.len()
    }
}

/// Highest lesson number already passed (0 = none).
pub fn progress_path() -> PathBuf {
    crate::settings::Settings::path()
        .parent()
        .map(|p| p.join("tutorial.json"))
        .unwrap_or_else(|| PathBuf::from("tutorial.json"))
}

pub fn load_progress() -> Progress {
    let mut p = Progress::default();
    let Some(text) = std::fs::read_to_string(progress_path()).ok() else {
        return p;
    };
    // Accept `{"done": [1,2]}` and the older `{"lesson": 3}`.
    if let Some(rest) = text.split("\"done\"").nth(1) {
        if let Some(list) = rest.split('[').nth(1).and_then(|s| s.split(']').next()) {
            for n in list.split(',') {
                if let Ok(id) = n.trim().parse::<usize>() {
                    if id >= 1 && id <= LESSONS.len() {
                        p.done.insert(id);
                    }
                }
            }
            return p;
        }
    }
    if let Some(rest) = text.split("\"lesson\"").nth(1) {
        let id = rest
            .split(':')
            .nth(1)
            .and_then(|s| {
                s.trim()
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse::<usize>()
                    .ok()
            })
            .unwrap_or(0);
        for i in 1..=id.min(LESSONS.len()) {
            p.done.insert(i);
        }
    }
    p
}

pub fn save_progress(p: &Progress) {
    let path = progress_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let list: Vec<String> = p.done.iter().map(|n| n.to_string()).collect();
    let _ = std::fs::write(&path, format!("{{\"done\": [{}]}}\n", list.join(", ")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_rejects_its_own_starter() {
        for l in LESSONS {
            let err = check(l.id, l.starter).unwrap_err();
            assert!(
                !err.is_empty(),
                "lesson {} passes before the learner does anything",
                l.id
            );
        }
    }

    #[test]
    fn every_starter_compiles() {
        // A lesson must start from working code: a compile error is not a task.
        for l in LESSONS {
            crate::patch::compile(l.starter)
                .unwrap_or_else(|e| panic!("lesson {} starter does not compile: {e:?}", l.id));
        }
    }

    #[test]
    fn every_lesson_has_a_checklist() {
        for l in LESSONS {
            let reqs = requirements(l.id, l.starter).unwrap();
            assert!(
                reqs.len() >= 2,
                "lesson {} has only {} requirement(s)",
                l.id,
                reqs.len()
            );
            assert!(reqs.iter().any(|r| !r.ok), "lesson {} starts solved", l.id);
        }
    }

    #[test]
    fn every_lesson_accepts_a_solution() {
        let solutions: &[(usize, &str)] = &[
            (
                1,
                "bpm 132\ntrack kick {\n  seq \"x...x...x...x...\"\n  sound kick\n}",
            ),
            (
                2,
                "bpm 132\nswing 0.56\ntrack kick {\n  seq \"x...x...x...x...\"\n  sound kick\n}\ntrack hat {\n  seq \"x.x.x.x.x.x.x.x.\"\n  sound hat\n}",
            ),
            (
                3,
                "track bass {\n  osc square\n  seq \"x.x.x.x\"\n  notes \"0 2 4 0\"\n}",
            ),
            (
                4,
                "track bass {\n  osc saw\n  seq \"x.x.\"\n  notes \"0 2\"\n  cutoff 800\n  drive 0.5\n  attack 0.002\n  decay 0.1\n}",
            ),
            (
                5,
                "track shaker {\n  euclid(5, 16)\n  sound rim\n  chance 0.8\n}",
            ),
            (
                6,
                "track kick {\n  seq \"x...\"\n  sound kick\n}\ntrack bass {\n  osc sine\n  seq \"x.x.\"\n  notes \"0 2\"\n  duck 0.5\n}",
            ),
            (
                7,
                "track bass {\n  osc sine\n  seq \"x.x.\"\n  notes \"0 2\"\n}\nautomate {\n  bars \"0-8 cutoff 200 -> 3000\"\n}",
            ),
            (
                8,
                "track kick {\n  seq \"x...\"\n  sound kick\n}\ntrack hat {\n  seq \"x.x.\"\n  sound hat\n}\narrange {\n  bars \"0-4 kick\"\n  bars \"4-8 kick hat\"\n  bars \"8-12 kick hat\"\n}",
            ),
            (
                9,
                "track kick {\n  seq \"x...\"\n  sound kick\n}\nstage {\n  shader tunnel\n  flash <- kick.hit * 0.5\n}",
            ),
            (
                10,
                "glue 0.3\nceiling 0.95\ntrack kick {\n  seq \"x...\"\n  sound kick\n}\ntrack hat {\n  seq \"x.x.\"\n  sound hat\n}\narrange {\n  bars \"0-4 kick\"\n  bars \"4-8 kick hat\"\n  bars \"8-12 kick hat\"\n}\nautomate {\n  bars \"0-8 master gain 0.8 -> 0.9\"\n}\nstage {\n  shader tunnel\n  flash <- kick.hit * 0.5\n}",
            ),
        ];
        for (id, src) in solutions {
            if let Err(e) = check(*id, src) {
                panic!("lesson {id} rejected a solution: {e}\n{src}");
            }
        }
    }

    #[test]
    fn a_compile_error_is_reported_with_its_line() {
        let e = check(1, "bpm 128\ntrack kick {\n  seq \"x...\"\n").unwrap_err();
        assert!(e.contains("line"), "{e}");
    }
}
