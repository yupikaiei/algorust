# algorust

An algorave instrument: a live-coding **language**, a real-time **audio engine**, a **visual rig**, and an **agent** that can write and direct — all in one Rust binary with one dependency (`cpal`).

```
algorust serve                 # blank slate: no file, no example, nothing playing
algorust serve examples/acid.pls
# → http://127.0.0.1:8080   (editor + visuals, audio out of the box)
```

With no file it opens on a blank patch — a comment block and nothing else. Nothing is loaded, no example, no sound until you write a track and press RUN. **LEARN** works there too: it drops the first lesson's starter into the editor.

Press **RUN** (⌘↵) to compile while it plays. Save the file and it hot-reloads. Hit **AGENT** and the director takes over the set.

---

## What's in the box

| Part | What it does |
| --- | --- |
| **Pulse** (`src/lexer.rs`, `parser.rs`, `patch.rs`) | A ~30-keyword live-coding language: patterns, instruments, and visuals in one file |
| **Engine** (`src/engine.rs`, `dsp.rs`) | Sample-accurate sequencer, 256-voice polyphony, TPT filters, ADSR, ping-pong delay, reverb, DC-safe master |
| **Rig** (`src/stage.rs`, `assets/index.html`) | Audio-reactive WebGL2/WebGL1 pipeline: FBO bloom, feedback trails, composite glitch/aberration/scan, layers, GPGPU particles, audio texture, pointer/MIDI/OSC/crowd input |
| **Agent** (`src/agent.rs`) | A set director that reads energy and mutates the patch (no API key needed), plus an LLM front end that writes Pulse |
| **Server** (`src/server.rs`) | Dependency-free HTTP + SSE: editor, `/eval`, `/agent`, `/hush`, live state stream |
| **CLI** (`src/main.rs`) | `check`, `render`, `play`, `auto`, `serve`, `ask`, `demo` |

No JS build step, no npm, no node. The whole front-end is one HTML file embedded in the binary.

---

## Quick start

```bash
cargo build --release

./target/release/algorust check  examples/acid.pls       # compile, print structure
./target/release/algorust render examples/acid.pls -o acid.wav --seconds 32
./target/release/algorust play   examples/acid.pls       # live, hot-reload on save
./target/release/algorust serve  examples/acid.pls       # browser editor + visuals
./target/release/algorust auto   examples/rave.pls -m 5 --out set.wav
./target/release/algorust ask    "dark acid techno, 140 bpm, rolling bass"
```

`play` and `serve` open your default output device at its native sample rate. `render` and `auto --out` are offline and deterministic.

Bundled patches: `acid`, `breaks`, `hypnotic`, `rave`, `firestarter`, `breathe`, `iron`, `metal`, `linkin`, `ichwill` (`algorust demo <name>` prints them; use `algorust play examples/metal_pendulum.pls` or `algorust play examples/hybrid_static.pls` to hear, or `afplay out/hybrid_static.wav` for the rendered mix).

`examples/firestarter.pls` is a full song, not a loop: 96 bars at 141 bpm with a written arrangement, a distorted 16th-note riff, a wah layer, a drone, sirens and a gated chorus snare — a study of the Prodigy production, with an original riff in the same key and rhythm family.

`examples/breathe.pls` is the companion piece: 132 bpm, a half-time break, a sub-bass riff walking down the scale, a wah-filtered chord stab, and a filtered intro built from duplicate tracks with `cutoff` set on the drums.

`examples/iron_pendulum.pls` is the crossover: **Prodigy x Pendulum** at 174 bpm, 104 bars over a 4-bar F#m - D - A - E progression: filtered intro → build → two-step drum & bass drop with a soaring supersaw lead hook → half-time Prodigy break with distorted riff, hoover stabs and siren → second drop → 4-on-the-floor rave bridge → breakdown with a 32nd snare roll → final drop → half-time coda → filtered outro. Every synthesized drum is layered with CC0 one-shots and round-robin banks from Sample Pi, an amen break runs under the drops, a 136.9 bpm source break is WSOLA-stretched to 174 and auto-sliced on its transients, and CC0 vocal shouts, tom fills, reverse-cymbal swells, bitcrushed arp, chorused pad, formant vocal chops, stereo convolution + algorithmic reverb, vinyl hiss, dark whoosh, sub boom and per-track EQ/compressor fill out the mix (see `samples/iron/CREDITS.md`).

`examples/hybrid_static.pls` — **Hybrid Static — Nu-Metal / Rap-Rock** — is the Linkin Park-inspired nu-metal track at 96 bpm, 72 bars (~3:00), **D minor**, with **no synthesizers**: every sound is a recorded CC0 sample. It contrasts clean-guitar/scratch/rap verses with screamed, distorted choruses: a real CC0 rap acapella (blainksaint, 82 bpm, sliced on its own bar grid and tempo-stretched to 96 bpm by the engine) on bars 8–24 and 48–56; HaelDB male screams and Karoryfer Merry Orks gang phrases in the pre-chorus, chorus and bridge; Karoryfer Big Rusty Drums; the FreePats picked bass and distorted guitar samples pitched −2 to drop-D register; FreePats clean-guitar arpeggios; and real vinyl-scratch samples from Freesound (`LiftPizzas`, `Trapmusicallstar`, `ChuckChuckGoof`). Harmony is a low-register **Dm–Bb–F–C** progression with guitar roots D2–Bb2–F2–C2, bass roots D1–Bb1–F1–C2, chord-tone clean arpeggios and a chord-aware real-guitar chorus hook (Dm/Bb/F/C). Arrangement: clean intro → rap verse 1 → heavy pre-chorus → screamed chorus with guitar hook → rap verse 2 → half-time clean-guitar bridge → final chorus/ending. Renders to −8.7 LUFS, peak −0.4 dBFS, 11.8 dB crest, 7.7 dB section arc, stereo correlation +0.93; chroma checks confirm D-minor sections and Dm–Bb–F–C bar roots. Sources and edits: `samples/lp/CREDITS.md`.

