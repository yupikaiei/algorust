# iron pendulum — Prodigy x Pendulum, rebuilt from the ground up.
#
# 174 bpm, F# minor, 104 bars (~2:23), one written song:
#   filtered intro -> build -> drop 1 -> half-time Prodigy break -> drop 2 ->
#   4-on-the-floor rave bridge -> filtered breakdown -> final drop ->
#   half-time coda -> filtered outro.
#
# Harmony is a 4-bar loop (F#m - D - A - E) carried by pad + third, sub + reese,
# and two contrasting hooks: a soaring 4-bar Pendulum lead + rhythmic formant-vox
# answer, against a distorted Prodigy riff, hoover stabs, siren and 4x4 rave.
# Drums layer synth bodies with CC0 one-shots and round-robin banks; the amen
# break runs under the drops, is tempo-stretched from 136.9 bpm and auto-sliced
# live; convolutional plate reverb, algorithmic reverb, vocal shouts, tom fills,
# reverse-cymbal swells and per-track EQ/comp finish the arrangement.

title "iron pendulum"
bpm 174
seed 174
swing 0.54
master 0.72
glue 0.35
ceiling 0.95
eq_low 1.3
eq_high 0.9
ir "samples/iron/plate_ir.wav"
delay_sync 0.75
scale minor
root 46.25

# --- instruments ------------------------------------------------------------

inst sub {
  osc sine
  cutoff 160
  drive 0.4
  attack 0.003
  decay 0.15
  sustain 0.85
  release 0.1
  len 1/8
}

inst reese {
  osc supersaw
  unison 4
  detune 0.2
  cutoff 750
  res 0.45
  fenv 1.5
  drive 1.1
  lfo 5.0
  lfo_cut 0.35
  attack 0.004
  decay 0.18
  sustain 0.5
  release 0.1
  len 1/8
}

inst pad {
  osc supersaw
  unison 5
  detune 0.2
  cutoff 2200
  res 0.25
  attack 0.4
  decay 0.8
  sustain 0.85
  release 1.2
  drive 0.2
  len 1/1
}

inst punk {
  osc saw
  unison 2
  detune 0.1
  cutoff 1100
  res 0.55
  fenv 2.4
  drive 2.2
  attack 0.003
  decay 0.08
  sustain 0.2
  release 0.06
  len 1/16
}

inst hoover {
  osc supersaw
  unison 5
  detune 0.22
  cutoff 2000
  res 0.3
  lfo 4.0
  lfo_cut 1.2
  drive 0.8
  attack 0.004
  decay 0.2
  sustain 0.0
  release 0.16
}

inst siren {
  osc square
  cutoff 5200
  res 0.35
  lfo 0.42
  lfo_depth 7
  attack 0.5
  decay 1.2
  sustain 0.8
  release 1.2
  gain 0.3
  len 1/1
}

# --- drums: synth body + sampled transient --------------------------------

track kick {
  seq "x......x..x....."
  seq "x...x...x...x..."
  seq "x.....x...x....."
  step 1/16
  sound kick
  gain 0.85
  humanize 2
  eq_low 1.2
  comp 0.35
}

track kick_smp {
  sample "samples/iron/bd_haus.wav"
  seq "x......x..x....."
  seq "x...x...x...x..."
  seq "x.....x...x....."
  step 1/16
  gain 0.6
  humanize 2
  pump 1
  comp 0.25
}

track snare {
  seq "....x.......x..."
  seq "........x......."
  step 1/16
  sound snare
  pitch 1
  gain 0.45
  humanize 3
  reverb 0.22
  eq_high 2
  comp 0.3
}

track snare_smp {
  sample "samples/iron/sn_dolf.wav"
  seq "....x.......x..."
  seq "........x......."
  step 1/16
  gain 0.56
  humanize 3
  comp 0.25
}

track ghost_smp {
  sample "samples/iron/elec_hi_snare.wav"
  seq "..x...x...x...x."
  vel "1 1 0.85 1 1 1 0.6 1 1 1 0.75 1 1 1 0.5 1"
  step 1/16
  gain 0.17
  pan 0.18
  humanize 6
  comp 0.2
}

