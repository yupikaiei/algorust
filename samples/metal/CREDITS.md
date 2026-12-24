# Synthetic Hell — sample sources, licences and edits

Every instrument and every voice in `examples/synthetic_hell.pls` is a real
recording, not a synthesizer. The engine only plays the recordings back through
its sampler (`sample`, `notes` and `chord pow` for pitched instruments, sample
banks for round-robin). All sources are CC0 1.0; attribution is kept here even
though CC0 does not require it.

## Real drums — Karoryfer "Big Rusty Drums" (CC0 1.0)

- Source: https://github.com/sfzinstruments/karoryfer.big-rusty-drums
- Licence: CC0 1.0 (see `LICENSE` in that repository)
- Chosen close-mic samples, all converted to 48 kHz / 16-bit mono WAV, trimmed
  with short fades:
  - `kick_1..3.wav` — `Samples/kick_24/kick/kick/k_vl12_rr1..3.flac` (0–0.5 s)
  - `snare_1..3.wav` — `Samples/snare_14/center/top/sn_center_vl10_rr1..3.flac` (0–0.6 s, presence/listening EQ)
  - `hihat_1..3.wav` — `Samples/hihat_14/cl/cl/ht_cl_vl6_rr1..3.flac` (0–0.22 s)
  - `openhat_1..2.wav` — `Samples/hihat_14/open/cl/ht_open_vl6_rr1..2.flac` (0–0.7 s)
  - `crash_1..2.wav` — `Samples/crash_17/cr/cl/cr_vl5_rr1..2.flac` (0–3 s)
  - `tom_hi_1..2.wav` — `Samples/tom_14/center/cl/t14_vl6_rr1..2.flac` (0–0.8 s)
  - `tom_lo_1..2.wav` — `Samples/tom_18/center/cl/t18_vl8_rr1..2.flac` (0–0.8 s)

## Real guitar — FreePats "Electric Guitar FSBS dist1" (CC0 1.0)

- Source: https://github.com/freepats/electric-guitar-FSBS-dist1
- Licence: CC0 1.0 (see `LICENSE.txt` in that repository)
- Samples (real distorted electric guitar, bridge pickup, 48 kHz stereo–compatible):
  - `gtr_rhythm_1..3.wav` — `samples/bridge/E2_s1_01..03.flac`, trimmed to 1.5 s
  - `gtr_lead_1..2.wav` — `samples/bridge/E4_s6_01..02.flac`, trimmed to 2.4 s
- Edits: trimmed and faded, 48 kHz / 16-bit WAV, presence EQ
  (250 Hz −2.5 dB, 2.8 kHz +5 dB, 5.5 kHz +3 dB, 7 kHz shelving +2 dB) and a
  safety limiter so repeated pitched playback stays clean.
- `examples/synthetic_hell.pls` uses `E2` as the root sample with `chord pow`
  and scale-degree `notes` for the double-tracked rhythm guitars, and `E4` for
  the solo; no oscillator is used.

## Real bass — FreePats "Picked Electric Bass YR" (CC0 1.0)

- Source: https://github.com/freepats/electric-bass-YR
- Licence: CC0 1.0 (see `LICENSE.txt` in that repository)
- Sample: `samples/pick/E.flac` (E1, ~41 Hz) → `bass_1.wav`
- Edits: trimmed to 2 s with fade, 48 kHz / 16-bit mono, high-pass 40 Hz,
  presence EQ (180 Hz −2 dB, 900 Hz +4 dB, 4 kHz shelving +1.5 dB), limiter.

## Real death-metal vocals — Karoryfer "272 Merry Orks" (CC0 1.0)

- Source: https://github.com/sfzinstruments/karoryfer.272-merry-orks
- Release: https://github.com/sfzinstruments/karoryfer.272-merry-orks/releases/download/v1.001/Karoryfer.272_Merry_Orks.v1.001.zip
- Licence: CC0 1.0 (see `LICENSE` in that repository)
- A recorded female death-metal vocalist, including 70 pre-drop phrases recorded
  at 128 bpm and short growls. This song is also 128 bpm so the phrases land on
  the bar grid without stretching.
- Edits: 44.1 kHz 24-bit → 48 kHz / 16-bit mono, 75 Hz high-pass, compression
  (ratio 10, fast attack/release) and RMS-matched to about −15 dBFS with a
  peak limiter.