`examples/ich_will.pls` — **Ich Will (Instrumental)** — is a reference-matched Rammstein-style industrial-metal instrumental at 128 bpm, 121 bars (~3:47), **D minor**, no vocals. Built from stem analysis of the real track and pairing the original instrument roles: recorded CC0 drums (four-on-the-floor Karoryfer kit), picked bass + sub, double-tracked FreePats distorted drop-D guitars (the staccato `D D . . D D D D . . D D D D A A` ostinato with its A answer, low muted chug, open power chords), and Sample Pi impacts/reverse cymbal/vinyl hiss — plus **engine-synthesized original synth layers**: saw/square filter-envelope synth riff and high square riff layer, synth bass mirroring the bass roots, and synth arp + pad for the intro/interlude/bridge. Arrangement mirrors the reference bar-for-bar from the music's entry: quiet D-pedal ostinato intro with no drums → verse 1 (drums enter at 0:21) → chorus → stripped verse 2 → chorus 2 → stop-start tom breakdown → D–Bb–G–A bridge groove → clean-guitar + synth-arp/pad interlude → D–Bb–C–D final → hit and tail. Renders to −12.0 LUFS, true peak −1.9 dBFS, crest 13.0 dB, 16.2 dB range, stereo corr +0.86. Render with `algorust render examples/ich_will.pls -o out/ich_will.wav --seconds 228`.

`examples/metal_pendulum.pls` — **Synthetic Hell — Real Metal / Dubstep Mix** — is the metal x dubstep hybrid at 174 bpm, 104 bars (~2:23), **E minor**, with **no synthesizers**: every sound is a recorded sample, including the drums and bass. The drums are Karoryfer Big Rusty Drums close-miked kit samples plus the CC0 `amen_174` real break; the bass is the FreePats picked electric bass E1 recording, played at its **native pitch** (no octave-up sample chirps) for the E–G–D–A roots and the dubstep wobble is that real bass through a resonant filter LFO (`lfo_shape tri`, `lfo_cut`). Double-tracked real FreePats guitar chugs and open power chords play a low-register **Em–G–D–A** progression (roots stay E2–E3; fifths only a perfect fifth above), a real guitar lead plays the drop hook and the bridge solo in E minor chord tones, and Karoryfer 272 Merry Orks phrases/growls plus HaelDB male screams provide the vocals at native speed (no WSOLA stretch). Arrangement: filtered intro → DnB/metal verse → DnB drop → half-time dubstep drop with filter-wobbled real bass → half-time breakdown → build → big second drop → real guitar solo bridge → final drop → half-time coda → filtered outro. Renders to −8.9 LUFS, peak −0.4 dBFS, 12.5 dB crest, balanced spectrum, a 7.6 dB section arc and E-minor chroma correlation 0.97 with per-bar roots E/G/D/A. Sources and edits: `samples/metal/CREDITS.md`.

`examples/synthetic_hell.pls` is the earlier all-sample metal take at 128 bpm (96 bars): real close-miked drums, distorted guitar, picked bass and death-metal vocal phrases with no synth layers. Kept for reference; `algorust demo metal` now prints the Pendulum Mix.

---

## The Pulse language

A patch is a flat list of settings and blocks. Indentation is free; `#` or `//` starts a comment.

```pulse
title "acid tunnel"
bpm 132
seed 7            # same seed = same performance, every time
swing 0.54        # 0.5 straight … 0.95 heavy shuffle
master 0.85
scale minor       # major minor dorian phrygian lydian mixolydian
root 55           # Hz of degree 0 (55 = A1)
```

### Instruments (reusable presets)

```pulse
inst acid {
  osc saw            # sine saw square tri supersaw fm noise vox
  unison 3           # stacked voices (1..8)
  detune 0.15        # semitone spread between them
  cutoff 380         # filter Hz
  res 0.72           # 0..1 (self-oscillates near 1)
  fenv 2.6           # filter envelope, in octaves
  drive 0.5          # saturation
  attack 0.004  decay 0.13  sustain 0.2  release 0.1
}
```

### Tracks

```pulse
track bass {
  seq "x.xxx.x.x.xxx.x."   # x hit, X accent, . rest
  # or: euclid(5, 16, 3)   # hits, steps, rotation (Bjorklund)

  notes "0 0 -1 0 0 3 0"   # scale degrees; . rest, - hold
  chord min                # maj min m7 maj7 dim aug sus2 sus4 pow oct (or a list)

  step 1/16                # grid: one step per sixteenth note
  len 1/8                  # note length (defaults to just under one step)

  inst acid                # start from a preset…
  cutoff 700               # …then override anything
  gain 0.7  pan 0.1  pitch 0
  chance 0.85              # probability a step fires
  humanize 6               # ± ms of timing jitter
  delay 0.3  reverb 0.4    # sends
  lfo 0.5                  # modulation rate, Hz
  lfo_depth 7              # pitch wobble in semitones (siren, wobble)
  lfo_cut 1.4              # filter wobble in octaves (wah, phaser)
  mute 0
}
```