track hat_smp {
  sample "samples/iron/drum_cymbal_closed.wav"
  sample "samples/iron/cymbal_pedal.wav"
  seq "xxxxxxxxxxxxxxxx"
  vel "1 .4 .7 .4 1 .4 .7 .4 1 .4 .7 .4 1 .4 .7 .5"
  step 1/16
  pitch 2
  gain 0.23
  pan 0.24
  humanize 4
  comp 0.15
}

track hat16_smp {
  sample "samples/iron/drum_cymbal_closed.wav"
  sample "samples/iron/cymbal_pedal.wav"
  seq "xxxxxxxxxxxxxxxx"
  chance 0.85
  step 1/16
  pitch 6
  gain 0.13
  pan -0.28
  humanize 5
}

track ohat_smp {
  sample "samples/iron/cymbal_open_short.wav"
  seq "..x...x...x...x."
  step 1/16
  gain 0.14
  pan -0.25
  reverb 0.15
}

track clap {
  seq "....x.......x..."
  step 1/16
  sound clap
  gain 0.22
  reverb 0.28
  humanize 4
  comp 0.2
  eq_high 1.5
}

track snap {
  sample "samples/iron/perc_snap2.wav"
  sample "samples/iron/perc_snap.wav"
  seq "....x.......x..."
  step 1/16
  gain 0.26
  pan 0.08
  reverb 0.25
  humanize 4
  comp 0.2
}

track crash_smp {
  sample "samples/iron/drum_cymbal_hard.wav"
  sample "samples/iron/cymbal_splash.wav"
  seq "x......."
  step 1/1
  gain 0.42
  reverb 0.25
  conv 0.2
}

track rim {
  seq "..............x."
  step 1/16
  sound rim
  pitch -7
  gain 0.3
  pan -0.2
  delay 0.45
  reverb 0.2
  conv 0.35
}

track swash {
  sample "samples/iron/perc_swash.wav"
  seq "..............x."
  step 1/16
  gain 0.13
  pan -0.22
}

track roll {
  sample "samples/iron/sn_dolf.wav"
  seq "x.x.x.x.x.x.x.x.xxxxxxxxxxxxxxxx"
  step 1/32
  pitch 4
  attack 0.001
  decay 0.03
  sustain 0.4
  release 0.02
  len 1/32
  gain 0.16
  pan 0.15
  reverb 0.25
  comp 0.25
}

# --- bass ----------------------------------------------------------------

track sub {
  inst sub
  seq   "x..x..x.x..x..x."
  notes "0 . . 0 . . 0 . 7 . . 0 . . 0 . 5 . . 5 . . 5 . 12 . . 5 . . 5 . 2 . . 2 . . 2 . 9 . . 2 . . 2 . 6 . . 6 . . 6 . 13 . . 6 . . 6 ."
  step 1/16
  gain 0.78
  eq_low 1.0
  comp 0.45
}

track reese {
  inst reese
  seq   "x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 4 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 9 . 5 . 2 . 2 . 2 . 2 . 2 . 2 . 6 . 2 . 6 . 6 . 6 . 6 . 6 . 6 . 10 . 6 ."
  step 1/16
  glide 0.05
  gain 0.52
  duck 0.45
  cutoff 800
  eq_high 1.5
  comp 0.35
}

# --- harmony + hooks -----------------------------------------------------

track pad {
  inst pad
  seq   "x"
  notes "7 12 9 13"
  step 1/1
  chord pow
  chorus 0.5
  gain 0.32
  reverb 0.2
  conv 0.55
  comp 0.25
  eq_high 1.5
}

track third {
  osc supersaw
  unison 2
  detune 0.1
  cutoff 1400
  res 0.2
  drive 0.15
  attack 0.4
  decay 0.8
  sustain 0.8
  release 1.2
  len 1/1
  seq   "x"
  notes "9 14 11 15"
  step 1/1
  chorus 0.3
  gain 0.18
  pan 0.28
  reverb 0.2
  conv 0.5
  comp 0.15
  eq_high 1.5
}

