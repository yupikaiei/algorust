//! The agent: an autonomous set director, plus a natural-language front end
//! that compiles prompts into Pulse with a repair loop.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::automation::{Param, Ramp};
use crate::dsp::Rng;
use crate::json::{self, Json};
use crate::patch::{self, NoteStep, Patch, Step};
use crate::stage::SHADERS;

// ---------------------------------------------------------------------------
// Set director
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Intro,
    Build,
    Drop,
    Breakdown,
    Drop2,
    Outro,
}

impl Section {
    pub fn name(self) -> &'static str {
        match self {
            Section::Intro => "intro",
            Section::Build => "build",
            Section::Drop => "drop",
            Section::Breakdown => "breakdown",
            Section::Drop2 => "drop II",
            Section::Outro => "outro",
        }
    }

    /// How the section multiplies the patch's own baseline energy.
    pub fn factor(self, p: f64) -> f64 {
        let p = p.clamp(0.0, 1.0);
        match self {
            Section::Intro => 0.72 + 0.08 * p,
            Section::Build => 0.80 + 0.20 * p * p,
            Section::Drop => 1.10 - 0.04 * p,
            Section::Breakdown => 0.62 - 0.06 * p,
            Section::Drop2 => 1.08 + 0.07 * p,
            Section::Outro => 0.90 * (1.0 - p) * (1.0 - p),
        }
    }

    fn bars_between_moves(self) -> f64 {
        match self {
            Section::Intro => 8.0,
            Section::Build => 4.0,
            Section::Drop => 4.0,
            Section::Breakdown => 8.0,
            Section::Drop2 => 4.0,
            Section::Outro => 8.0,
        }
    }
}

/// Measures how "loud and busy" a patch is on a 0..1 scale.
pub fn energy(p: &Patch) -> f64 {
    p.energy()
}

/// A section with its phrase-aligned span, in bars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Planned {
    pub section: Section,
    pub start: f64,
    pub end: f64,
}

/// Section lengths snapped onto 4-bar phrases, so every drop lands on the grid
/// rather than at an arbitrary percentage of the set.
pub fn plan_set(total_bars: f64) -> Vec<Planned> {
    let total = total_bars.max(8.0);
    let kinds = [
        Section::Intro,
        Section::Build,
        Section::Drop,
        Section::Breakdown,
        Section::Drop2,
        Section::Outro,
    ];
    const WEIGHTS: [f64; 6] = [0.12, 0.14, 0.21, 0.11, 0.28, 0.14];

    if total < 24.0 {
        // Too short for a full arc: get in, hit, get out.
        let intro = ((total * 0.25) / 4.0).floor() * 4.0;
        let outro = (total * 0.2).clamp(2.0, 4.0);
        let drop_end = (total - outro).max(intro + 1.0);
        return vec![
            Planned {
                section: Section::Intro,
                start: 0.0,
                end: intro,
            },
            Planned {
                section: Section::Drop,
                start: intro,
                end: drop_end,
            },
            Planned {
                section: Section::Outro,
                start: drop_end,
                end: total,
            },
        ];
    }

    let mut lens: Vec<f64> = (0..5)
        .map(|i| ((total * WEIGHTS[i]) / 4.0).round().max(1.0) * 4.0)
        .collect();
    while lens.iter().sum::<f64>() > total - 4.0 {
        let Some((i, _)) = lens
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        else {
            break;
        };
        if lens[i] <= 4.0 {
            break;
        }
        lens[i] -= 4.0;
    }

    let mut out = Vec::with_capacity(6);
    let mut at = 0.0;
    for (i, kind) in kinds.iter().take(5).enumerate() {
        out.push(Planned {
            section: *kind,
            start: at,
            end: at + lens[i],
        });
        at += lens[i];
    }
    out.push(Planned {
        section: Section::Outro,
        start: at.min(total),
        end: total,
    });
    out
}

/// Which planned section a bar falls in, and how far through it we are.
fn locate(plan: &[Planned], bar: f64) -> (usize, Section, f64) {
    let idx = plan
        .iter()
        .position(|s| bar >= s.start && bar < s.end)
        .unwrap_or(plan.len().saturating_sub(1));
    let s = plan[idx];
    let progress = ((bar - s.start) / (s.end - s.start).max(1e-6)).clamp(0.0, 1.0);
    (idx, s.section, progress)
}

/// How many bars of runway a transition into `s` needs.
fn lead_bars(s: Section) -> f64 {
    match s {
        Section::Drop | Section::Drop2 => 8.0,
        Section::Breakdown => 4.0,
        Section::Build => 4.0,
        Section::Outro => 8.0,
        Section::Intro => 2.0,
    }
}

/// A macro-event (a fill) scheduled for a future bar.
#[derive(Debug, Clone)]
struct Staged {
    at: f64,
    track: String,
    /// Euclid hits over the existing step count.
    k: u32,
}

pub struct Director {
    seed: u64,
    rng: Rng,
    next_move: f64,
    last_section: Option<Section>,
    /// The patch's energy when the set started — targets are relative to this,
    /// so quiet and loud patches both get a full arc.
    baseline: Option<f64>,
    /// Boundary (in bars) we have already prepared, so it happens once.
    prepared: Option<f64>,
    staged: Vec<Staged>,
    ramps: Vec<Ramp>,
    /// How many of `ramps` the caller has already handed to the engine.
    sent: usize,
    pub moves: usize,
    pub transitions: usize,
    pub log: Vec<String>,
}