Drums come from `sound`: `kick snare hat openhat clap tom rim sub crash zap`. A drum track uses `pitch` (semitones) rather than `notes`.

### Songs, not just loops

A patch is a loop until you write an `arrange` block. Each line is a bar range and **exactly** the tracks that play in it; everything else is silent, and a bar nobody claims is silence too. The swap happens on the bar line, with a 40 ms fade so a mute never clicks.

```pulse
arrange {
  bars "0-8    drone kick"                    # intro
  bars "8-24   drone kick hat snare bass"
  bars "24-48  drone kick hat snare bass riff shout"   # verse
  bars "48-72  drone kick hat snare bass riff stab"    # chorus is bigger
  bars "72-80  drone siren"                   # breakdown
  bars "80-96  drone kick"                    # outro
}
```

With an arrangement you are composing; without one the `auto` director is free to improvise. The two are deliberately different modes: the director rewrites melodies, which is the last thing you want on a written song.

### Visuals

```pulse
stage {
  shader tunnel      # tunnel bars grid rings plasma warp bulbs fractal voronoi
                     # march kaleido terrain glitch none
  palette ultraviolet  # ultraviolet acid ember ice mono rave toxic sunset

  hue 0.55  sat 0.8  bright 0.65  speed 1  zoom 1
  warp 0.5  glow 0.45  grain 0.15  flash 0  spin 0  size 1

  hue  <- 0.55 + bass.amp * 0.35     # <- means "live", 60 fps
  zoom <- 1.0 + kick.hit * 0.45
  flash <- clap.hit * 0.3
}
```

Live signals: `track.amp` (smoothed level), `track.hit` (decaying trigger pulse), `master.amp`, `time`, `bar`, `beat`, `bpm`.
Functions: `sin cos tanh abs floor fract min max pow nz`. Arithmetic: `+ - * / %`. `1/4` divides to `0.25`.

Everything is one language: the same expression evaluator handles `bpm (60 + 4) * 2` and `hue <- sin(bar * 0.5) * 0.2 + 0.5`.

### Errors

Compile errors are reported with the offending line and a caret, both in the terminal and in the editor:

```
error: unknown parameter `gaim` in track `bass` — expected one of seq, euclid, notes, …
 12 |   gaim 0.7
    |   ^
```

---

## The agent

Two modes, one binary.

**1. Set director** (no key, works offline) — `algorust auto file.pls`, or press **AGENT** in the browser.

It measures each patch's energy (gain × pattern density × brightness × chord weight, shown by `algorust check`), compares it to the target for the current section, and takes one of a few dozen musical actions: open filters, thin a pattern, rewrite a melody in the scale, move the stage palette, drop the kick for the breakdown. Targets are **relative to the patch's own baseline**, so a sparse patch and a wall-of-sound patch both get a full arc:

```
  section     bars (2-min set @150)   energy vs baseline   the device
  intro        0–8                    ×0.76                filter closed, long tail
  build        8–20                   ×0.85                filters open, hats tighten
  drop        20–36                   ×1.08                riser → 1-beat silence → impact
  breakdown   36–44                   ×0.59                kick falls away, reverb opens
  drop II     44–64                   ×1.11                second gap, melody rewritten
  outro       64–75                   ×0.23                8-bar master fade
```

Boundaries snap to **4-bar phrases**, so a change always lands on a phrase line. The kick and bass are **anchored**: the director will thin hats and stabs, never the floor. Every move is logged (`bar 32 · drop · energy 0.46→0.46 (target 0.45) · stage tunnel→bulbs / ember`), printed by the CLI and shown in a feed in the browser. Deterministic for a given `--seed`.

### Transitions

A transition is a prepared gesture, not a jump. Three parts, in order:

1. **Prepare, a lead time ahead** (2–8 bars depending on the section). Every difference between where the patch is and where it will land becomes a ramp over the lead: gains glide, filters sweep geometrically (Hz are perceived logarithmically), reverb and delay sends open.
2. **The device.** Drops get a riser (every melodic filter climbs), a fill on the hats, and **one beat of silence on everything** before the downbeat — then back in hard on a 16th. A drop is an impact, not a swell. Breakdowns fade the kick out across the whole lead instead of cutting it at the boundary.
3. **Land on the boundary.** The patch swaps at the bar line, but every track keeps its place in the bar and its position in its own pattern, so nothing flams and the melody never restarts mid-phrase.

Gains are applied per 64-sample block on the mix bus — from the patch, or from a live ramp when one is active — so a fade stays continuous even on a pad already sounding. Measured on a rendered two-minute set: the gap beat sits at 0.001 RMS against 0.24 just after the drop (100×+ contrast), and every other boundary stays inside `|post/pre|` 0.75–1.11. Two renders of the same seed are byte-identical.

**2. LLM front end** — `algorust ask "…"`, or the prompt box in the browser.

