# firestarter — a study of the Prodigy's 1997 single, built from scratch.
#
# What makes the record: 141 bpm, a broken beat with a fat mid-range kick, a
# distorted wah riff, a slow drone bass gluing it together, sirens in the
# breakdowns, and a hard cut from intro to chorus.
#
# The riff here is an original figure in the same key and rhythm family, not a
# transcription — this is a study of the production, not the master recording.
# The key is contested (detectors say F# minor and B major); `root` is one line
# to change if you hear it elsewhere.

title "firestarter (study)"
bpm 141
seed 1997
swing 0.56
master 0.8
scale minor
root 46.25            # F#1

inst rig {
  osc saw
  unison 2
  detune 0.14
  cutoff 900
  res 0.55
  fenv 2.2
  drive 1.6            # the whole character: clipped, not clean
  attack 0.003
  decay 0.07
  sustain 0.15
  release 0.06
  len 1/16
}

inst drone {
  osc saw
  unison 3
  detune 0.18
  cutoff 260
  res 0.2
  attack 1.2           # fades in behind everything
  decay 0.4
  sustain 1.0
  release 0.8
  gain 0.5
  len 1/1
}

inst wah {
  osc saw
  unison 1
  cutoff 700
  res 0.7
  lfo 4.5              # the wah pedal, as a filter LFO
  lfo_cut 1.4
  drive 0.9
  attack 0.002
  decay 0.09
  sustain 0.2
  release 0.05
}

inst siren {
  osc square
  cutoff 5200
  res 0.35
  lfo 0.42             # slow pitch sweep, the air-raid sound
  lfo_depth 7
  attack 0.6
  decay 1.5
  sustain 0.8
  release 1.4
  gain 0.22
  len 1/1
}

# --- drums: a chopped break, not a grid -------------------------------------

track kick {
  seq "x..x..x.x..x...."
  step 1/16
  sound kick
  pitch 4             # more click and mid, less sub
  gain 1.2
  humanize 2
}

track snare {
  seq "....x..x....x..x"
  step 1/16
  sound snare
  pitch 3
  gain 0.62
  humanize 5
  reverb 0.18
}

track hat {
  seq "x.x.x.x.x.x.x.x."
  step 1/16
  sound hat
  pitch 2
  gain 0.22
  pan 0.25
  humanize 6
}

track crash {
  seq "x..............."
  step 1/1
  sound crash
  gain 0.5
  reverb 0.5
}

# --- the hook ---------------------------------------------------------------

track riff {
  inst rig
  seq   "xxx.xxx.xxx.xx.xxxx.xxx.xxx.xxxx"
  notes "0 0 0 . 0 0 2 . 3 0 2 . 0 0 . 5 0 0 0 . 0 0 2 . 5 0 3 . 2 0 0 0"
  step 1/16
  chord pow           # root + fifth: one note sounds like a wall
  gain 0.5
  pan -0.1
  humanize 2
}

track wah {
  inst wah
  seq   "xx..xx..xx..xx.."
  notes "0 0 . . 0 0 . . 3 3 . . 2 2 . ."
  step 1/16
  gain 0.22
  pan 0.35
  reverb 0.2
}

track bass {
  osc square
  cutoff 240
  res 0.35
  drive 0.4
  attack 0.004
  decay 0.14
  sustain 0.55
  release 0.1
  seq "x..x..x.x..x..x."
  step 1/16
  notes "0 . . 0 . . 0 . 3 . . 0 . . 5 ."
  len 1/8
  gain 0.9
}

track drone {
  inst drone
  seq "xxxx"
  step 1/1
  notes "0"
  gain 0.5
}

# The "hey!" — we have no samples, so it is a rim hit pushed through delay and
# reverb, landing on the last 16th of the bar.
track shout {
  seq "..............x."
  step 1/16
  sound rim
  pitch -7
  gain 0.45
  delay 0.5
  reverb 0.7
  pan -0.2
}

track siren {
  inst siren
  seq "x"
  step 1/1
  notes "27"           # ~660 Hz: a siren, not a sub
  gain 0.5
  pan 0.15
}

# Chorus-only layers, so the chorus lifts instead of just repeating the verse.
track stab {
  osc supersaw
  unison 3
  detune 0.2
  cutoff 1800
  res 0.3
  drive 0.5
  attack 0.002
  decay 0.2
  sustain 0.0
  release 0.12
  seq "x.......x......."
  step 1/4
  notes "0"
  len 1/8
  gain 0.9
}

# The big chorus backbeat: a gated snare on beat 3 that only the chorus gets.
track snr2 {
  seq "........x......."
  step 1/16
  sound snare
  pitch -2
  gain 0.5
  reverb 0.35
  pan 0.05
}

track hat16 {
  seq "xxxxxxxxxxxxxxxx"
  step 1/16
  sound hat
  pitch 4
  gain 0.3
  pan -0.3
  humanize 5
}

# --- the song ---------------------------------------------------------------

arrange {
  bars "0-8    drone kick"                                  # intro: filtered kick and drone
  bars "8-16   drone kick hat snare"                        # break lifts
  bars "16-24  drone kick hat snare bass riff"              # riff enters
  bars "24-40  drone kick hat snare bass riff shout"        # verse, full break
  bars "40-48  drone kick hat siren crash"                  # breakdown
  bars "48-64  drone kick hat hat16 snare snr2 bass riff wah shout crash stab"  # chorus
  bars "64-72  drone siren stab"                                 # twisted: siren only
  bars "72-88  drone kick hat hat16 snare snr2 bass riff wah shout crash stab"  # final chorus
  bars "88-96  drone kick"                                  # outro
}

automate {
  bars "48-64  master gain 0.82 -> 0.9"      # chorus lift
  bars "64-72  master gain 0.9 -> 0.62"      # the twisted section steps back
  bars "72-88  master gain 0.62 -> 0.95"     # and the last chorus is the loudest
  bars "88-96  master gain 0.95 -> 0.72"     # outro closes
}

stage {
  shader tunnel
  palette ember
  hue 0.06
  sat 0.9
  speed 1.2
  zoom 1.1
  flash <- kick.hit * 0.5
  warp 0.7
  glow 0.55
  grain 0.2
}