impl Director {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            rng: Rng::new((seed as u32) ^ 0xA5A5_1234),
            next_move: 0.0,
            last_section: None,
            baseline: None,
            prepared: None,
            staged: Vec::new(),
            ramps: Vec::new(),
            sent: 0,
            moves: 0,
            transitions: 0,
            log: Vec::new(),
        }
    }

    pub fn total_bars(minutes: f64, bpm: f64) -> f64 {
        (minutes * 60.0 / (4.0 * 60.0 / bpm)).max(8.0)
    }

    pub fn section(&self, bar: f64, total: f64) -> (Section, f64) {
        let (_, s, p) = locate(&plan_set(total), bar);
        (s, p)
    }

    /// Ramps scheduled since the last call; the caller hands them to the engine.
    /// Unlike a destructive drain this keeps the full record, because later
    /// moves need to know what is currently playing.
    pub fn drain_ramps(&mut self) -> Vec<Ramp> {
        let taken = self.ramps[self.sent..].to_vec();
        self.sent = self.ramps.len();
        taken
    }

    /// Called once per bar. Every change it makes is glided, and section
    /// changes are prepared a lead time ahead so they land, not jump.
    pub fn tick(&mut self, p: &mut Patch, bar: f64, total: f64) -> Vec<String> {
        let mut lines = Vec::new();
        let baseline = *self.baseline.get_or_insert_with(|| p.energy().max(0.08));
        let plan = plan_set(total);
        let (idx, section, progress) = locate(&plan, bar);

        // Fills and other macro-events land on their bar.
        self.run_staged(p, bar, &mut lines);

        // Section entry: set the new parameters, then glide into them.
        if self.last_section != Some(section) {
            self.last_section = Some(section);
            self.next_move = bar;
            let before = p.clone();
            let what = self.on_entering(p, section);
            self.glide_diff(&before, p, bar, 1.0);
            lines.push(format!(
                "bar {:>4.0} · {:<9} · {}",
                bar,
                section.name(),
                what
            ));
            self.moves += 1;
        }

        // Prepare the next boundary while there is still runway.
        if let Some(next) = plan.get(idx + 1).copied() {
            let room = (next.start - plan[idx].start - 1.0).max(1.0);
            let lead = lead_bars(next.section).min(room);
            if bar >= next.start - lead && self.prepared != Some(next.start) {
                self.prepared = Some(next.start);
                let mut prep = self.prepare(p, &next, bar);
                self.transitions += 1;
                lines.append(&mut prep);
            }
        }

        // Steady-state energy moves, except during the outro: there the long
        // master fade is the arrangement, and moves would fight it.
        if bar >= self.next_move && section != Section::Outro {
            let target = (baseline * section.factor(progress)).clamp(0.05, 0.95);
            let now = p.energy();
            let before = p.clone();
            let (action, bars) = if target - now > 0.04 {
                (self.lift(p, section, target - now), 1.0)
            } else if target - now < -0.04 {
                (self.settle(p, section, now - target), 2.0)
            } else {
                (self.color(p, section), 1.0)
            };
            self.glide_diff(&before, p, bar, bars);
            self.next_move = bar + section.bars_between_moves();
            self.moves += 1;
            lines.push(format!(
                "bar {:>4.0} · {:<9} · energy {:.2}→{:.2} (target {:.2}) · {action}",
                bar,
                section.name(),
                now,
                p.energy(),
                target
            ));
        }

        for l in &lines {
            self.log.push(l.clone());
        }
        while self.log.len() > 200 {
            self.log.remove(0);
        }
        // Forget ramps that ended long ago, keeping the pending index aligned.
        let horizon = bar * 4.0 - 16.0;
        while let Some(r) = self.ramps.first() {
            if r.end < horizon {
                self.ramps.remove(0);
                self.sent = self.sent.saturating_sub(1);
            } else {
                break;
            }
        }
        lines
    }

    /// Turn every parameter change between two patch states into a ramp, so
    /// nothing steps. Gains ride the mix-time fader; filters glide per note.
    /// The gain a track is actually playing at, factoring in any ramp already
    /// scheduled. A transition must continue from here, not from the patch's
    /// nominal value — otherwise a track that was faded out during the lead
    /// slams back in on the downbeat.
    fn effective_gain(&self, name: &str, nominal: f32, beat: f64) -> f32 {
        let mut g = nominal;
        for r in &self.ramps {
            if r.param == Param::Gain && r.track.as_deref() == Some(name) && r.is_active(beat) {
                g = r.value_at(beat);
            }
        }
        g
    }

    fn glide_diff(&mut self, before: &Patch, after: &Patch, bar: f64, bars: f64) {
        let b0 = bar * 4.0;
        let b1 = b0 + bars.max(0.05) * 4.0;
        let mut base = before.clone();
        for t in &mut base.tracks {
            let target = after
                .tracks
                .iter()
                .find(|x| x.name == t.name)
                .map(|x| x.params.gain)
                .unwrap_or(t.params.gain);
            // If a transition device (a gap, a fade) already lands this track's
            // gain, the generic glide steps aside: a drop must hit, not swell.
            let handled = self.ramps.iter().any(|r| {
                r.param == Param::Gain
                    && r.track.as_deref() == Some(t.name.as_str())
                    && r.is_active(b0)
                    && (r.to - target).abs() < 1e-3
            });
            t.params.gain = if handled {
                target
            } else {
                self.effective_gain(&t.name, t.params.gain, b0)
            };
        }
        glide_ramps(&base, after, b0, b1, &mut self.ramps);
    }

    /// Builds the transition into `next`: predicted landing values become a
    /// long glide, plus the device that makes the change feel deliberate.
    fn prepare(&mut self, p: &Patch, next: &Planned, bar: f64) -> Vec<String> {
        let to = next.section;
        let b1 = next.start * 4.0;
        let b0 = (bar * 4.0).max(b1 - lead_bars(to) * 4.0 - 8.0);
        let mut ramps: Vec<Ramp> = Vec::new();
        let mut lines: Vec<String> = Vec::new();

        // Predict the landing without touching the live patch (no RNG inside).
        let mut landing = p.clone();
        self.on_entering(&mut landing, to);

        let mut device = String::new();
        match to {
            Section::Drop | Section::Drop2 => {
                // Riser: every melodic track's filter climbs into the drop.
                for t in &p.tracks {
                    if t.params.drum.is_some() {
                        continue;
                    }
                    let peak = (landing
                        .tracks
                        .iter()
                        .find(|x| x.name == t.name)
                        .map(|x| x.params.cutoff)
                        .unwrap_or(t.params.cutoff)
                        * 1.6)
                        .min(12_000.0);
                    ramps.push(Ramp::new(
                        Some(&t.name),
                        Param::Cutoff,
                        t.params.cutoff,
                        peak,
                        b0,
                        b1,
                    ));
                    ramps.push(Ramp::new(
                        Some(&t.name),
                        Param::SendRev,
                        t.params.send_rev,
                        (t.params.send_rev + 0.25).min(0.9),
                        b0,
                        b1,
                    ));
                }
                // Fill: 16ths for the last two bars, then back to the landing pattern.
                if let Some(name) = fill_track(p) {
                    let n = p
                        .tracks
                        .iter()
                        .find(|t| t.name == name)
                        .map(|t| t.len_steps())
                        .unwrap_or(16);
                    self.staged.push(Staged {
                        at: next.start - 2.0,
                        track: name.clone(),
                        k: n as u32,
                    });
                    self.staged.push(Staged {
                        at: next.start,
                        track: name.clone(),
                        k: (n as u32) / 2,
                    });
                    let g = p
                        .tracks
                        .iter()
                        .find(|t| t.name == name)
                        .map(|t| t.params.gain)
                        .unwrap_or(0.3);
                    ramps.push(Ramp::new(
                        Some(&name),
                        Param::Gain,
                        g,
                        (g * 1.7).min(1.1),
                        b0,
                        b1,
                    ));
                    device = format!("riser + fill on {name}");
                } else {
                    device = "riser".into();
                }
                // One beat of silence on everything, then straight back in.
                for t in &p.tracks {
                    let g_now = t.params.gain;
                    let g_land = landing
                        .tracks
                        .iter()
                        .find(|x| x.name == t.name)
                        .map(|x| x.params.gain)
                        .unwrap_or(g_now);
                    ramps.push(Ramp::new(
                        Some(&t.name),
                        Param::Gain,
                        g_now,
                        0.0,
                        b1 - 4.0,
                        b1 - 1.0,
                    ));
                    ramps.push(Ramp::hold(Some(&t.name), Param::Gain, 0.0, b1 - 1.0, b1));
                    // Back in hard, on the downbeat: a drop is an impact, not a
                    // swell. A 16th is long enough to avoid a click.
                    ramps.push(Ramp::new(
                        Some(&t.name),
                        Param::Gain,
                        0.0,
                        g_land,
                        b1,
                        b1 + 0.25,
                    ));
                }
                // Breathe the master in, then let it back out on the downbeat.
                let m = p.master as f32;
                ramps.push(Ramp::new(
                    None,
                    Param::Master,
                    m,
                    m * 0.82,
                    b1 - 3.0,
                    b1 - 1.0,
                ));
                ramps.push(Ramp::hold(None, Param::Master, m * 0.82, b1 - 1.0, b1));
                ramps.push(Ramp::new(
                    None,
                    Param::Master,
                    m * 0.82,
                    landing.master as f32,
                    b1,
                    b1 + 1.0,
                ));
                device.push_str(" + 1-beat gap");
            }
            Section::Breakdown => {
                // Let the floor fall away and the tails take over.
                if let Some(t) = p.tracks.iter().find(|t| t.name == "kick") {
                    ramps.push(Ramp::new(
                        Some("kick"),
                        Param::Gain,
                        t.params.gain,
                        0.0,
                        b0,
                        b1 - 1.0,
                    ));
                    ramps.push(Ramp::hold(Some("kick"), Param::Gain, 0.0, b1 - 1.0, b1));
                }
                for t in &p.tracks {
                    ramps.push(Ramp::new(
                        Some(&t.name),
                        Param::SendRev,
                        t.params.send_rev,
                        (t.params.send_rev + 0.2).min(0.85),
                        b0,
                        b1,
                    ));
                }
                device = "kick falls away, reverb blooms".into();
            }
            Section::Build => {
                for t in &p.tracks {
                    if t.params.drum.is_some() {
                        continue;
                    }
                    ramps.push(Ramp::new(
                        Some(&t.name),
                        Param::Cutoff,
                        t.params.cutoff,
                        (t.params.cutoff * 1.5).min(8000.0),
                        b0,
                        b1,
                    ));
                }
                device = "filters opening".into();
            }
            Section::Outro => {
                let end = (next.end * 4.0).max(b1 + 4.0);
                ramps.push(Ramp::new(
                    None,
                    Param::Master,
                    p.master as f32,
                    0.0,
                    b1,
                    end,
                ));
                for t in &p.tracks {
                    ramps.push(Ramp::new(
                        Some(&t.name),
                        Param::SendRev,
                        t.params.send_rev,
                        (t.params.send_rev + 0.3).min(1.0),
                        b0,
                        b1,
                    ));
                }
                device = "long fade".into();
            }
            Section::Intro => {}
        }

        // The bulk glide comes first, the devices last: a deliberate gesture
        // (riser, gap, fade) must win over the generic move. It runs from the
        // patch's current values to the predicted landing, so a change is
        // already moving by the time it lands.
        let mut glide = Vec::new();
        glide_ramps(p, &landing, b0, b1, &mut glide);
        glide.extend(ramps);
        self.ramps.extend(glide);
        lines.push(format!(
            "bar {:>4.0} · transition → {:<9} · {:.0}-bar lead · {}",
            bar,
            to.name(),
            (b1 - b0) / 4.0,
            if device.is_empty() { "glide" } else { &device }
        ));
        lines
    }

    fn run_staged(&mut self, p: &mut Patch, bar: f64, lines: &mut Vec<String>) {
        let due: Vec<usize> = self
            .staged
            .iter()
            .enumerate()
            .filter(|(_, s)| bar >= s.at - 0.001)
            .map(|(i, _)| i)
            .collect();
        for i in due.into_iter().rev() {
            let s = self.staged.remove(i);
            if let Some(t) = p.tracks.iter_mut().find(|t| t.name == s.track) {
                let n = t.len_steps();
                t.steps = pattern_steps(s.k.min(n as u32), n);
                lines.push(format!(
                    "bar {:>4.0} · fill      · {} {}/{}",
                    bar,
                    s.track,
                    s.k.min(n as u32),
                    n
                ));
            }
        }
    }

    fn on_entering(&mut self, p: &mut Patch, section: Section) -> String {
        match section {
            Section::Intro => {
                for t in &mut p.tracks {
                    if t.params.drum.is_some() && !matches!(t.name.as_str(), "kick" | "hat") {
                        t.params.gain *= 0.35;
                    }
                    t.params.cutoff = (t.params.cutoff * 0.55).max(180.0);
                    t.params.send_rev = 0.35;
                }
                self.stage(p, "tunnel", "ultraviolet");
                "drop in: kick + hat, filter closed, long tail".into()
            }
            Section::Build => {
                for t in &mut p.tracks {
                    t.params.gain = (t.params.gain * 1.2).min(1.1);
                }
                self.stage(p, "grid", "acid");
                "build: open up, tighten the screws".into()
            }
            Section::Drop => {
                for t in &mut p.tracks {
                    t.params.cutoff = (t.params.cutoff * 1.6).min(9000.0);
                    t.params.gain = (t.params.gain * 1.06).min(1.1);
                    t.params.fenv = (t.params.fenv + 0.8).min(4.0);
                }
                if let Some(i) = p.track_index("kick") {
                    p.tracks[i].params.gain = (p.tracks[i].params.gain * 1.1).min(1.25);
                }
                self.stage(p, "tunnel", "rave");
                "DROP: filters open, fenv +0.8, kick up".into()
            }
            Section::Breakdown => {
                // The floor leaves entirely, the room takes over, and the whole
                // thing steps back a little so the next drop has somewhere to go.
                if let Some(i) = p.track_index("kick") {
                    p.tracks[i].params.gain = 0.0;
                }
                for t in &mut p.tracks {
                    t.params.send_rev = (t.params.send_rev + 0.2).min(0.85);
                    t.params.send_delay = (t.params.send_delay + 0.1).min(0.6);
                    if t.params.drum.is_none() {
                        t.params.cutoff = (t.params.cutoff * 0.65).max(260.0);
                    }
                }
                p.master = (p.master * 0.92).max(0.3);
                self.stage(p, "rings", "ice");
                "breakdown: kick out, reverb opens, level back".into()
            }
            Section::Drop2 => {
                if let Some(i) = p.track_index("kick") {
                    p.tracks[i].params.gain = 1.0;
                }
                for t in &mut p.tracks {
                    t.params.gain = (t.params.gain * 1.15).min(1.2);
                    t.params.send_rev *= 0.5;
                }
                self.regenerate_melody(p);
                self.stage(p, "warp", "toxic");
                "second drop: melody rewritten, everything forward".into()
            }
            Section::Outro => {
                for t in &mut p.tracks {
                    t.params.send_rev = (t.params.send_rev + 0.3).min(1.0);
                }
                self.stage(p, "plasma", "sunset");
                "outro: dissolving".into()
            }
        }
    }

    fn lift(&mut self, p: &mut Patch, _section: Section, gap: f64) -> String {
        let choice = self.rng.next_u32() % 3;
        match choice {
            0 => {
                let i = self.rng.next_u32() as usize % p.tracks.len();
                let t = &mut p.tracks[i];
                let before = t.params.gain;
                t.params.gain = (t.params.gain + 0.08 + gap as f32 * 0.25).min(1.25);
                format!("{} gain {:.2}→{:.2}", t.name, before, t.params.gain)
            }
            1 => {
                let i = self.rng.next_u32() as usize % p.tracks.len();
                let t = &mut p.tracks[i];
                let before = t.params.cutoff;
                t.params.cutoff = (t.params.cutoff * (1.25 + gap as f32)).min(9000.0);
                format!("{} cutoff {:.0}→{:.0}", t.name, before, t.params.cutoff)
            }
            _ => {
                let i = self.rng.next_u32() as usize % p.tracks.len();
                let t = &mut p.tracks[i];
                let n = t.len_steps();
                let before: Vec<bool> = t.steps.iter().map(|s| s.on).collect();
                let hits = t.steps.iter().filter(|s| s.on).count();
                let k = ((hits as f32 + 1.0 + gap as f32 * 2.0) as u32).min(n as u32);
                t.steps = pattern_steps(k, n);
                format!(
                    "{} euclid {}→{}/{}",
                    t.name,
                    before.iter().filter(|x| **x).count(),
                    k,
                    n
                )
            }
        }
    }

    fn settle(&mut self, p: &mut Patch, section: Section, gap: f64) -> String {
        if section == Section::Outro {
            // The master fade ramp owns the ending; leave the patch alone.
            return "fading out".into();
        }
        let choice = self.rng.next_u32() % 3;
        match choice {
            0 => {
                let Some(i) = self.pick(p, false) else {
                    return "holding still".into();
                };
                let anchor = is_anchor(&p.tracks[i].name);
                let t = &mut p.tracks[i];
                let before = t.params.gain;
                let floor = if anchor { 0.6 } else { 0.0 };
                t.params.gain = (t.params.gain - 0.06 - gap as f32 * 0.2).max(floor);
                if anchor && (t.params.gain - before).abs() < 1e-4 {
                    return format!("{} stays anchored", t.name);
                }
                format!("{} gain {:.2}→{:.2}", t.name, before, t.params.gain)
            }
            1 => {
                let Some(i) = self.pick(p, false) else {
                    return "holding still".into();
                };
                let anchor = is_anchor(&p.tracks[i].name);
                let t = &mut p.tracks[i];
                let before = t.params.cutoff;
                let floor = if anchor { 400.0 } else { 150.0 };
                t.params.cutoff = (t.params.cutoff / (1.2 + gap as f32)).max(floor);
                if anchor && (t.params.cutoff - before).abs() < 1e-3 {
                    return format!("{} filter closed as far as it goes", t.name);
                }
                format!("{} cutoff {:.0}→{:.0}", t.name, before, t.params.cutoff)
            }
            _ => {
                let Some(i) = self.pick(p, true) else {
                    return "holding still".into();
                };
                let t = &mut p.tracks[i];
                let hits = t.steps.iter().filter(|s| s.on).count();
                if hits <= 1 {
                    return "holding still".into();
                }
                let n = t.len_steps();
                let k = (hits as f32 - 1.0 - gap as f32 * 2.0).max(1.0) as u32;
                t.steps = pattern_steps(k, n);
                format!("{} thinned to {}/{n}", t.name, k)
            }
        }
    }

    /// Picks a track to mutate. `skip_anchors` keeps the floor and the bass
    /// intact — a drop that thins the kick is not a drop.
    fn pick(&mut self, p: &Patch, skip_anchors: bool) -> Option<usize> {
        if p.tracks.is_empty() {
            return None;
        }
        let roll = self.rng.next_u32() as usize;
        if skip_anchors {
            let allowed: Vec<usize> = p
                .tracks
                .iter()
                .enumerate()
                .filter(|(_, t)| !is_anchor(&t.name))
                .map(|(i, _)| i)
                .collect();
            if !allowed.is_empty() {
                return Some(allowed[roll % allowed.len()]);
            }
        }
        Some(roll % p.tracks.len())
    }

    fn color(&mut self, p: &mut Patch, section: Section) -> String {
        let choice = self.rng.next_u32() % 3;
        match choice {
            0 => {
                self.regenerate_melody(p);
                "new melody in scale".into()
            }
            1 => {
                const CHOICES: &[&str] = &[
                    "ultraviolet",
                    "acid",
                    "ember",
                    "ice",
                    "rave",
                    "toxic",
                    "sunset",
                ];
                let shader = SHADERS[self.rng.next_u32() as usize % (SHADERS.len() - 1)];
                let color = CHOICES[self.rng.next_u32() as usize % CHOICES.len()];
                let was = p.stage.shader.clone();
                self.stage(p, shader, color);
                format!("stage {was}→{shader} / {color}")
            }
            _ => {
                let hue =
                    (p.stage.num("hue").unwrap_or(0.55) + 0.08 + (section as u8 as f64) * 0.01)
                        % 1.0;
                p.stage.params.retain(|x| x.key != "hue");
                p.stage.params.push(crate::patch::StageParam {
                    key: "hue".into(),
                    value: crate::patch::StageValue::Num(hue),
                });
                format!("hue → {hue:.2}")
            }
        }
    }

    fn stage(&mut self, p: &mut Patch, shader: &str, palette: &str) {
        p.stage.shader = shader.to_string();
        p.stage.palette = palette.to_string();
    }

    fn regenerate_melody(&mut self, p: &mut Patch) {
        let candidates: Vec<usize> = p
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| t.params.drum.is_none() && t.notes.is_some())
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let i = candidates[self.rng.next_u32() as usize % candidates.len()];
        let t = &mut p.tracks[i];
        let len = t.notes.as_ref().map(|n| n.len()).unwrap_or(8).max(4);
        let motif = [0, 0, 3, 5, 7, 5, 3, -1, 0, 7, 10, 7];
        let mut notes = Vec::with_capacity(len);
        let mut deg = 0i32;
        for k in 0..len {
            let r = self.rng.unipolar();
            if r < 0.18 {
                notes.push(NoteStep::Rest);
                continue;
            }
            if r < 0.28 && k > 0 {
                notes.push(NoteStep::Hold);
                continue;
            }
            deg = if self.rng.unipolar() < 0.55 {
                motif[self.rng.next_u32() as usize % motif.len()]
            } else {
                (deg + [-2, -1, 1, 2][self.rng.next_u32() as usize % 4]).clamp(-3, 11)
            };
            notes.push(NoteStep::Deg(deg));
        }
        t.notes = Some(notes);
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }
}