Click the **⚙ gear** in the editor to set the provider: API key, base URL and model. It writes only what you type to `~/.config/algorust/settings.json` (override the location with `$ALGORUST_CONFIG`), mode `0600`, and the key is never echoed back — the browser only ever sees `sk-…4f2a`. **TEST KEY** does a one-line round trip so you find out immediately if a key is wrong; **CLEAR KEY** removes it.

Precedence: the settings file wins, then `PULSE_API_KEY` / `DEEPSEEK_API_KEY` / `OPENAI_API_KEY`, then `PULSE_API_BASE` and `PULSE_MODEL` if you'd rather use env vars. Defaults are DeepSeek (`https://api.deepseek.com/v1`, `deepseek-chat`). The model gets the full grammar plus a known-good example, its output is compiled, and any errors are sent back for up to 3 repair rounds. Without a key it falls back to a deterministic offline composer so the feature never dead-ends.

Only enter a key while the server is bound to `127.0.0.1` — the editor speaks plain HTTP, so with `--host 0.0.0.0` anything on the network can read what you type.

---

## CLI

```
algorust check  <file.pls>            compile and print the patch structure + energy
algorust render <file.pls> [opts]     offline audio → WAV
algorust play   <file.pls>            live playback, hot-reload on save
algorust auto   <file.pls> [opts]     agent directs a set (live, or --out for WAV)
algorust serve  <file.pls> [opts]     editor + visuals in the browser
algorust ask    "<prompt>" [opts]     agent writes a patch from words
algorust set    <file.set> [opts]     render a whole set, crossfaded
algorust demo   [acid|breaks|hypnotic|rave|firestarter|breathe]

  -o, --out <path>     output WAV (or a directory for `set`)   [algorust.wav]
  -s, --seconds <n>    render length         [16]
  -m, --minutes <n>    length in minutes
      --tail <n>       extra reverb tail     [1.5]
      --sr <n>         sample rate           [48000]
      --seed <n>       override patch seed
      --report         print the section/loudness table
      --lufs <n>       normalise to an integrated loudness target
      --stems <dir>    also write one WAV per track plus master.wav
  -p, --port <n>       server port           [8080]
      --host <ip>      bind address          [127.0.0.1]
      --osc <n>        listen for OSC on a UDP port
      --no-audio       serve visuals only (internal clock)
      --play           play an `ask` result immediately
```

A `.set` file is one patch per line with a bar count, and an optional crossfade:

```
xfade 4
examples/firestarter.pls 96
examples/breathe.pls 96
```

```
algorust render examples/breathe.pls --report --lufs -9 --stems out/breathe -o out.wav
```

That prints a section table (RMS, low/mid/high, crest, deltas and a short verdict list), normalises to −9 LUFS through the limiter, and writes 13 stems plus the mix.

**CUE** compiles the editor's code but applies it on the next bar line instead of immediately — the difference between a change and a mistake in front of a room. **SAVE**/**LOAD** keep named scene snapshots of the source, also applied on the bar line. OSC is live while `serve` runs:

```
/track/hat/cutoff 4200      /track/bass/gain 0.7      /master/gain 0.9      /hush
```

In the browser panel: `⌘↵` / `Ctrl+↵` run, `Tab` indents, `live` checkbox re-evals as you type, **HUSH** is a panic button (silence now; `RUN` brings it back), **⚙** opens the agent settings, **REC** records the canvas to `.webm` (import the matching WAV to mux audio), **FULL** goes fullscreen, backtick hides the panel.

---

## Learning it

```
algorust tutorial            # start or resume; files land in ./tutorial
algorust tutorial --list
algorust tutorial --check 3  # grade tutorial/lesson-03.pls without the prompts
```

Ten lessons, one file each: a kick, hats and swing, a bass line in a key, shaping a tone, euclid and chance, sidechain, automation, arrangement, visuals, and finally the master chain. Each lesson opens with the idea, gives you a starter patch that does **not** yet satisfy it, and waits while you edit the file in your own editor. Press Enter and a checker reads the *compiled patch* — not the text — and tells you what is missing: "the kick hits 2 time(s). Four-on-the-floor means one hit per beat". `h` gives a hint, `r` renders eight bars so you can hear the step, `q` saves your place.

The same lessons run **inside the app**: press **LEARN** and a lesson pane docks above the editor, with the canvas still live behind it. Opening a lesson loads its starter and plays it, so you hear the thing you are about to change.

From there it is live and it is interactive:

- **The lesson is a checklist, not a paragraph.** Every lesson is two to six requirements ("the kick hits four times per bar", "swing above 0.5"), each shown with what your patch actually measures — "it hits 2 time(s) in 16 steps". They tick one by one as you type.
- **The line you need to change is selected for you**, so typing replaces the right thing instead of hunting for it.

- **The check runs as you type.** There is no CHECK button: every edit is graded after a 420 ms pause, and the status line goes red with the reason or green with "✓ this one is yours".
- **Progress is real.** Passing a lesson marks it done immediately (persisted to `~/.config/algorust/tutorial.json`), the dot rail ticks, and a reload resumes at the first unfinished lesson.
- **The dots are a map.** Click any lesson to jump; ✓ marks what you have passed; `reset` clears it.
- **HINT and STARTER** are there when you are stuck, and `←`/`→` move through the course.

