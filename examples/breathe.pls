# breathe — a study of the Prodigy's 1997 single, built from scratch.
#
# What makes the record: a heavy half-time break, a sub-bass riff that walks
# down the scale, a filtered chord stab with a wah on it, and the breathing
# texture that opens the track — plus a chorus that simply adds everything.
#
# The riff is an original figure in the same key and rhythm family, not a
# transcription of the (copyrighted) sample. No vocals.

title "breathe (study)"
bpm 132
seed 1997
swing 0.54
master 0.82
glue 0.3             # gentle glue on the master
ceiling 0.95
scale minor
root 46.25            # F#1

inst sub {
  osc sine
  cutoff 120
  attack 0.004
  decay 0.3
  sustain 0.9
  release 0.12
  len 1/8
}

inst bass {
  osc square
  cutoff 900
  res 0.4
  drive 0.35
  attack 0.003
  decay 0.16
  sustain 0.5
  release 0.1
  len 1/8
}

inst stab {
  osc supersaw
  unison 3
  detune 0.18
  cutoff 1600
  res 0.55
  lfo 3.8              # the wah that makes the chord breathe
  lfo_cut 1.2
  drive 0.6
  attack 0.004
  decay 0.22
  sustain 0.1
  release 0.18
  len 1/8
}

inst breath {
  osc noise
  cutoff 800
  res 0.35
  attack 1.4           # a slow inhale, then a long tail
  decay 1.0
  sustain 0.25
  release 2.4
  gain 0.5
  len 1/1
}

# --- the break --------------------------------------------------------------

track kick {
  seq "x.....x...x....."
  step 1/16
  sound kick
  pitch 2
  gain 1.15
  humanize 3
}

track snare {
  seq "....x.......x..."
  step 1/16
  sound snare
  pitch 0
  gain 0.8
  reverb 0.3
  humanize 4
}

track hat {
  seq "x.x.x.x.x.x.x.x."
  step 1/16
  sound hat
  pitch 1
  gain 0.16
  pan 0.2
  humanize 7
}

track shaker {
  seq "..x...x...x...x."
  step 1/16
  sound rim
  pitch 6
  gain 0.09
  pan -0.4
  humanize 8
}

# --- the hook ---------------------------------------------------------------

track sub {
  inst sub
  seq   "x..x..x..x..x.x."
  notes "0 . . 5 . . 3 . . 2 . . 0 . 5 ."
  step 1/16
  gain 0.6
}

track bass {
  inst bass
  seq   "x..x..x..x..x.x."
  notes "0 . . 5 . . 3 . . 2 . . 0 . 5 ."
  step 1/16
  gain 0.45
  duck 0.3             # the low end pumps under the kick
}

track riff {
  inst stab
  seq   "..x.....x...x..."
  notes ". . 0 . . . . . 3 . . . 0 . . ."
  step 1/16
  chord pow
  gain 0.55
  pan -0.15
}

track stab {
  inst stab
  seq   "....x.......x..."
  notes ". . . . 7 . . . . . . . 7 . . ."
  step 1/16
  chord pow
  cutoff 2600
  gain 0.3
  pan 0.3
}

track pad {
  osc supersaw
  unison 4
  detune 0.22
  cutoff 1100
  res 0.3
  attack 0.06
  decay 0.5
  sustain 0.8
  release 0.6
  seq "x......."
  step 1/2
  chord m7
  notes "0 3"
  len 1/1
  gain 0.34
}

track breath {
  inst breath
  seq "x......."
  step 1/1
  reverb 0.55
}

# A second riff layer an octave up: the chorus only.
track riff_hi {
  inst stab
  seq   "..x.....x...x..."
  notes ". . 0 . . . . . 3 . . . 0 . . ."
  step 1/16
  chord pow
  pitch 12
  cutoff 3400
  gain 0.2
  pan 0.35
}

# --- the song ---------------------------------------------------------------

arrange {
  bars "0-8    breath kick"                                     # filtered intro
  bars "8-16   breath kick hat"                                # the break seeps through
  bars "16-24  breath kick snare hat sub bass"                  # bass, still closed
  bars "24-40  kick snare hat shaker sub bass riff"               # verse
  bars "40-48  kick snare hat shaker sub bass riff stab"          # lift
  bars "48-64  kick snare hat shaker sub bass riff riff_hi stab pad breath"   # chorus
  bars "64-72  breath pad sub"                                     # breakdown: no drums
  bars "72-88  kick snare hat shaker sub bass riff riff_hi stab pad breath"   # final chorus
  bars "88-96  breath kick"                                     # outro, closing down
}

automate {
  bars "0-16  kick cutoff 160 -> 2400"      # the intro opens up
  bars "0-24  master gain 0.55 -> 0.9"      # and the level comes up with it
  bars "16-24 bass cutoff 220 -> 900"
  bars "48-64 master gain 0.9 -> 0.96"     # chorus: a small lift, nothing more
  bars "64-72 master gain 0.96 -> 0.72"    # the bottom falls out
  bars "72-88 master gain 0.72 -> 0.97"    # and comes back
}

stage {
  shader rings
  palette acid
  hue 0.33
  sat 0.85
  speed 0.8
  zoom 1.0
  flash <- snare.hit * 0.6
  glow 0.5
  grain 0.25
  spin 0.15
}