track arp {
  osc square
  cutoff 2600
  res 0.35
  attack 0.001
  decay 0.1
  sustain 0.0
  release 0.08
  len 1/16
  seq   "x.x.x.x.x.x.x.x."
  notes "21 . 23 . 25 . 28 . 25 . 23 . 21 . 23 . 26 . 28 . 30 . 28 . 26 . 28 . 30 . 28 . 23 . 25 . 27 . 30 . 27 . 25 . 23 . 25 . 27 . 29 . 31 . 29 . 27 . 29 . 31 . 29 ."
  step 1/16
  crush 0.25
  lfo 0.5
  lfo_cut 0.5
  lfo_shape tri
  gain 0.16
  pan 0.32
  delay 0.4
  reverb 0.2
  conv 0.25
  comp 0.2
  eq_high 1.0
}

track lead {
  osc supersaw
  unison 3
  detune 0.14
  cutoff 2600
  res 0.3
  fenv 1.2
  drive 0.5
  attack 0.003
  decay 0.2
  sustain 0.3
  release 0.14
  len 3/16
  seq   "x..x..x..x..x.x."
  notes "21 . . 23 . . 25 . . 28 . . 25 . 23 . 26 . . 28 . . 30 . . 28 . . 26 . 23 . 23 . . 25 . . 27 . . 30 . . 27 . 25 . 27 . . 29 . . 31 . . 29 . . 28 . 26 ."
  step 1/16
  humanize 3
  chance 0.98
  gain 0.34
  pan -0.16
  delay 0.35
  reverb 0.15
  conv 0.5
  comp 0.3
  eq_high 1.0
}

track vox {
  osc vox
  unison 3
  detune 0.1
  cutoff 1000
  res 0.55
  drive 0.5
  chorus 0.35
  attack 0.004
  decay 0.16
  sustain 0.25
  release 0.15
  len 1/8
  seq   "x..x..x..x..x..."
  notes "16 . . 18 . . 21 . . 18 . . 16 . . . 19 . . 21 . . 23 . . 21 . . 19 . . . 18 . . 20 . . 23 . . 20 . . 18 . . . 20 . . 22 . . 24 . . 22 . . 20 . . ."
  step 1/16
  humanize 2
  gain 0.24
  pan 0.22
  delay 0.3
  reverb 0.2
  conv 0.5
  comp 0.25
  eq_high 1.5
}

track punk {
  inst punk
  seq   "x.xx.x.xxx.x.xx.xxx..x.xx.x..xx."
  notes "0 . 0 3 . 2 . 0 4 3 . 2 . 0 2 . 5 7 8 . . 5 . 7 9 . 8 . . 7 5 . 2 . 2 5 . 4 . 2 6 5 . 4 . 2 4 . 6 8 9 . . 6 . 8 10 . 9 . . 8 6 ."
  vel   "1 . 0.8 0.68 . 0.68 . 0.68 1 0.68 . 0.68 . 0.68 0.8 . 1 0.68 0.8 . . 0.68 . 0.68 1 . 0.8 . . 0.68 0.8 ."
  step 1/16
  chord pow
  gain 0.32
  pan -0.12
  humanize 2
  duck 0.15
  comp 0.4
  eq_high 1.5
}

track stab {
  inst hoover
  seq   "x..."
  notes "0 . . . 5 . . . 2 . . . 6 . . ."
  step 1/4
  chord pow
  len 1/2
  gain 0.25
  reverb 0.2
  conv 0.2
  delay 0.15
  comp 0.25
  eq_high 1.0
}

track rave_stab {
  inst hoover
  seq   "xxxx"
  notes "0 0 0 0 5 5 5 5 2 2 2 2 6 6 6 6"
  step 1/4
  chord pow
  len 1/8
  gain 0.4
  duck 0.2
  reverb 0.15
  conv 0.2
  comp 0.3
  eq_high 1.0
}

track siren {
  inst siren
  seq "x"
  step 1/1
  notes "27"
  lfo_shape tri
  gain 0.3
  pan 0.15
  reverb 0.2
  conv 0.25
}

# --- breaks, impacts, texture -------------------------------------------

track amen {
  sample "samples/iron/amen_174.wav"
  seq "x"
  step 1/1
  cutoff 5500
  res 0.15
  gain 0.27
  duck 0.3
  conv 0.15
  comp 0.4
  eq_low 0.5
}