Because the pane sits over the running rig, lesson 9 (routing `flash <- kick.hit` into the shader) is something you watch respond while you type.

### Help while you type

The editor assists whether or not the tutorial is open:

- **Autocomplete.** Type two letters of any keyword and the list appears beside the caret — keys, values, sounds, shader names, scale names. `↑`/`↓` choose, `Tab` or `Enter` accepts, `Esc` dismisses. It never fires inside a string, so it will not fight you in `seq "..."`.
- **Key chips.** Under the editor, the keys that make sense in the block your caret is in: top level, `track`, `stage`, `automate`, `arrange`. Click one and it is inserted, so you do not have to remember that the filter is `cutoff` and the pump is `duck`.
- **Error marks.** A red bar appears in the gutter of every line that fails to parse or compile, with the message on hover, and the status bar shows the same text.

- **The reference, beside the editor.** Press **REF** (or `F1`) and the language opens on the right: eleven sections, eighty-odd rows, each one clickable. Type `cuto` in the box and you get `cutoff` in both places it appears — the filter and the automation sweep — and clicking the row drops `cutoff 1200` at your caret, indented to match. On a narrow window it docks to the bottom instead of covering the code.

All of it is in `assets/index.html`: no build step, no dependency, no completion server.

## The room

`algorust serve --host 0.0.0.0` (on a network you trust) and tell the audience to open `http://<your-ip>:8080/crowd`. That page is one giant button: every tap and every phone shake becomes a measurement, and the patch can hear it.

```
stage {
  shader tunnel
  flash <- crowd * 0.9          # the room drives the strobe
  glow  <- 0.3 + crowd * 0.7    # and the bloom
  zoom  <- 1 + crowd.energy * 0.5
}
```

`crowd` is 0..1 energy (taps per second, normalised), `crowd.chill` is its inverse stretched over time, `crowd.energy` is the long form. One device cannot flood it — taps are rate-limited per device and the window decays in three seconds, so the value falls when the room stops. The editor shows `crowd` and how many phones are connected.

## The critic

It watches the set and speaks when it stops moving: if the patch has been identical for sixteen bars *and* it has not spoken for sixteen, it says so, timestamped, in the terminal and across the editor.

```
critic · bar 24 · sixteen bars of the same thing. that is not a breakdown, that is a nap.
```

**CRITIC** shows what it last said; **FILL** takes the suggestion — it writes a `fill` track (`euclid(7, 16)` on a rim, velocity accents, `chance 0.65`), names it in the section the set is currently in so the arrangement does not gate it out, and cues it. The edit is real code in the editor, so you can rewrite it.

## The WebGL pipeline

The rig renders with WebGL2 when available and falls back to WebGL1. Each frame is a multi-pass FBO chain, not a single draw:

1. **Base layer** — the selected built-in shader or the agent's custom shader.
2. **Secondary layer** — `layer <shader>` renders another built-in shader additively (`layer_mix 0–1`).
3. **Custom overlay** — `overlay 0–1` adds the saved custom shader on top of a built-in base.
4. **Feedback trails** — ping-pong FBOs blend the previous frame with a warp/drift (`trails 0–0.97`).
5. **Bloom** — half-resolution bright-pass + separable Gaussian blur, composited with `bloom`.
6. **GPGPU particles** — a 64×64 float texture state (WebGL2 `EXT_color_buffer_float`) simulates 4096 particles advected by curl noise and kicked by audio, drawn as additive points; `particles` sets opacity.
7. **Composite** — radial chromatic aberration (`aberration`), horizontal glitch slices (`glitch`, kick-reactive), CRT scanlines (`scan`), optional layer/overlay/particle addition, grain.

Inputs feed the uniforms live:

- **Pointer / touch** moves a smoothed `u_mouse` used for parallax in the shaders.
- **Web MIDI** (the MIDI button): CC1 zoom, CC2 hue, CC3 bloom, CC4 trails, CC5 warp, notes flash.
- **OSC** via `--osc 9000`: `/stage/<param> <value>` sets any numeric stage uniform persistently (e.g. `/stage/bloom 1.4`), alongside the existing `/track/...` and `/master/...` controls.
- **Crowd** energy pushes bloom and zoom directly (`crowd` from the audience page).
- **Audio texture** — the engine runs 32 log-spaced Goertzel bands plus a 32-sample waveform every 1024 samples and streams them over SSE. The browser builds a 32×64 texture: row 0 is the waveform, rows 1–63 are spectrum history. All shaders (including agent-written ones) get `band(x)`, `wave(x)` and `history(x,y)` helpers instead of only the six `u_a` floats.

The `v` key cycles the internal resolution cap (`dprCap`: 2 → 1.5 → 1 → 0.67, persisted in localStorage). Rendering pauses while the tab is hidden. `preserveDrawingBuffer` is off normally and only enabled while REC is active (starting REC re-creates the canvas/context with the buffer preserved, then returning to the fast path when recording stops).

## What the shaders are

Fourteen fragment shaders, all driven by the same uniforms, so a patch can change visual language without touching any code (the `bars` mode now reads the real 32-band spectrum, and `rings`/`plasma`/`glitch` use the waveform/history):