pub fn pattern_steps(k: u32, n: usize) -> Vec<Step> {
    patch::euclid_pattern(k, n as u32)
        .into_iter()
        .map(|on| Step { on, accent: 1.0 })
        .collect()
}

/// The offbeat track the director fills with (hats first, then anything else
/// percussive that isn't the floor).
fn fill_track(p: &Patch) -> Option<String> {
    const NAMES: [&str; 6] = ["hat", "ohat", "openhat", "snare", "rim", "clap"];
    NAMES
        .iter()
        .find_map(|n| {
            p.tracks
                .iter()
                .find(|t| t.name == *n)
                .map(|t| t.name.clone())
        })
        .or_else(|| {
            p.tracks
                .iter()
                .find(|t| t.params.drum.is_some() && !is_anchor(&t.name))
                .map(|t| t.name.clone())
        })
}

/// Every difference between two patch states becomes a ramp over [b0, b1].
///
/// Gains are absolute values applied on the mix bus (so a fade is
/// sample-continuous even on a held pad); the rest are absolute values applied
/// when a voice starts, which is effectively the 16th-note grid.
fn glide_ramps(before: &Patch, after: &Patch, b0: f64, b1: f64, out: &mut Vec<Ramp>) {
    fn push(
        out: &mut Vec<Ramp>,
        track: Option<&str>,
        param: Param,
        from: f32,
        to: f32,
        b0: f64,
        b1: f64,
    ) {
        if (from - to).abs() > 1e-4 {
            out.push(Ramp::new(track, param, from, to, b0, b1));
        }
    }

    for a in &after.tracks {
        let Some(b) = before.tracks.iter().find(|x| x.name == a.name) else {
            continue;
        };
        push(
            out,
            Some(&a.name),
            Param::Gain,
            b.params.gain,
            a.params.gain,
            b0,
            b1,
        );
        push(
            out,
            Some(&a.name),
            Param::Cutoff,
            b.params.cutoff,
            a.params.cutoff,
            b0,
            b1,
        );
        push(
            out,
            Some(&a.name),
            Param::Fenv,
            b.params.fenv,
            a.params.fenv,
            b0,
            b1,
        );
        push(
            out,
            Some(&a.name),
            Param::Res,
            b.params.res,
            a.params.res,
            b0,
            b1,
        );
        push(
            out,
            Some(&a.name),
            Param::Pan,
            b.params.pan,
            a.params.pan,
            b0,
            b1,
        );
        push(
            out,
            Some(&a.name),
            Param::SendDelay,
            b.params.send_delay,
            a.params.send_delay,
            b0,
            b1,
        );
        push(
            out,
            Some(&a.name),
            Param::SendRev,
            b.params.send_rev,
            a.params.send_rev,
            b0,
            b1,
        );
    }
    push(
        out,
        None,
        Param::Master,
        before.master as f32,
        after.master as f32,
        b0,
        b1,
    );
}

