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

- **D minor**, 96 bpm, 80 bars (~3:20), 31 arrangement sections.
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
  and sparse Karoryfer gang phrases. Screams and sung layers overlap by design in the choruses and bridge.
- No synthesizers: all tracks are sample tracks.

## Added for the sung chorus and revision passes (all CC0)

- **Sung lead / pre-chorus / bridge / harmony source**: **"Contact"** by
  **f-r-a-g-i-l-e**, <https://freesound.org/people/f-r-a-g-i-l-e/sounds/631575/> —
  **CC0 1.0** ("standalone vocal samples from a new song I wrote ... this is me
  singing ... feel free to sample me however you want"). Downloaded the Freesound
  HQ preview MP3. Slices used:
  - `vox_lead_a.wav` — 29.10–31.95 s (B-minor phrase; 48 kHz mono, high-pass
    90 Hz, −1.5 dB @ 250 Hz, +2 dB treble @ 4.5 kHz, +8 dB into limiter 0.85,
    5 ms in / 30 ms out fade, normalised −16 dBFS RMS). The patch plays it with
    `pitch 3` (B minor → D minor) and bar-length slices (each ≤1 bar; no stretch).
  - `vox_lead_b.wav` — 11.80–14.65 s (different B-minor phrase, same edits).
  - `vox_lead_pre.wav` — 7.95–11.10 s (B-minor phrase used for the pre-chorus
    pickup; same edits; field `notes` pitches D/F/A/F in D minor).
  - `vox_lead_*_dbl.wav` — the same takes delayed 14 ms, high-pass 110 Hz,
    low-pass 9 kHz, normalised; used as panned support doubles.
  - Bridge vocal uses the same `vox_lead_a/b` files at bars 58–61.
  - Harmony tracks `vox_lead_a_harm` / `vox_lead_b_harm` reuse the same
    `vox_lead_a.wav` / `vox_lead_b.wav` files pitched a diatonic third above via
    the engine's `notes` field.

- **Drum kit**: `drums/kick_1..3.wav`, `snare_1..3.wav`, `hihat_1..3.wav`,
  `openhat_1..2.wav`, `crash_1..2.wav`, `tom_hi_1..2.wav`, `tom_lo_1..2.wav`
  are the Karoryfer Big Rusty Drums CC0 recordings already credited in
  `../metal/CREDITS.md`, peak-normalised to −1 dBFS with 1 ms / 15 ms fades
  (no other processing), 48 kHz mono. The patch uses these files via the
  `samples/lp/drums/...` paths (the originals remain in `samples/metal/`).

- **Screams**: `scream_1..8.wav` are the HaelDB CC0 male yells from
  `samples/metal/yell_11,12,21,22,31,32,y1,y2.wav` (credited in
  `../metal/CREDITS.md`), trimmed to the first sustained vocal onset
  (0.24–1.47 s of leading silence removed; 10 ms RMS threshold −33 dBFS),
  faded 5 ms in / 30 ms out, normalised −15 dBFS RMS / −1 dBFS peak.

- **Rap doubles**: `rap_verse1_dbl.wav` and `rap_verse2_dbl.wav` are the
  `rap_verse1.wav` / `rap_verse2.wav` slices above (blainksaint, CC0)
  delayed 14 ms, high-pass 100 Hz, low-pass 9 kHz, normalised −17 dBFS RMS.
  The patch still uses `tempo 82` to match the rap's original grid to 96 bpm.

- **Second clean guitar take**: `gtr_clean_2.wav` — FreePats Electric Guitar
  FSBS Clean `E2_s1_soft_02.flac` (CC0, same repo/licence as `gtr_clean_1`),
  trimmed 2.4 s, 0.25 s fade-out, high-pass 65 Hz, normalised −21 dBFS RMS.
  Used for the mirrored right/left clean arpeggio tracks.

- **Content note**: all vocal material is instrumentalised / rearranged under
  CC0 1.0; the rap lyrics come from blainksaint's CC0 acapella and the sung
  syllables from f-r-a-g-i-l-e's CC0 "Contact" vocal slices. Neither source
  mentions or endorses this project.

## Second takes added for iteration 9

- `vox_lead_a2.wav` and `vox_lead_b2.wav` are two further CC0 "Contact" (f-r-a-g-i-l-e, Freesound 631575) slices (16.4–19.1 s and 21.8–24.5 s), processed like the leads (HP 90 Hz, −1.5 dB @ 250 Hz, +2 dB @ 4.5 kHz, +8 dB into limiter 0.85, fades, normalised −16 dBFS RMS), used as independent second-take doubles in `vox_lead_a_dbl2` / `vox_lead_b_dbl2`.