```
tunnel     the classic: lines rushing down a rotating well
bars       a spectrum that is not a spectrum — cell heights react to the mix
grid       perspective floor, waves running along it
rings      ripples from the centre, kicked by every hit
plasma     four sine fields folded together
warp       starfield streaking past you
bulbs      cells that breathe, sized by the bass
fractal    a Julia set, smooth-iteration coloured, colour-cycling at the boundary
voronoi    the cracks between cells, glowing where they meet
march      raymarched metaballs with a rim light and a specular hit
kaleido    a mirrored mandala of noise, wedges set by `size`
terrain    a horizon, a sun and a grid floor running to it
glitch     a broken monitor: scanlines, block tears, RGB smear on the kick
none       black (for when the lights should be the only thing)
```

Adding one is a branch in the fragment shader plus a name in `stage.rs`; both lists are checked against each other by a test.

## The shader agent

Press **SHADER**, describe what you want, and it writes the GLSL.

```
a wormhole of light that breathes with the bass
molten voronoi cells that shatter on hits
rings that pulse with the kick, cold blue
```

It does not write a whole shader. It writes one function:

```glsl
vec2 shade(vec2 p, float t)   // x = luminance, y = colour offset
```

…and the server wraps it in the fixed prologue (uniforms, `hash`, `vnoise`, `fbm`, `pal`, plus `band(x)`, `wave(x)`, `history(x,y)` from the audio texture and `u_mouse`/`u_crowd`), the shared **helper library**, and the epilogue (palette, saturation, flash, vignette, grain). That is what makes the feature safe and useful at once: the palette and look controls keep working, a bad draft cannot take the renderer down, and every generated shader is reactive by construction because the audio arrives as `u_a[0]` (kick), `u_a[1]` (bass) and `u_a[5]` (master), and the live spectrum is available through the helper functions. The same shader can also be layered over a built-in base with `overlay 0.3`.

### Shader helper library

Writing a shader is shorter because the boilerplate is already defined for both custom/agent shaders and the built-in modes:

```
audio     kick() bass() hat() snare() master() hitLevel() crowdLevel()
          band(x)  wave(x)  history(x, y)
space     rot2(p,a)  toPolar(p)  fromPolar(r,a)  foldAngle(p,n)  mirrorX(p)
fields    ringPulse(r,freq,speed)  gridLines(p,scale,width)  pulse(hz)  warpFbm(p,t,amount)
shapes    sdCircle(p,r)  sdBox(p,b)  sdSegment(p,a,b)
          fillShape(d,soft)  stroke(d,width)  glowFalloff(d,k)
look      hash(p)  vnoise(p)  fbm(p)  pal(hue)  TAU
```

Compose in layers: a field (`ringPulse` / `warpFbm` / `gridLines`), a shape (`sdCircle` / `fillShape` / `stroke`) and a glow (`glowFalloff`). The SHADER panel also has one-click snippet chips (insert a ring field, spectrum sample, SDF glow, warp noise, kaleidoscope, grid, hit+crowd pulse) and a collapsible helper reference. A test keeps the editor copy and `shaderbot::LIBRARY` in sync.

### Visual director: ideas for what to add next

Press **IDEAS** (or **SUGGEST** inside the SHADER panel). `POST /shader/suggest` sends the current stage (shader, palette, layer, post-FX values) and saved custom shader to the configured model, asks for 3–4 concrete next looks as JSON, validates the stage lines against the allowed stage keys, and returns:

- `kind: "stage"` cards with lines like `bloom 0.9` or `layer voronoi\nlayer_mix 0.2` — **APPLY TO STAGE** edits the stage block (replacing matching keys or appending) and RUNs the patch.
- `kind: "shader"` cards with a prompt — **WRITE THIS SHADER** fills the prompt and asks the shader agent; then USE IN THIS PATCH layers it over the built-in base.

With no key (or a broken reply) a deterministic visual director looks at the current values and suggests the highest-impact missing things (additive layer, bloom, trails, particles, aberration, glitch, overlay, or a new helper-based shader prompt). The status/origin line always says whether the model or the offline director answered.

The loop is closed:

1. The model's reply is extracted from whatever prose or fences it came in, then **validated** — it must define `vec2 shade`, must not contain `void main`, `gl_FragColor`, `#version`, `uniform`, `texture2D` or `discard`, its braces must balance, and it must read the audio (`u_a[...]`, `kick()`, `bass()`, `hitLevel()`, `band(...)` and friends; a shader that ignores the music has failed the brief).
2. The browser compiles it. If the driver says no, the error goes back to the server and the **next** request includes it as "your previous attempt failed: …", so the agent fixes rather than re-guesses.
3. **USE IN THIS PATCH** writes `shader custom` into your `stage` block and runs it. **SAVE EDITS** takes your hand-written changes to the same function.

With no API key, or when the model keeps breaking the contract, a deterministic composer answers instead: it picks a structure from the words you used (rings, starfield, grid, cells, smoke, bars, or a breathing blob), parameterised by a hash of the sentence, so "write me one" gives something different each time and the same sentence gives the same shader. The status line always says which one answered — `model (deepseek-chat)` or `composer (no API key…)` — because you should know whether a machine or a template drew the picture.

The shader lives in `~/.config/algorust/shader-custom.glsl`.

## Simple mode: a ComfyUI-style node board

Press **SIMPLE** in the toolbar for a low-code, drag & drop editor over the live visuals. The board is a node graph that compiles back into ordinary Pulse source — switch back with **CODE** to see exactly what it wrote.