/// Tracks the director protects: the floor and the low end.
pub fn is_anchor(name: &str) -> bool {
    matches!(name, "kick" | "bass" | "sub" | "bassline")
}

// ---------------------------------------------------------------------------
// LLM bridge
// ---------------------------------------------------------------------------

pub struct Llm {
    pub base: String,
    pub key: String,
    pub model: String,
}

impl Llm {
    /// Resolves the provider from saved settings, then the environment.
    pub fn from_settings(settings: &crate::settings::Settings) -> Result<Llm, String> {
        let r = settings.resolved();
        match r.api_key {
            Some(key) => Ok(Llm { base: r.base, key, model: r.model }),
            None => Err(
                "no API key: set one in the editor's settings panel (the gear button), or set PULSE_API_KEY"
                    .to_string(),
            ),
        }
    }

    pub fn from_env() -> Result<Llm, String> {
        Llm::from_settings(&crate::settings::Settings::load())
    }

    /// Verifies the key with a one-token round trip.
    pub fn probe(&self) -> Result<String, String> {
        let reply = self.request(
            "You are a connectivity check. Answer with the single word: ok",
            "ping",
            20,
        )?;
        let t = reply.trim();
        Ok(if t.is_empty() {
            "connected".into()
        } else {
            t.chars().take(40).collect()
        })
    }

