//! Parameter automation: the ramps that make the agent's moves glide instead
//! of jump. A ramp is an absolute, beat-timed interpolation the engine applies
//! when it starts a voice (and, for master, every block).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Param {
    Gain,
    Cutoff,
    Res,
    Pan,
    Fenv,
    SendDelay,
    SendRev,
    SendConv,
    Lfo,
    LfoDepth,
    LfoCut,
    Drive,
    Glide,
    Pitch,
    Crush,
    Chorus,
    Master,
}

impl Param {
    /// Every name the language accepts, for `automate` lines and for good
    /// "unknown parameter" messages.
    pub const NAMES: &'static [&'static str] = &[
        "gain", "cutoff", "res", "pan", "fenv", "delay", "reverb", "conv", "lfo",
        "lfo_depth", "lfo_cut", "drive", "glide", "pitch", "crush", "chorus", "master",
    ];

    pub fn from_name(name: &str) -> Option<Param> {
        Some(match name {
            "gain" => Param::Gain,
            "cutoff" | "cut" => Param::Cutoff,
            "res" | "reso" => Param::Res,
            "pan" => Param::Pan,
            "fenv" => Param::Fenv,
            "delay" => Param::SendDelay,
            "reverb" | "rev" => Param::SendRev,
            "conv" => Param::SendConv,
            "lfo" => Param::Lfo,
            "lfo_depth" | "wobble" => Param::LfoDepth,
            "lfo_cut" => Param::LfoCut,
            "drive" => Param::Drive,
            "glide" | "portamento" => Param::Glide,
            "pitch" => Param::Pitch,
            "crush" => Param::Crush,
            "chorus" => Param::Chorus,
            "master" => Param::Master,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Param::Gain => "gain",
            Param::Cutoff => "cutoff",
            Param::Res => "res",
            Param::Pan => "pan",
            Param::Fenv => "fenv",
            Param::SendDelay => "delay",
            Param::SendRev => "reverb",
            Param::SendConv => "conv",
            Param::Lfo => "lfo",
            Param::LfoDepth => "lfo_depth",
            Param::LfoCut => "lfo_cut",
            Param::Drive => "drive",
            Param::Glide => "glide",
            Param::Pitch => "pitch",
            Param::Crush => "crush",
            Param::Chorus => "chorus",
            Param::Master => "master",
        }
    }

    /// Filters sound linear in pitch, not in Hz — sweep them geometrically.
    fn geometric(self) -> bool {
        matches!(self, Param::Cutoff | Param::Fenv)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ramp {
    /// `None` targets the master bus.
    pub track: Option<String>,
    pub param: Param,
    pub from: f32,
    pub to: f32,
    /// Absolute musical position, in beats.
    pub start: f64,
    pub end: f64,
}

impl Ramp {
    pub fn new(
        track: Option<&str>,
        param: Param,
        from: f32,
        to: f32,
        start: f64,
        end: f64,
    ) -> Ramp {
        Ramp {
            track: track.map(|s| s.to_string()),
            param,
            from,
            to,
            start,
            end: end.max(start + 1e-4),
        }
    }

    /// A ramp that holds a value for its window.
    pub fn hold(track: Option<&str>, param: Param, value: f32, start: f64, end: f64) -> Ramp {
        Ramp::new(track, param, value, value, start, end)
    }

    pub fn is_active(&self, beat: f64) -> bool {
        beat >= self.start && beat <= self.end
    }

    /// Value at a musical position. Outside the window this reports the
    /// nearest end, but the engine only applies *active* ramps, so the patch
    /// takes over again once the ramp is done.
    pub fn value_at(&self, beat: f64) -> f32 {
        if beat <= self.start {
            return self.from;
        }
        if beat >= self.end {
            return self.to;
        }
        let t = ((beat - self.start) / (self.end - self.start)).clamp(0.0, 1.0) as f32;
        if self.param.geometric() {
            let from = self.from.max(1e-3);
            let to = self.to.max(1e-3);
            (from * (to / from).powf(t)).clamp(1.0, 20_000.0)
        } else {
            self.from + (self.to - self.from) * t
        }
    }

    pub fn duration(&self) -> f64 {
        self.end - self.start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gain_ramps_linearly_and_clamps_outside_its_window() {
        let r = Ramp::new(Some("bass"), Param::Gain, 0.2, 0.8, 8.0, 12.0);
        assert!((r.value_at(8.0) - 0.2).abs() < 1e-6);
        assert!((r.value_at(10.0) - 0.5).abs() < 1e-6);
        assert!((r.value_at(12.0) - 0.8).abs() < 1e-6);
        assert!((r.value_at(0.0) - 0.2).abs() < 1e-6, "before the window");
        assert!((r.value_at(99.0) - 0.8).abs() < 1e-6, "after the window");
        assert!(!r.is_active(0.0) && r.is_active(9.0) && !r.is_active(20.0));
    }

    #[test]
    fn cutoff_ramps_geometrically() {
        // 100 Hz → 1600 Hz: halfway through should be ~400 Hz, not 850.
        let r = Ramp::new(Some("pad"), Param::Cutoff, 100.0, 1600.0, 0.0, 4.0);
        let mid = r.value_at(2.0);
        assert!((mid - 400.0).abs() < 1.0, "geometric midpoint, got {mid}");
    }

    #[test]
    fn a_hold_ramp_is_flat() {
        let r = Ramp::hold(Some("kick"), Param::Gain, 0.0, 4.0, 5.0);
        for b in [4.0, 4.5, 5.0] {
            assert_eq!(r.value_at(b), 0.0);
        }
    }

    #[test]
    fn degenerate_windows_do_not_panic() {
        let r = Ramp::new(None, Param::Master, 1.0, 0.0, 3.0, 3.0);
        assert!(r.end > r.start);
        assert!(r.value_at(3.0).is_finite());
    }
}