- **Nodes** — add Kick, Snare, Hat, Clap, Bass, Lead, Pad or Arp from the **+ node** strip. **Master** (bpm, master gain, scale, root, swing, glue) and **Visual stage** (shader, palette, bloom, trails, particles, layer, look/post) are always present and can be moved like any node.
- **Cables** — drag from any port dot to another:
  - track **audio out → master mix** makes the track play; unplug it to silence the track without deleting it.
  - track **level (amp)** or **hit → stage flash / zoom / hue / glow / warp / bloom** creates the matching `<-` visual route; each connected row gets an amount slider, and the route is only emitted while that track still feeds the mixer (a disconnected source shows `(off)`).
  - click a cable to remove it. Dragging from an input to an output works too.
- **Editing** — drag a header to move a node; drag empty space to pan; wheel to zoom; the view fits on open and on template load. Each track has a 16-step pattern grid (click cells), gain/pan and expandable shape + FX controls; synths add osc, notes, length, chord, cutoff/res/fenv and ADSR; rename in the header (sanitised and kept unique).
- **Applying** — **RUN** compiles and applies immediately; with **auto** checked, edits debounce for ~420 ms and apply themselves. **CLEAR** removes all tracks (Master and Stage stay). The graph is persisted in localStorage.
- **Templates** — `starter`, `house`, `dnb`, `ambient` load complete track + stage + cable graphs.
- Simple mode is a separate sketch: RUN replaces the editor contents (the code tab shows the generated patch), and the file on disk is untouched until you save it.

## The strobe governor

A patch cannot flash the room faster than three times a second. Whatever `flash` asks for, the value is measured over a one-second window and dimmed to `0.35` when the rate exceeds the limit, and the editor shows `strobe limit` when that happens. `--max-flash-hz n` changes the limit; `--epilepsy-ok` lifts it entirely. The tests cover both directions.

The checkers are unit-tested in both directions: every starter must fail its own lesson, and every lesson must accept a known-good solution. That keeps the course from drifting away from the language as features are added.

## Mixing, mastering, and proving it

The master chain is no longer just a fader and a tanh. In order: summed voices → equal-power pan → sends → delay/reverb buses → `× 0.55 × master` → two shelves (`eq_low`, `eq_high`, in dB) → DC blocker → glue compressor (`glue`, 2:1, 8 ms / 150 ms, stereo-linked) → 5 ms lookahead limiter at `ceiling` → hard clamp as the last resort. Peaks are held by the limiter instead of being squashed by `tanh`, which is what makes the output safe to hand to anyone.

`--report` measures what came out: per section RMS, low/mid/high bands, crest factor, the delta from the previous section, integrated loudness (BS.1770-4 K-weighting, 400 ms blocks with absolute and relative gating) and a peak that is a 4× oversampled estimate. It also says what it thinks: the loudest and quietest sections, how many boundaries move less than 0.5 dB ("that reads as one long section"), whether the limiter is working every bar, and whether the loudness is club-ready. On Breathe it caught exactly the thing I could feel but not prove — the verse, lift and chorus were all within 0.3 dB of each other.

`--lufs -9` scales to the target, re-limits so the ceiling still holds, measures again and corrects once: it lands within 0.1 LU of the target. `--stems` renders every track in one pass, streaming each to its own WAV, so a 13-track song costs one render, not thirteen.

### Making the mix move: `automate`

```pulse
automate {
  bars "0-16  kick cutoff 160 -> 2400"      # the intro opens up
  bars "0-16  master gain 0.55 -> 0.9"      # and comes up with it
  bars "48-64 master gain 0.9 -> 0.96"      # a chorus lift
}
```

Every `automate` line becomes an absolute, beat-timed ramp, so it survives hot-swaps and loops exactly with the song. This replaces the trick of duplicating a track to get a filtered copy: Breathe used to carry `kick_lp` and `bass_lp`, and now carries one kick and one bass with automation.

### Convolution reverb and two reverb buses

`ir "samples/iron/plate_ir.wav"` (top level) loads a convolution reverb impulse
response (stereo WAVs keep independent left/right channels; a mono IR gets a
3 ms stereo offset). The IR is resampled to the engine rate, energy-normalised,
split into 1024-sample partitions and run as partitioned FFT convolution.
The algorithmic reverb stays available: send a track with `reverb 0.3` to the
algorithmic bus, `conv 0.4` to the convolution bus, or both at once. `delay_sync
0.75` sets the delay bus in beats (dotted 8th) instead of the built-in time.

### Groove, samples, expression