    pub fn complete(&self, system: &str, user: &str) -> Result<String, String> {
        self.request(system, user, 120)
    }

    fn request(&self, system: &str, user: &str, timeout_s: u32) -> Result<String, String> {
        let mut body = Json::obj();
        body.set("model", Json::Str(self.model.clone()));
        body.set("temperature", Json::Num(0.9));
        body.set("max_tokens", Json::Num(2400.0));
        body.set(
            "messages",
            Json::Arr(vec![
                Json::Obj(vec![
                    ("role".into(), Json::Str("system".into())),
                    ("content".into(), Json::Str(system.into())),
                ]),
                Json::Obj(vec![
                    ("role".into(), Json::Str("user".into())),
                    ("content".into(), Json::Str(user.into())),
                ]),
            ]),
        );
        let url = format!("{}/chat/completions", self.base.trim_end_matches('/'));
        let timeout = timeout_s.max(5).to_string();
        let mut child = Command::new("curl")
            .args([
                "-sS",
                "--max-time",
                &timeout,
                "-X",
                "POST",
                &url,
                "-H",
                "Content-Type: application/json",
                "-H",
                &format!("Authorization: Bearer {}", self.key),
                "--data-binary",
                "@-",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("could not run curl: {e}"))?;
        child
            .stdin
            .as_mut()
            .ok_or("curl stdin unavailable")?
            .write_all(body.dump().as_bytes())
            .map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "curl failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let v = json::parse(&text).map_err(|e| format!("bad response ({e}): {}", head(&text)))?;
        if let Some(err) = v.get("error") {
            return Err(format!(
                "API error: {}",
                err.get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("unknown")
            ));
        }
        v.get("choices")
            .and_then(|c| c.as_array())
            .and_then(|c| c.first())
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| format!("no content in response: {}", head(&text)))
    }
}

fn head(s: &str) -> String {
    s.chars().take(300).collect()
}