# Tempo-stretched (WSOLA from 136.9 bpm, pitch preserved) and auto-sliced on hits.
track chop {
  sample "samples/iron/amen_src.wav"
  tempo 136.9
  autoslice 1
  seq    "x.x..xx.x.x..xx."
  step 1/16
  cutoff 3200
  res 0.15
  attack 0.001
  decay 0.05
  sustain 0.35
  release 0.03
  len 1/16
  gain 0.36
  duck 0.25
  comp 0.35
}

track boom {
  sample "samples/iron/bd_boom.wav"
  seq "x"
  step 8/1
  gain 0.42
  conv 0.2
  comp 0.25
}

track hiss {
  sample "samples/iron/vinyl_hiss.wav"
  seq "x"
  step 8/1
  gain 1.4
}

track woosh {
  sample "samples/iron/ambi_dark_woosh.wav"
  seq "x"
  step 8/1
  gain 0.55
}

# CC0 vocal shouts: a round-robin bank on the last 16th of the bar.
track shout {
  sample "samples/iron/vocal_hey1.wav"
  sample "samples/iron/vocal_hey2.wav"
  sample "samples/iron/vocal_yeah1.wav"
  sample "samples/iron/vocal_yeah2.wav"
  sample "samples/iron/vocal_woo1.wav"
  seq "..............x."
  step 1/16
  attack 0.001
  decay 0.1
  sustain 0.6
  release 0.08
  len 1/4
  gain 0.45
  pan 0.05
  reverb 0.25
  conv 0.25
  comp 0.3
  eq_high 1.5
}

# Reverse-cymbal swell stretched by WSOLA; 2-bar grid lands it before bars 8 and 72.
track swell {
  sample "samples/iron/reverse_cymbal.wav"
  seq "x"
  step 2/1
  stretch 0.8
  gain 0.6
  pan -0.15
  reverb 0.2
  conv 0.3
}

# 8-bar tom fill: only the last bar of each 8-bar cycle plays the toms.
track fill {
  sample "samples/iron/drum_tom_mid_hard.wav"
  seq "................................................................................................................x.x.x.x.xxxxxxxx"
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . 0 . 2 . 4 . 2 . 5 4 7 5 9 7 5 2"
  step 1/16
  gain 0.32
  pan 0.25
  reverb 0.25
  comp 0.25
}

# --- the song: 104 bars @ 174 bpm (~2:23) --------------------------------

arrange {
  # intro — pad/arp/filtered break; last two bars add roll and swell
  bars "0-6    pad third arp hiss amen rim"
  bars "6-8    pad third arp hiss amen rim roll swell"
  # build — drums and bass arrive, filtered break opens
  bars "8-12   kick kick_smp snare snare_smp hat_smp ohat_smp sub reese pad third arp amen"
  bars "12-14  kick kick_smp snare snare_smp ghost_smp hat_smp ohat_smp clap snap sub reese pad third arp chop amen"
  bars "14-16  kick kick_smp snare snare_smp ghost_smp hat_smp ohat_smp clap snap sub reese pad third arp chop amen roll fill"
  # DROP 1 — Pendulum two-step, lead hook enters
  bars "16-24  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp sub reese pad third arp lead boom amen fill"
  # DROP 1b — Prodigy riff, hoover stabs, vox answer and vocal shout join
  bars "24-32  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp rim swash sub reese punk stab pad third arp lead vox chop amen shout fill"
  # half-time Prodigy break — siren, hoover, distorted riff, no hats
  bars "32-40  kick#2 kick_smp#2 snare#1 snare_smp#1 ghost_smp ohat_smp rim swash sub reese punk stab siren pad third vox fill"
  # DROP 2 — full stack, hook + pad
  bars "40-48  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp rim swash sub reese pad third arp lead vox boom amen fill"
  # DROP 2b — riff and chopped break pile on
  bars "48-56  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp rim swash sub reese punk stab pad third arp lead vox chop amen shout fill"
  # rave bridge — Prodigy 4-on-the-floor, hoover stabs, siren, no lead
  bars "56-64  kick#1 kick_smp#1 snare snare_smp ghost_smp hat16_smp ohat_smp clap snap crash_smp rim swash sub reese punk rave_stab siren pad third arp vox boom shout fill"
  # breakdown — pad, arp, vox, filtered break; last two bars roll + swell into drop
  bars "64-70  pad third arp vox amen hiss woosh rim"
  bars "70-72  pad third arp vox amen hiss woosh rim roll swell"
  # FINAL DROP — everything
  bars "72-80  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp rim swash sub reese punk stab pad third arp lead vox chop amen boom shout fill"
  bars "80-88  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp rim swash sub reese punk stab pad third arp lead vox chop amen shout fill"
  # half-time coda — big-beat stomp, siren and riff
  bars "88-96  kick#2 kick_smp#2 snare#1 snare_smp#1 ghost_smp ohat_smp rim swash sub reese punk stab siren pad third vox boom shout fill"
  # outro — filters close, no kick
  bars "96-104 pad third arp hiss amen rim"
}

