# `samples/lp/` credits and edits

Every sound in `examples/hybrid_static.pls` is a recorded sample. There are no
oscillators and no synthesized tracks.

## New recordings in this folder

- `rap_verse1.wav` (16 bars, 46.83 s at 48 kHz mono)
  - Source: **"Acapella rap about the Toxic Avenger 82 bpm"** by **blainksaint**,
    <https://freesound.org/people/blainksaint/sounds/738228/> — **CC0 1.0**.
  - Downloaded the Freesound HQ preview MP3. Measured the acapella grid:
    82.0 bpm, beat phase 0.582 s (bar = 2.9268 s). Cut **source bars 7–23**
    (21.070 s → 67.899 s, exact 16 bars) so the rap keeps its own bar grid.
  - Edit: 48 kHz mono, high-pass 85 Hz, −1.5 dB at 220 Hz, +2 dB treble at
    4.5 kHz, +10 dB gain into a look-ahead limiter (0.85 ceiling, 5 ms attack,
    50 ms release), 5 ms fades, normalised to −17 dBFS RMS (−3 dB peak).
  - In the patch the track carries `tempo 82`; the engine time-stretches it
    (pitch preserved) to the song's 96 bpm, so the 16 source bars land exactly
    on bars 8–24.

- `rap_verse2.wav` (8 bars, 23.415 s at 48 kHz mono)
  - Same source and CC0 licence. Cut **source bars 31–39** (91.314 s →
    114.728 s, exact 8 bars).
  - Edit: high-pass 85 Hz, −1.5 dB at 220 Hz, +2 dB treble at 4.5 kHz, +4 dB
    gain into the same limiter, 5 ms fades, −17.1 dBFS RMS.
  - Patch `tempo 82`, lands on bars 48–56.

- `gtr_clean_1.wav` (2.4 s, 48 kHz mono)
  - Source: **FreePats Electric Guitar FSBS Clean**, `samples/bridge/E2_s1_soft_01.flac`
    in <https://github.com/freepats/electric-guitar-FSBS-clean> — **CC0 1.0**
    (see that repo's `LICENSE.txt`).
  - Edit: trimmed to 2.4 s with a 0.25 s fade-out, high-pass 65 Hz, normalised
    to −21 dBFS RMS (peak −9.4 dBFS). The patch plays it with `pitch -2`
    (E2 → D2) for the clean arpeggios.

- `scratch_lift.wav` (4.57 s, 48 kHz mono)
  - Source: **"Scratch 2x.wav"** by **LiftPizzas**,
    <https://freesound.org/people/LiftPizzas/sounds/610675/> — **CC0 1.0**.
  - Freesound HQ preview MP3; high-pass 110 Hz; normalised to −21.7 dBFS RMS /
    −1 dBFS peak. Used for the long scratch fills at section changes.

- `scratch_chuck.wav` (0.705 s, 48 kHz mono)
  - Source: **"Vinyl Scratch"** by **ChuckChuckGoof**,
    <https://freesound.org/people/ChuckChuckGoof/sounds/668909/> — **CC0 1.0**.
  - Freesound HQ preview MP3; trimmed 0.72 s, high-pass 120 Hz, normalised to
    −15.8 dBFS RMS / −1 dBFS peak. Used in the rhythmic scratch bank.

- `scratch_trap.wav` (0.243 s, 48 kHz mono)
  - Source: **"DJ Scratch 1.wav"** by **Trapmusicallstar**,
    <https://freesound.org/people/Trapmusicallstar/sounds/527374/> — **CC0 1.0**.
  - Freesound HQ preview MP3; high-pass 120 Hz, normalised to −15 dBFS RMS /
    −1.7 dBFS peak. Used in the rhythmic scratch bank.

## Reused recordings (already in this repository)

All of these are CC0; full sources and edit notes are in
[`../metal/CREDITS.md`](../metal/CREDITS.md) and `samples/iron/CREDITS.md`.

- Drums: Karoryfer Big Rusty Drums close-miked kit (`samples/metal/kick_*.wav`,
  `snare_*.wav`, `hihat_*.wav`, `openhat_*.wav`, `crash_*.wav`, `tom_*.wav`).
- Distorted guitars: FreePats Electric Guitar FSBS dist1 (`gtr_rhythm_1..3.wav`,
  `gtr_lead_1..2.wav`).
- Bass: FreePats Picked Bass YR E1 recording, prepared as
  `samples/metal/bass_low.wav`.
- Screams: HaelDB "male gruntyelling sounds" (`samples/metal/yell_*.wav`).
- Gang phrases: Karoryfer 272 Merry Orks (`samples/metal/vox_*.wav`).
- Ambience / swells: CC0 Sample Pi / Sonic Pi material
  (`samples/iron/vinyl_hiss.wav`, `samples/iron/reverse_cymbal.wav`).

## Use in `examples/hybrid_static.pls`

Nu-metal / rap-rock in the spirit of Hybrid Theory-era Linkin Park:

- **D minor**, 96 bpm, 72 bars (~3:00), 22 arrangement sections.
- Drop-D register: guitars/bass/lead use `pitch -2` so the FreePats E2 guitar
  recordings sit at D2, the E1 bass at D1, and the E4 lead at D4.
- Harmony: 4-bar **Dm–Bb–F–C** (i–VI–III–VII in D minor).
  - Guitar roots are scale degrees `0 5 2 -1` (D2, Bb2, F2, C2).
  - Bass roots are `0 5 2 6` (D1, Bb1, F1, C2) so every bass note keeps a
    bass-register pitch.
  - Clean guitar arpeggio: Dm `D F A D`, Bb `Bb D F Bb`, F `F A C F`, C
    `C E G C`.
  - Real guitar hook (chorus): chord tones over each bar — Dm `A A G F A`,
    Bb `Bb D Bb F Bb`, F `A C A F A`, C `G C G E G`.
- Structure: clean+scratch intro → rap verse 1 (bars 8–24) → heavy pre-chorus
  → screamed chorus with real guitar hook (32–48) → rap verse 2 (48–56) →
  half-time bridge with clean guitar and build → final chorus (64–72).
- Vocals: real CC0 rap verses, HaelDB screams in the pre-chorus/chorus/bridge,
  and sparse Karoryfer gang phrases. No vocals overlap on the same bar.
- No synthesizers: all 35 tracks are sample tracks.