pub fn strip_fences(s: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in s.lines() {
        let t = line.trim();
        if t.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || !t.starts_with("```") {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.trim().to_string()
}

pub const GRAMMAR: &str = r#"Pulse is a live-coding language for dance music and visuals.

TOP-LEVEL SETTINGS (one per line)
  bpm 128            tempo
  seed 7             random seed (deterministic patches)
  swing 0.6          0.5 = straight, up to 0.95 = heavy shuffle
  master 0.85        master gain
  root 55            root frequency in Hz (55 = A1)
  scale minor        chromatic | major | minor | dorian | phrygian | lydian |
                     mixolydian | harmonic | penta | pentaminor
  title "my set"
  ir "samples/iron/plate_ir.wav"   optional convolution reverb impulse response (WAV, stereo ok);
                     tracks feed it with `conv`, while `reverb` hits the algorithmic bus
  delay_sync 0.75  delay time in beats (0.75 = dotted 8th)

INSTRUMENTS (presets, optional)
  inst acid {
    osc saw          sine | saw | square | tri | supersaw | fm | noise | vox (formant)
    unison 3         voices per note (1..8)
    detune 0.15      semitone spread
    cutoff 1200      filter Hz (20..20000)
    res 0.6          0..1
    fenv 1.5         filter-envelope octaves
    drive 0.3        0..8
    attack 0.005  decay 0.12  sustain 0.4  release 0.2
  }

TRACKS
  track kick {
    euclid(4, 16)    or: euclid(hits, steps, rotation)
    seq "x...x...x...x..."    x = hit, X = accent, . = rest
    sound kick       kick | snare | hat | openhat | clap | tom | rim | sub | crash | zap
    gain 1.0  pan 0.0  pitch 0  chance 1.0  humanize 4  reverb 0.2  delay 0.1
    mute 0
  }

  track bass {
    seq "x..x..x.x..x...."
    notes "0 0 3 0 5 3 -1 0"     scale degrees, . rest, - hold
    chord "0 7"  or  chord m7    (maj min m7 maj7 dim aug sus2 sus4 pow oct)
    step 1/16        note value per step (1/16 = sixteenth note)
    len 1/8          note length
    inst acid        reuse a preset, then override any parameter
  }

  A drum track ignores `cutoff` unless you set it: `sound kick` + `cutoff 200`
  gives you the muffled intro kick, which is how intros are built.

  MIXING (globals)
    glue 0.3         master glue compression, 0..1
    eq_low 1.5       low shelf in dB (+/-12)
    eq_high -1.0     high shelf in dB
    ceiling 0.95     limiter ceiling (0.95 ≈ -0.4 dBFS)

  MODULATION (any instrument or track)
    lfo 0.5          rate in Hz
    lfo_depth 7      pitch modulation in semitones — a siren or a wobble
    lfo_cut 1.4      filter modulation in octaves — a wah or a phaser
    duck 0.5         sidechain: this track loses level under every kick
    glide 0.08       portamento time in seconds
    swing 0.6        per-track swing (overrides the global one)
    vel "1 .6 1 .8"  per-step velocities (works on samples too)
    crush 0.3        bitcrush 0..1
    chorus 0.4       per-voice chorus 0..1
    lfo_shape tri    sine | tri | saw | square | random
    pump 1           this track triggers the sidechain (e.g. a sampled kick)
    conv 0.4         convolution reverb send 0..1 (needs top-level `ir`)
    comp 0.35        per-track compressor 0..1
    eq_low 1.2  eq_high 1.5   per-track shelves in dB (+/-12)
    sample "x.wav"   play a WAV instead of synthesising (path from where you run)
                     repeat `sample` lines for a round-robin bank
    loop 1           loop that sample (inside the slice)
    slice 16         divide the sample into 16 equal slices; each hit plays one
    slices "0 2 1 3" per-step slice indices (needs `slice N`)
    offset 0.1       start at this fraction of the sample
    span 0.5         play this fraction of the sample
    stretch 1.25     WSOLA time-stretch (pitch preserved; >1 longer, <1 shorter)
    tempo 136.9      source BPM: time-stretch to the patch tempo without pitch shift
    autoslice 1      detect transients and cut the sample on them (sets slices)
    cutoff 1200      filters sample voices too; len/attack/decay/release shape them

AUTOMATION (parameter moves — risers, sweeps, fades, master rides)
  automate {
    bars "0-16  cutoff 160 -> 2400"          every track
    bars "16-24 bass cutoff 220 -> 900"      one track
    bars "48-64 master gain 0.9 -> 0.96"     the master bus
  }
  Values glide from the first number to the second across the range; one
  number holds. Parameters: gain, cutoff, res, pan, fenv, delay, reverb, conv,
  lfo, lfo_depth, lfo_cut, drive, glide, pitch, crush, chorus, master.

SONG STRUCTURE (optional: turns a loop into a song)
  arrange {
    bars "0-8   drone kick"                    ranges are in bars, end exclusive
    bars "8-24  drone kick hat snare bass"
    bars "24-40 drone kick hat snare bass riff shout"
  }
  Each line is the exact set of tracks that play in that range: everything else
  is silent. Every bar must belong to one line (no overlaps, no gaps are fine —
  a bar with no line is silence). Without an `arrange` block every track plays
  all the time. A track with two `seq` lines can be asked for the second one
  with `hat#2`.

VISUALS
  stage {
    shader tunnel        tunnel | bars | grid | rings | plasma | warp | bulbs |
                       fractal | voronoi | march | kaleido | terrain | glitch | none
    palette ultraviolet  ultraviolet | acid | ember | ice | mono | rave | toxic | sunset
    hue 0.55  sat 0.8  bright 0.65  speed 1  zoom 1  warp 0.5
    glow 0.45  grain 0.15  flash 0  spin 0  size 1
    bloom 0.55  trails 0.32  glitch 0.1  aberration 0.25  scan 0.12  particles 0.35
    layer rings  layer_mix 0.15  overlay 0.0    # additive secondary / custom overlay
    hue <- bass.amp * 0.5        a `<-` value is live: 60 fps, driven by audio
    zoom <- 1 + kick.hit * 0.6
    bloom <- 0.5 + crowd * 0.4
  }
  custom shaders: write `vec2 shade(vec2 p, float t)`; helpers kick() bass()
  hitLevel() band(x) wave(x) ringPulse() gridLines() sdCircle() sdBox()
  fillShape() stroke() glowFalloff() warpFbm() rot2() foldAngle() are defined.

LIVE SIGNALS (only after `<-`): track.amp, track.hit, time, bar, beat, bpm.
Math: + - * / %, sin() cos() tanh() abs() floor() fract() min() max() pow() nz()

STYLE RULES
- Always include a kick and a bass.
- 16 steps per bar is the default grid; use `step 1/16`.
- Keep gain <= 1.0 unless you deliberately want loud.
- Write real values, never placeholders.

ARRANGEMENT AND TRANSITIONS — this is what makes a patch sound professional
- Leave space. Two or three elements at a time; every added layer is audible
  because of what it replaces.
- Contrast between sections matters more than any single sound: a breakdown
  with no kick makes the next drop hit twice as hard.
- Build: open the filter (`cutoff` up), move hats to 16ths, raise `fenv`, then
  END WITH ONE BEAT OF SILENCE before the drop (kick and bass gain 0 for a beat).
- Drop: everything open on the downbeat, kick and bass first, then the hook.
- Breakdown: kick out, `reverb` and `delay` up, keep one melodic element.
- Change texture with filter and envelope moves (`cutoff`, `fenv`, `res`),
  not just by adding more notes.
- Chords and pads should hold longer than the drums repeat: use `len`.
- Route visuals from the busiest element: `flash <- kick.hit * 0.3`,
  `zoom <- 1 + bass.amp * 0.4`, `hue <- 0.5 + lead.amp * 0.4`.
"#;

pub const EXAMPLE: &str = r#"title "acid tunnel"
bpm 132
seed 7
swing 0.56
scale minor
root 55

inst acid {
  osc saw
  cutoff 400
  res 0.65
  fenv 2.4
  drive 0.4
  decay 0.14
  sustain 0.25
}

track kick {
  euclid(4, 16)
  sound kick
  gain 1.0
}

track hat {
  seq "..x...x...x...x."
  sound hat
  gain 0.35
  pan 0.25
}

track bass {
  seq "x.xxx.x.x.xxx.x."
  notes "0 0 0 3 0 5 3 0 -1 0 0"
  inst acid
  gain 0.75
}

stage {
  shader tunnel
  palette ultraviolet
  hue <- bass.amp * 0.8
  zoom <- 1.0 + kick.hit * 0.5
}
"#;

pub fn generate(prompt: &str, llm: &Llm) -> Result<(String, Patch), String> {
    let system = format!(
        "You write Pulse, a live-coding language for rave music and visuals. \
         You are an expert at arrangement: builds that rise, one beat of silence \
         before a drop, breakdowns that make the return hit harder. Layers are \
         added and removed one at a time, on 4-bar phrases, and every section \
         changes texture rather than density alone. \
         Reply with Pulse source only — no prose, no markdown fences.\n\n{}\n\nEXAMPLE\n{}",
        GRAMMAR, EXAMPLE
    );
    let mut user = format!("Write a complete Pulse patch: {prompt}");
    let mut last_err = String::new();
    for attempt in 0..3 {
        let raw = llm.complete(&system, &user)?;
        let code = strip_fences(&raw);
        match patch::compile(&code) {
            Ok(p) => return Ok((code, p)),
            Err(errs) => {
                last_err = errs
                    .iter()
                    .map(|e| format!("line {}: {}", e.line, e.msg))
                    .collect::<Vec<_>>()
                    .join("\n");
                user = format!(
                    "Your previous patch did not compile:\n{last_err}\n\nHere it is:\n{code}\n\nFix every error and reply with corrected Pulse source only."
                );
                if attempt == 2 {
                    return Err(format!(
                        "the model produced invalid Pulse after 3 tries:\n{last_err}"
                    ));
                }
            }
        }
    }
    Err(last_err)
}

/// Offline fallback so `ask` works without a key: builds a patch from keywords.
pub fn generate_offline(prompt: &str, seed: u64) -> (String, Patch) {
    let lower = prompt.to_lowercase();
    let bpm = if lower.contains("fast") || lower.contains("hard") {
        146.0
    } else {
        128.0
    };
    let dark = lower.contains("dark") || lower.contains("acid") || lower.contains("techno");
    let scale = if dark { "phrygian" } else { "minor" };
    let palette = if dark { "toxic" } else { "ultraviolet" };
    let mut rng = Rng::new(seed as u32 ^ 0x1234_5678);
    let bass_hits = 6 + (rng.next_u32() % 4);
    let src = format!(
        r#"title "generated: {prompt}"
bpm {bpm}
seed {seed}
swing 0.56
scale {scale}
root 55

inst lead {{
  osc saw
  cutoff {cutoff}
  res 0.6
  fenv 2.0
  drive 0.35
}}

track kick {{
  euclid(4, 16)
  sound kick
  gain 1.0
}}

track hat {{
  seq "..x...x...x...x."
  sound hat
  gain 0.3
  pan 0.3
}}

track clap {{
  euclid(2, 16, 4)
  sound clap
  gain 0.35
  reverb 0.3
}}

track bass {{
  euclid({bass_hits}, 16)
  notes "0 0 3 0 5 3 -1 0"
  inst lead
  gain 0.7
}}

stage {{
  shader tunnel
  palette {palette}
  hue <- bass.amp * 0.8
  zoom <- 1.0 + kick.hit * 0.4
}}
"#,
        cutoff = if dark { 320 } else { 700 }
    );
    match patch::compile(&src) {
        Ok(p) => (src, p),
        Err(_) => (
            EXAMPLE.to_string(),
            patch::compile(EXAMPLE).expect("example compiles"),
        ),
    }
}

/// One-line summary of what the director is doing, for the CLI header.
pub fn describe_sections(minutes: f64, bpm: f64) -> String {
    let total = Director::total_bars(minutes, bpm);
    let mut out = format!(
        "  {:.0} bars at {:.0} bpm, every change on a 4-bar phrase\n",
        total, bpm
    );
    for s in plan_set(total) {
        out.push_str(&format!(
            "  {:<9} bars {:>4.0}–{:<4.0}  energy ×{:.2}  lead {:.0} bars\n",
            s.section.name(),
            s.start,
            s.end,
            s.section.factor(0.5),
            lead_bars(s.section).min((s.end - s.start - 1.0).max(1.0))
        ));
    }
    out
}

pub fn set_track_notes(p: &mut Patch, name: &str, notes: &str) -> Result<(), String> {
    let i = p
        .track_index(name)
        .ok_or_else(|| format!("no track `{name}`"))?;
    let parsed = patch::parse_notes(notes)?;
    p.tracks[i].notes = Some(parsed);
    Ok(())
}

pub fn track_names(p: &Patch) -> Vec<String> {
    p.tracks.iter().map(|t| t.name.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> Patch {
        patch::compile(EXAMPLE).unwrap()
    }

    #[test]
    fn energy_moves_with_gain() {
        let mut p = demo();
        let before = energy(&p);
        for t in &mut p.tracks {
            t.params.gain = 0.2;
        }
        assert!(energy(&p) < before);
    }

    #[test]
    fn director_walks_the_whole_arc() {
        let mut p = demo();
        let total = Director::total_bars(4.0, p.bpm);
        let mut d = Director::new(11);
        let mut sections = std::collections::BTreeSet::new();
        let mut bar = 0.0;
        while bar <= total {
            let (s, _) = d.section(bar, total);
            sections.insert(s.name());
            d.tick(&mut p, bar, total);
            d.drain_ramps();
            bar += 1.0;
        }
        assert!(d.moves > 3, "director should move, got {}", d.moves);
        assert!(sections.len() >= 5, "sections seen: {sections:?}");
        assert!(energy(&p).is_finite());
    }

    #[test]
    fn director_is_deterministic() {
        let mut a = demo();
        let mut b = demo();
        let mut d1 = Director::new(5);
        let mut d2 = Director::new(5);
        for bar in 0..200 {
            let l1 = d1.tick(&mut a, bar as f64, 200.0);
            let r1 = d1.drain_ramps();
            let l2 = d2.tick(&mut b, bar as f64, 200.0);
            let r2 = d2.drain_ramps();
            assert_eq!(l1, l2);
            assert_eq!(r1, r2);
        }
        assert_eq!(a.tracks.len(), b.tracks.len());
    }

    #[test]
    fn sections_land_on_four_bar_phrases() {
        for minutes in [2.0, 5.0, 12.0] {
            let total = Director::total_bars(minutes, 132.0);
            let plan = plan_set(total);
            assert_eq!(plan.first().unwrap().start, 0.0);
            assert!((plan.last().unwrap().end - total).abs() < 1e-9);
            for pair in plan.windows(2) {
                assert!(
                    (pair[0].end - pair[1].start).abs() < 1e-9,
                    "sections must be contiguous: {:?}",
                    plan
                );
                assert_eq!(
                    pair[1].start % 4.0,
                    0.0,
                    "boundary {} is not on a 4-bar phrase",
                    pair[1].start
                );
                assert!(
                    pair[1].start - pair[0].start >= 4.0,
                    "sections must be at least 4 bars: {:?}",
                    plan
                );
            }
        }
    }

    #[test]
    fn drops_are_prepared_with_a_riser_fill_and_gap() {
        let mut p = demo();
        let total = Director::total_bars(3.0, p.bpm);
        let drop_bar = plan_set(total)
            .into_iter()
            .find(|s| s.section == Section::Drop)
            .unwrap()
            .start;
        let mut d = Director::new(3);
        let mut log = Vec::new();
        let mut bar = 0.0;
        while bar <= drop_bar + 1.0 {
            log.extend(d.tick(&mut p, bar, total));
            bar += 1.0;
        }
        let joined = log.join("\n");
        assert!(joined.contains("transition → drop"), "{joined}");
        assert!(joined.contains("riser"), "{joined}");
        assert!(joined.contains("fill"), "{joined}");
        assert!(joined.contains("gap"), "{joined}");

        // The gap is audible, not just logged: the floor's fader is at zero
        // half a beat before the drop lands.
        let ramps = d.drain_ramps();
        let gap_beat = drop_bar * 4.0 - 0.5;
        let muted = ramps.iter().any(|r| {
            r.track.as_deref() == Some("kick")
                && r.param == Param::Gain
                && r.is_active(gap_beat)
                && r.value_at(gap_beat) < 0.2
        });
        assert!(muted, "kick should be silent before the drop: {ramps:?}");
    }

    #[test]
    fn only_the_drop_gap_silences_a_track() {
        let mut p = demo();
        let total = Director::total_bars(4.0, p.bpm);
        let drops: Vec<f64> = plan_set(total)
            .iter()
            .filter(|s| matches!(s.section, Section::Drop | Section::Drop2))
            .map(|s| s.start * 4.0)
            .collect();
        let mut d = Director::new(4);
        let mut all = Vec::new();
        let mut bar = 0.0;
        while bar < total {
            d.tick(&mut p, bar, total);
            all.extend(d.drain_ramps());
            bar += 1.0;
        }
        for r in &all {
            if r.param != Param::Gain || r.to > 1e-3 {
                continue;
            }
            // The kick leaves for the breakdown; everything else may only be
            // silenced by the one-beat gap right before a drop.
            if r.track.as_deref() == Some("kick") {
                continue;
            }
            let in_gap = drops
                .iter()
                .any(|b1| r.start >= b1 - 4.0 - 1e-6 && r.end <= b1 + 1.0);
            assert!(
                in_gap,
                "ramp silencing {:?} on [{}, {}] is not a drop gap",
                r.track, r.start, r.end
            );
        }
    }

    #[test]
    fn a_breakdown_does_not_slam_the_kick_back() {
        let mut p = demo();
        let total = Director::total_bars(3.0, p.bpm);
        let bd = plan_set(total)
            .iter()
            .find(|s| s.section == Section::Breakdown)
            .unwrap()
            .start;
        let mut d = Director::new(2);
        let mut bar = 0.0;
        while bar <= bd {
            d.tick(&mut p, bar, total);
            bar += 1.0;
        }
        let g = d.effective_gain("kick", 1.0, bd * 4.0);
        assert!(g < 0.2, "kick fader at the breakdown is {g}, should be out");
    }

    #[test]
    fn every_parameter_change_is_ramped() {
        let mut p = demo();
        let total = Director::total_bars(4.0, p.bpm);
        let mut d = Director::new(9);
        let mut all: Vec<crate::automation::Ramp> = Vec::new();
        let mut changes: Vec<(f64, &'static str, String)> = Vec::new();
        let mut bar = 0.0;
        while bar < total {
            let before = p.clone();
            d.tick(&mut p, bar, total);
            all.extend(d.drain_ramps());
            for (a, b) in p.tracks.iter().zip(before.tracks.iter()) {
                if (a.params.gain - b.params.gain).abs() > 1e-4 {
                    changes.push((bar, "gain", a.name.clone()));
                }
                if (a.params.cutoff - b.params.cutoff).abs() > 1.0 {
                    changes.push((bar, "cutoff", a.name.clone()));
                }
            }
            bar += 1.0;
        }
        assert!(
            !changes.is_empty(),
            "the director should have changed something"
        );
        for (bar, param, name) in changes {
            let beat = bar * 4.0;
            let has = all.iter().any(|r| {
                r.track.as_deref() == Some(name.as_str())
                    && r.param.name() == param
                    && r.start <= beat + 4.0
                    && r.end >= beat
            });
            assert!(has, "{param} on {name} changed at bar {bar} with no ramp");
        }
    }

    #[test]
    fn strip_fences_removes_markdown() {
        let s = "```pulse\nbpm 130\n```\ntrack x { }";
        let out = strip_fences(s);
        assert!(out.starts_with("bpm 130"));
        assert!(!out.contains("```"));
    }

    #[test]
    fn offline_generator_produces_valid_patches() {
        for (i, prompt) in ["dark acid techno", "fast rave", "melodic house"]
            .iter()
            .enumerate()
        {
            let (_, p) = generate_offline(prompt, i as u64);
            assert!(!p.tracks.is_empty());
            assert!(energy(&p) > 0.0);
        }
    }

    #[test]
    fn tracks_can_be_retuned() {
        let mut p = demo();
        set_track_notes(&mut p, "bass", "0 3 5 .").unwrap();
        assert_eq!(p.tracks[2].notes.as_ref().unwrap().len(), 4);
    }
}