automate {
  bars "0-8    pad cutoff 300 -> 2400"       # intro pad opens
  bars "0-8    pad conv 0 -> 0.45"
  bars "0-8    amen cutoff 180 -> 1800"      # filtered break creeps in
  bars "0-8    hiss gain 0.9 -> 1.6"
  bars "0-8    master gain 0.38 -> 0.53"
  bars "6-8    roll gain 0.15 -> 0.8"        # roll into the build
  bars "8-16   reese cutoff 260 -> 1500"      # bass filter opens
  bars "8-16   reese drive 1.1 -> 2.2"        # and opens with more grit
  bars "8-16   master gain 0.55 -> 0.66"
  bars "14-16  roll gain 0.18 -> 0.7"
  bars "16-24  master gain 0.69 -> 0.73"      # DROP 1
  bars "24-32  master gain 0.73 -> 0.75"      # riff + vox
  bars "32-40  reese cutoff 1600 -> 500"      # half-time break goes dark
  bars "32-40  punk drive 2.2 -> 4.5"         # push the break riff harder
  bars "32-40  master gain 0.67 -> 0.58"
  bars "40-48  reese cutoff 320 -> 1500"      # and opens for DROP 2
  bars "40-48  reese drive 2.2 -> 1.1"
  bars "40-48  punk drive 4.5 -> 2.2"
  bars "40-48  master gain 0.73 -> 0.77"
  bars "48-56  master gain 0.75 -> 0.79"
  bars "56-64  siren pitch 0 -> 5"            # siren climbs through the rave
  bars "56-64  master gain 0.76 -> 0.78"      # rave bridge
  bars "64-72  pad cutoff 300 -> 4500"        # breakdown opens
  bars "64-72  arp lfo_cut 0 -> 1.5"          # arp wobble in the breakdown
  bars "64-72  amen cutoff 250 -> 3800"
  bars "64-72  master gain 0.55 -> 0.64"
  bars "70-72  roll gain 0.15 -> 0.95"        # roll swells into the final drop
  bars "72-80  master gain 0.78 -> 0.81"      # final drop
  bars "80-88  master gain 0.79 -> 0.82"
  bars "88-96  reese cutoff 1500 -> 450"      # coda goes filtered
  bars "88-96  master gain 0.76 -> 0.65"
  bars "96-104 pad cutoff 2200 -> 300"        # outro closes
  bars "96-104 pad conv 0.45 -> 0.1"
  bars "96-104 amen cutoff 3000 -> 250"
  bars "96-104 master gain 0.60 -> 0.28"
}

stage {
  shader tunnel
  palette ultraviolet
  hue <- 0.56 + lead.amp * 0.3
  sat 0.9
  speed 1.3
  zoom <- 1.05 + kick.hit * 0.45
  warp <- 0.45 + reese.amp * 0.55
  glow <- 0.4 + stab.amp * 0.45
  flash <- snare.hit * 0.3
  grain 0.18
  spin <- sin(time * 0.2) * 0.4
  bloom <- 0.65 + crowd * 0.4
  trails 0.42
  glitch 0.14
  aberration 0.35
  scan 0.12
  particles 0.5
  layer rings
  layer_mix 0.16
}
