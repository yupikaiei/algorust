//! The crowd, as a signal.
//!
//! Serve the app on a network, open `/crowd` on a phone, and every tap becomes
//! a measurement. `crowd` is energy in 0..1 (how fast people are tapping),
//! `crowd.chill` is its inverse stretched over time, so a patch can say
//! `flash <- crowd * 0.9` and be driven by the room rather than the clock.

use std::collections::HashMap;


/// How long a tap keeps counting.
const WINDOW: f64 = 3.0;
/// Taps per second that count as "the room is going off".
const SATURATION: f64 = 7.0;
/// A device is "present" if it tapped within this many seconds.
const PRESENCE: f64 = 20.0;

#[derive(Debug, Default)]
pub struct Crowd {
    taps: std::collections::VecDeque<f64>,
    people: HashMap<String, f64>,
    total: u64,
}

impl Crowd {
    /// A tap from one device. `weight` lets an accelerometer shake count for
    /// less than a deliberate hit.
    pub fn tap(&mut self, who: &str, now: f64, weight: f64) {
        let weight = weight.clamp(0.05, 1.0);
        // One tap per 30 ms per device: a shake should not flood the window.
        if let Some(last) = self.people.get(who) {
            if now - last < 0.03 {
                return;
            }
        }
        self.people.insert(who.to_string(), now);
        self.total += 1;
        // A heavy tap leaves two marks, a light shake one.
        let marks = if weight > 0.75 { 2 } else { 1 };
        for _ in 0..marks {
            self.taps.push_back(now);
        }
        self.prune(now);
    }

    fn prune(&mut self, now: f64) {
        while self.taps.front().is_some_and(|t| now - *t > WINDOW) {
            self.taps.pop_front();
        }
        self.people.retain(|_, t| now - *t <= PRESENCE);
    }

    /// Taps per second, normalised to 0..1.
    pub fn energy(&mut self, now: f64) -> f64 {
        self.prune(now);
        let per_sec = self.taps.len() as f64 / WINDOW;
        (per_sec / SATURATION).clamp(0.0, 1.0)
    }

    /// The inverse, but it also rises as the room goes quiet: silence for a
    /// few seconds is a full 1.0, which is what `crowd.chill` is for.
    pub fn chill(&mut self, now: f64) -> f64 {
        1.0 - self.energy(now)
    }

    /// Devices that tapped recently.
    pub fn people(&mut self, now: f64) -> usize {
        self.prune(now);
        self.people.len()
    }

    pub fn total(&self) -> u64 {
        self.total
    }

    /// Time since the last tap, in seconds (large when nobody has ever tapped).
    pub fn since_last(&mut self, now: f64) -> f64 {
        self.taps.back().map(|t| now - *t).unwrap_or(f64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(n: u8) -> String {
        format!("device-{n}")
    }

    #[test]
    fn silence_is_zero_energy_and_full_chill() {
        let mut c = Crowd::default();
        assert_eq!(c.energy(10.0), 0.0);
        assert_eq!(c.chill(10.0), 1.0);
        assert_eq!(c.people(10.0), 0);
    }

    #[test]
    fn energy_scales_with_taps_and_decays() {
        let mut c = Crowd::default();
        // A polite room: one tap per second from three people.
        for i in 0..3 {
            c.tap(&dev(i), 10.0 + i as f64 * 0.5, 1.0);
        }
        let quiet = c.energy(11.0);
        assert!(quiet > 0.0 && quiet < 0.3, "{quiet}");

        // A drop: twenty people, two taps each.
        for round in 0..2 {
            for i in 0..20u8 {
                c.tap(&dev(i), 20.0 + round as f64 * 0.2, 1.0);
            }
        }
        let loud = c.energy(20.4);
        assert!(loud > 0.9, "{loud}");

        // Ten seconds of nothing.
        assert_eq!(c.energy(31.0), 0.0);
        assert_eq!(c.chill(31.0), 1.0);
    }

    #[test]
    fn one_device_cannot_flood_the_window() {
        let mut c = Crowd::default();
        for i in 0..500 {
            c.tap(&dev(1), 5.0 + i as f64 * 0.001, 1.0);
        }
        // 500 taps in 0.5s from one device would be ~100/s: the rate limit
        // keeps it to one per 30 ms.
        assert!(c.energy(5.5) <= 1.0);
        assert_eq!(c.people(5.5), 1);
        assert!(c.total() < 30, "{}", c.total());
    }

    #[test]
    fn people_counts_recent_devices_only() {
        let mut c = Crowd::default();
        c.tap(&dev(1), 0.0, 1.0);
        c.tap(&dev(2), 0.0, 1.0);
        assert_eq!(c.people(1.0), 2);
        assert_eq!(c.people(60.0), 0);
    }
}