- `swing 0.56` per track overrides the global swing; `vel "1 .6 1 .8"` sets per-step velocity.
- `duck 0.5` ducks a track under every kick (90 ms release), so the bass pumps instead of colliding.
- `glide 0.08` is portamento in seconds, from the last note this track played.
- `sample "samples/break.wav"` plays a 16-bit WAV (mono or stereo, downmixed) instead of synthesising, with `loop 1` to loop it and `pitch`/`notes` to transpose. Paths resolve from where you run the binary.
- Samples can be stereo (both channels are played independently through the voice filter/envelope) or mono. Sample voices are shaped like synths: `cutoff`/`res`/`fenv`, ADSR, `len` (gate), `velocity`, `drive`, `crush` and `chorus` all apply to them. `loop 1` loops inside the selected slice, and an explicit `len` gates a one-shot.
- Repeat `sample` lines to build a round-robin bank; hits cycle through the files. `slice N` divides the sample into N equal slices, `slices "0 2 1 3"` picks a slice per step, and `offset 0.25  span 0.5` plays a fractional region.
- `stretch 1.25` time-stretches with WSOLA (pitch preserved); `tempo 136.9` stretches a sample from its source BPM to the patch tempo without pitch shift; `autoslice 1` detects transients and slices on them.
- `conv 0.4` sends a track to the convolution reverb (`ir`), separate from the algorithmic `reverb` send. `comp 0.35`, `eq_low 1.2` and `eq_high 1.5` run a per-track compressor and shelves on the mix bus.
- `lfo_shape` chooses sine, tri, saw, square or random sample-and-hold for the pitch/filter LFO; `automate` also accepts `drive`, `glide`, `pitch`, `lfo`, `lfo_depth`, `lfo_cut`, `crush`, `chorus` and `conv`.
- `pump 1` makes any track re-arm the sidechain envelope like a kick — use it on a sampled kick so `duck` still pumps.
- `crush 0.4` is a bitcrush (lower rate + bit depth), `chorus 0.5` is a per-voice chorus, and `osc vox` is a formant/vocal oscillator (three parallel vowels; `cutoff` shifts them).
- `step` takes any note value, so `step 1/32` and triplets (`step 1/12`, `step 1/24`) work without extra syntax.

## Architecture

```
src/lexer.rs    tokens, line tracking
src/parser.rs   recursive-descent parser + diagnostics renderer
src/patch.rs    AST → patch: patterns, scales, presets, parameter validation
src/signal.rs   evaluates `voice.field` expressions against live meters
src/stage.rs    stage block → per-frame shader uniforms
src/dsp.rs      oscillators (PolyBLEP), ADSR, TPT SVF, delay, reverb, RNG
src/engine.rs   sequencer + mixer, lock-free meters, hot-swap
src/live.rs     cpal output stream, or a virtual clock when there's no device
src/server.rs   HTTP + SSE server, embedded editor
src/agent.rs    director + LLM bridge (curl, no TLS dependency)
src/json.rs     tiny JSON reader/writer
assets/index.html  the whole front-end, embedded via include_str!
```

Design notes:

- **The audio thread never allocates or locks.** Patch swaps land in a `Mutex<Option<Patch>>` that the callback only `try_lock`s; meters are `AtomicU32` bits. Voices are pre-allocated and stolen least-loudly when the pool is full.
- **Hot swap keeps musical time.** New patches are adopted on the next step boundary of each track, with `last_deg` carried over so a melody doesn't jump keys.
- **Determinism.** `seed` feeds the per-voice RNG (chance, humanize, phases) and the director, so `render --seed 42` is byte-identical every run — tests assert this.
- **One expression engine, two environments.** Constants are evaluated at compile time; signals at 60 fps. `stage` is the only place a `<-` is legal, which catches "signal in a track" at compile time.

---

## Tests

```bash
cargo test          # unit + e2e: language, DSP, samples, convolution, mix, HTTP, settings, tempo grid
cargo build --release
```

What's actually verified:

- every bundled patch compiles; broken patches report line numbers
- renders are non-silent, non-clipping, NaN-free, and identical across runs
- the sequencer lands kicks on the beat grid at 120 bpm within 1 %
- DSP is stable at max resonance, delay/reverb stay bounded
- hot swap keeps audio flowing and adopts the new tempo
- the HTTP server serves the editor, evals over `/eval` (including error JSON), runs `/agent` without a key, and streams ≥3 SSE frames
- agent settings round-trip over HTTP: saved to a `0600` file, masked in every response and in the state stream, cleared on request, bad base URLs rejected
- the offline director walks intro → build → drop → breakdown → drop II → outro

---

## Limits (honest list)

- No recording input: you can play samples, but not sample the room.
- Visuals need WebGL; the offline path renders audio only. The visual pipeline has base + secondary + overlay layers, FBO bloom, feedback trails and GPGPU particles; particles need WebGL2 with float render targets (the rest falls back to WebGL1).
- `serve` binds plain HTTP; `--host 0.0.0.0` on a café network is your call, there's no auth.
- Web MIDI input is wired in the browser (CCs + notes); MIDI clock in/out and Ableton Link are not wired yet.
- No time signatures besides 4/4, and no triplets.
- Samples are 16-bit PCM only. Slicing is either equal-width (`slice N` + `slices`) or transient-detected (`autoslice 1`); `stretch`/`tempo` use WSOLA (time-domain, good for rhythmic material, not phase-vocoder perfect on exposed sustained tones). `loop 1` loops inside the current slice. Effects are per-voice (drive, crush, chorus) plus per-track shelves/compressor; reverb is algorithmic and/or partitioned-FFT convolution (IR up to 4 s).
- The agent can write a song but cannot *master* one: it has no access to the report.

## Ideas that would fit next

MIDI clock in/out and Ableton Link (everything already runs off a beat clock), key-mapped sample zones, phase-vocoder time-stretching, richer custom shader layers with per-layer blend modes, network jams (several `algorust` instances sharing a patch), DMX/Art-Net for real lights, and giving the report back to the agent so it can iterate on a mix instead of a patch.