- Phrase samples used (pattern positions in the 96-bar song):
  - `vox_the_humans_are_coming.wav` — "The humans are coming" — bar 4
  - `vox_go.wav` — "Go" — bars 7, 60, 93
  - `vox_here_we_go.wav` — "Here we go" — bars 8, 70
  - `vox_light_it_up.wav` — "Light it up" — bar 16
  - `vox_are_you_ready.wav` — "Are you ready" — bar 24
  - `vox_are_you_ready_for_this.wav` — "Are you ready for this" — bar 28
  - `vox_well_exterminate_the_outsiders.wav` — "We'll exterminate the outsiders" — bars 32, 72
  - `vox_rotting_in_synthetic_hell.wav` — "Rotting in synthetic hell" — bars 36, 76
  - `vox_you_aint_stopping_us_now.wav` — "You ain't stopping us now" — bars 40, 80
  - `vox_its_only_the_beginning.wav` — "It's only the beginning" — bars 44, 84, 90
  - `vox_hell_yeah.wav` — "Hell yeah" — bars 48, 88
  - `vox_bring_the_noise.wav` — "Bring the noise" — bar 50
  - `vox_lets_go.wav` — "Let's go" — bar 52
  - `vox_turn_it_up.wav` — "Turn it up" — bar 54
  - `vox_one_two_three_four.wav` — "One two three four" — bar 56
  - `vox_like_it_loud.wav` — "Like it loud" — bar 66
  - `vox_argh_rr1.wav`, `vox_argh_rr2.wav`, `vox_ugh_rr1.wav`, `vox_hey_rr1.wav`,
    `vox_oh_rr1.wav` — short growls, round-robin bank in the `growl` track.

## Real male screams — HaelDB "Male Grunt/Yelling sounds" (CC0 1.0)

- Source: https://opengameart.org/content/male-gruntyelling-sounds
- Licence: CC0 / OGA-BY 3.0 (dual-licensed; used under CC0)
- Four recorded male vocalists, ~10–12 screams/grunts each, recorded on a
  Neumann mic through an Avalon 2022 preamp.
- Selected samples: `yell_11.wav`, `yell_12.wav`, `yell_21.wav`, `yell_22.wav`,
  `yell_31.wav`, `yell_32.wav`, `yell_y1.wav`, `yell_y2.wav` (the longest takes
  from each vocalist).
- Edits: 48 kHz / 16-bit, 75 Hz high-pass, compression, RMS-matched to about
  −15 dBFS with peak limiting (documented in the original pack as CC0).
- Arranged as a round-robin bank in the `yell` track at bars 10, 14, 20, 22,
  26, 62 and 68.

## Convolution reverb

- `samples/iron/hall_ir.wav` — the original CC0 impulse response generated by
  this project for `iron_pendulum.pls` (2.6 s hall, 28 ms pre-delay, ~3.6 kHz
  damping). No third-party recording.

## Honest notes

- There is no live studio performance of a band here: the guitar, bass, drums
  and vocals are real recorded samples, sequenced and mixed in the patch.
- The "lyrics" are a collage of the recorded one-shot phrases above, not a
  newly recorded vocal take. They are a real death-metal vocalist's performance,
  placed on the bar grid at 128 bpm.
- Nothing in this folder is a synthesizer waveform; all pitched tracks read
  recorded samples and transpose them with the engine's sample pitch.

## Use in `examples/metal_pendulum.pls` (real metal / dubstep mix, 174 bpm, E minor)

This patch contains **no synthesizers** — every track is a recorded sample,
including drums and bass:

- Key/register: the song is in **E minor** on the 4-bar progression
  **Em–G–D–A** (scale degrees 0, 2, -1, 3). The guitar and bass samples are
  used at their **native E pitch** (no `pitch` shift), so the roots stay in
  their recorded octaves: guitar roots E2–A2, bass roots E1–A1 (octave accents
  up to A2), and the power-chord fifth is the normal +7 semitones above the
  root.
- Drums: the Big Rusty Drums kit samples above (`kick_*`, `snare_*`, `hihat_*`,
  `openhat_*`, `crash_*`, `tom_*`) plus `samples/iron/amen_174.wav` (a CC0
  recorded break from the project's Sample Pi set), sequenced as 174 bpm DnB
  and half-time dubstep grooves with real rolls, toms and crash.
- Bass: the FreePats Picked Bass YR E1 recording, re-rendered as `bass_low.wav`
  (2 s, 48 kHz mono, low-shelf +5 dB at 90 Hz, gentle cuts at 250/900 Hz,
  presence +1 dB at 3.5 kHz, limiter). The "dubstep wobble" is that real bass
  recording through the engine's resonant low-pass filter with `lfo_shape tri`
  and `lfo_cut` — not an oscillator.
- Guitars: FreePats distorted guitar samples at native pitch (`gtr_rhythm_1..3`
  double-tracked at `chord pow`, `gtr_lead_1..2` for the hook and solo). The
  hook and solo are written in E minor chord tones over Em–G–D–A.
- Vocals: the Karoryfer 272 Merry Orks phrases and growls plus HaelDB male
  screams above, played at native speed (no time-stretch) and placed on bar
  lines with 104-step patterns.
