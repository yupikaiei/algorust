# metal pendulum — metal x dubstep, Pendulum-style hybrid
#
# 174 bpm, F# minor, 104 bars (~2:23): hybrid metal / drum & bass / dubstep.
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

title "Synthetic Hell — Pendulum Mix"
bpm 174
seed 174
swing 0.54
master 0.33
glue 0.36
ceiling 0.95
eq_low -1.0
eq_high 4.5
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
  seq "x.......x......."
  step 1/16
  sound kick
  gain 0.76
  humanize 2
  eq_low 0.8
  comp 0.35
}

track kick_smp {
  sample "samples/iron/bd_haus.wav"
  seq "x......x..x....."
  seq "x...x...x...x..."
  seq "x.....x...x....."
  seq "x.......x......."
  step 1/16
  gain 0.48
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
  gain 0.58
  humanize 3
  reverb 0.22
  eq_high 4.0
  comp 0.3
}

track snare_smp {
  sample "samples/iron/sn_dolf.wav"
  seq "....x.......x..."
  seq "........x......."
  step 1/16
  gain 0.72
  humanize 3
  comp 0.25
  eq_high 3.0
}

track ghost_smp {
  sample "samples/iron/elec_hi_snare.wav"
  seq "..x...x...x...x."
  vel "1 1 0.85 1 1 1 0.6 1 1 1 0.75 1 1 1 0.5 1"
  step 1/16
  gain 0.24
  pan 0.18
  humanize 6
  comp 0.2
  eq_high 2.0
}

track hat_smp {
  sample "samples/iron/drum_cymbal_closed.wav"
  sample "samples/iron/cymbal_pedal.wav"
  seq "xxxxxxxxxxxxxxxx"
  vel "1 .4 .7 .4 1 .4 .7 .4 1 .4 .7 .4 1 .4 .7 .5"
  step 1/16
  pitch 2
  gain 0.30
  pan 0.24
  humanize 4
  comp 0.15
  eq_high 3.0
}

track hat16_smp {
  sample "samples/iron/drum_cymbal_closed.wav"
  sample "samples/iron/cymbal_pedal.wav"
  seq "xxxxxxxxxxxxxxxx"
  chance 0.85
  step 1/16
  pitch 6
  gain 0.18
  pan -0.28
  humanize 5
}

track ohat_smp {
  sample "samples/iron/cymbal_open_short.wav"
  seq "..x...x...x...x."
  step 1/16
  gain 0.22
  pan -0.25
  reverb 0.15
}

track clap {
  seq "....x.......x..."
  step 1/16
  sound clap
  gain 0.28
  reverb 0.28
  humanize 4
  comp 0.2
  eq_high 3.0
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
  gain 0.52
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
  gain 0.52
  eq_low 0.5
  comp 0.45
}

track reese {
  inst reese
  seq   "x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 4 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 9 . 5 . 2 . 2 . 2 . 2 . 2 . 2 . 6 . 2 . 6 . 6 . 6 . 6 . 6 . 6 . 10 . 6 ."
  step 1/16
  glide 0.05
  gain 0.40
  duck 0.45
  cutoff 800
  eq_high 3.0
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
  gain 0.28
  reverb 0.2
  conv 0.55
  comp 0.25
  eq_high 3.0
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
  gain 0.17
  pan 0.28
  reverb 0.2
  conv 0.5
  comp 0.15
  eq_high 3.0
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
  gain 0.15
  pan 0.32
  delay 0.4
  reverb 0.2
  conv 0.25
  comp 0.2
  eq_high 3.5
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
  gain 0.38
  pan -0.16
  delay 0.35
  reverb 0.15
  conv 0.5
  comp 0.3
  eq_high 3.5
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


# --- metal x dubstep additions -------------------------------------------
# Dubstep wobble bass: 174 bpm eighth-note growl with a tempo-locked filter LFO.
track wob {
  osc saw
  unison 2
  detune 0.12
  cutoff 480
  res 0.70
  fenv 1.2
  drive 2.5
  lfo 2.9
  lfo_cut 2.5
  lfo_shape tri
  attack 0.003
  decay 0.12
  sustain 0.68
  release 0.06
  len 1/8
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 7 . 0 . 7 . 0 . 7 . 0 . 7 . 5 . 12 . 5 . 12 . 5 . 12 . 5 . 12 . 2 . 9 . 2 . 9 . 2 . 9 . 2 . 9 . 6 . 13 . 6 . 13 . 6 . 13 . 6 . 13 ."
  step 1/16
  glide 0.05
  gain 0.42
  duck 0.42
  comp 0.4
  eq_low 1.5
  eq_high 3.5
  reverb 0.04
  conv 0.03
}

# Real picked bass, tuned to F# (sample E1 + pitch +2), doubling the synth low end.
track bass_smp {
  sample "samples/metal/bass_1.wav"
  pitch 2
  cutoff 4200
  res 0.1
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 6 . 6 . 6 . 6 . 6 . 6 . 6 . 6 ."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 2 . . . . . . . 2 . . . . . . . 6 . . . . . . . 6 . . . . . . ."
  step 1/16
  len 1/8
  attack 0.002
  decay 0.10
  sustain 0.42
  release 0.04
  gain 0.40
  drive 0.25
  comp 0.45
  eq_low 1.5
  eq_high 2.0
  duck 0.22
  conv 0.03
}

# Real double-tracked metal guitars (E2 samples pitched +2 to F#2), chord pow.
track gtr_l {
  sample "samples/metal/gtr_rhythm_1.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  pitch 2
  chord pow
  cutoff 6200
  res 0.1
  seq "x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx."
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "0 . 0 0 . 0 0 . 0 . 0 0 . 0 0 . 5 . 5 5 . 5 5 . 5 . 5 5 . 5 5 . 2 . 2 2 . 2 2 . 2 . 2 2 . 2 2 . 6 . 6 6 . 6 6 . 6 . 6 6 . 6 6 ."
  notes "0 . . . . . . . 0 . 0 . . . . . 5 . . . . . . . 5 . 5 . . . . . 2 . . . . . . . 2 . 2 . . . . . 6 . . . . . . . 6 . 6 . . . . ."
  step 1/16
  len 1/16
  attack 0.001
  decay 0.08
  sustain 0.12
  release 0.025
  gain 0.65
  pan -0.55
  drive 0.15
  comp 0.4
  eq_low 0.5
  eq_high 4.0
  duck 0.12
  conv 0.05
  reverb 0.04
}

track gtr_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  pitch 2
  chord pow
  cutoff 6200
  res 0.1
  seq "x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx."
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "0 . 0 0 . 0 0 . 0 . 0 0 . 0 0 . 5 . 5 5 . 5 5 . 5 . 5 5 . 5 5 . 2 . 2 2 . 2 2 . 2 . 2 2 . 2 2 . 6 . 6 6 . 6 6 . 6 . 6 6 . 6 6 ."
  notes "0 . . . . . . . 0 . 0 . . . . . 5 . . . . . . . 5 . 5 . . . . . 2 . . . . . . . 2 . 2 . . . . . 6 . . . . . . . 6 . 6 . . . . ."
  step 1/16
  len 1/16
  attack 0.001
  decay 0.08
  sustain 0.12
  release 0.025
  gain 0.65
  pan 0.55
  drive 0.15
  comp 0.4
  eq_low 0.5
  eq_high 4.0
  duck 0.12
  conv 0.05
  reverb 0.04
}

# Open power chords for the big drops, one chord per bar: F#m - D - A - E.
track gtr_power {
  sample "samples/metal/gtr_rhythm_1.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  sample "samples/metal/gtr_rhythm_3.wav"
  pitch 2
  chord pow
  cutoff 6500
  res 0.1
  seq "x...x...x...x...x...x...x...x...x...x...x...x...x...x...x...x..."
  notes "0 . . . 0 . . . 0 . . . 0 . . . 5 . . . 5 . . . 5 . . . 5 . . . 2 . . . 2 . . . 2 . . . 2 . . . 6 . . . 6 . . . 6 . . . 6 . . ."
  step 1/16
  len 1/4
  attack 0.002
  decay 0.22
  sustain 0.5
  release 0.14
  gain 0.55
  drive 0.15
  comp 0.35
  eq_low 0.5
  eq_high 4.0
  duck 0.06
  conv 0.08
  reverb 0.06
}

# Real recorded guitar lead for the bridge and the outro.
track gtr_lead {
  sample "samples/metal/gtr_lead_1.wav"
  sample "samples/metal/gtr_lead_2.wav"
  pitch 2
  cutoff 6500
  res 0.1
  seq "x.xxx.xxx.x.x.x.x.xxxxxxx.xxx..."
  notes "7 . 6 7 9 . 7 6 5 . 4 . 3 . 4 . 2 . 3 4 5 6 5 4 3 . 2 1 0 . . ."
  step 1/8
  len 1/4
  attack 0.001
  decay 0.25
  sustain 0.55
  release 0.12
  gain 0.85
  pan 0.08
  drive 0.12
  comp 0.35
  eq_high 3.5
  delay 0.3
  reverb 0.25
  conv 0.22
}
# Real death-metal vocal phrases: tempo 128 WSOLA-stretches them onto the 174 bpm grid.
track vox_humans {
  sample "samples/metal/vox_the_humans_are_coming.wav"
  tempo 128
  seq "....x...........................................................x......................................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_herewego {
  sample "samples/metal/vox_here_we_go.wav"
  tempo 128
  seq "........x...............................................................................x..............."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_light {
  sample "samples/metal/vox_light_it_up.wav"
  tempo 128
  seq "............x..........................................................................................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_outsiders {
  sample "samples/metal/vox_well_exterminate_the_outsiders.wav"
  tempo 128
  seq "................x...............................x.......................x..............................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_rotting {
  sample "samples/metal/vox_rotting_in_synthetic_hell.wav"
  tempo 128
  seq "....................x...............................x.......................x..........................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_stopping {
  sample "samples/metal/vox_you_aint_stopping_us_now.wav"
  tempo 128
  seq "........................x...............................x.......................x......................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_beginning {
  sample "samples/metal/vox_its_only_the_beginning.wav"
  tempo 128
  seq "............................x...............................x.......................x..................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_hell {
  sample "samples/metal/vox_hell_yeah.wav"
  tempo 128
  seq "................................x.......................................................x..............."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_noise {
  sample "samples/metal/vox_bring_the_noise.wav"
  tempo 128
  seq "..................................x....................................................................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_letsgo {
  sample "samples/metal/vox_lets_go.wav"
  tempo 128
  seq "....................................x..................................................................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_turnitup {
  sample "samples/metal/vox_turn_it_up.wav"
  tempo 128
  seq "......................................x................................................................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_ready {
  sample "samples/metal/vox_are_you_ready.wav"
  tempo 128
  seq "........................................x..............................................................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_readythis {
  sample "samples/metal/vox_are_you_ready_for_this.wav"
  tempo 128
  seq "............................................x..........................................................."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_likeitloud {
  sample "samples/metal/vox_like_it_loud.wav"
  tempo 128
  seq "....................................................................x.......................x..........."
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track vox_go {
  sample "samples/metal/vox_go.wav"
  tempo 128
  seq ".......x.......x...............................x.......................x...............x.......x........"
  notes "0"
  step 1/1
  gain 2.6
  comp 0.45
  eq_low -2.5
  eq_high 3.0
  reverb 0.16
  conv 0.10
  delay 0.08
}
track yell {
  sample "samples/metal/yell_11.wav"
  sample "samples/metal/yell_12.wav"
  sample "samples/metal/yell_21.wav"
  sample "samples/metal/yell_22.wav"
  sample "samples/metal/yell_31.wav"
  sample "samples/metal/yell_32.wav"
  sample "samples/metal/yell_y1.wav"
  sample "samples/metal/yell_y2.wav"
  seq "..........x...x...x...x...x...x........x...x......x...x...x...x...x...x...x...x...x...x....x............"
  notes "0"
  step 1/1
  gain 1.7
  comp 0.45
  eq_low -2.0
  eq_high 3.0
  reverb 0.22
  conv 0.12
}

track growl {
  sample "samples/metal/vox_argh_rr1.wav"
  sample "samples/metal/vox_argh_rr2.wav"
  sample "samples/metal/vox_ugh_rr1.wav"
  sample "samples/metal/vox_hey_rr1.wav"
  sample "samples/metal/vox_oh_rr1.wav"
  seq "x.......x......."
  notes "0"
  step 1/16
  gain 0.9
  drive 0.15
  comp 0.4
  eq_low -1.5
  eq_high 2.5
  reverb 0.22
  conv 0.12
}

# --- the song: 104 bars @ 174 bpm (~2:23) --------------------------------

arrange {
  # intro — filtered metal guitars, pad, arp, filtered break; voice at bar 4; roll+swell at 6-8
  bars "0-4  pad third arp hiss amen gtr_l#1 gtr_r#1 bass_smp#1 vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "4-6  pad third arp hiss amen gtr_l#1 gtr_r#1 bass_smp#1 vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "6-8  pad third arp hiss amen gtr_l#1 gtr_r#1 bass_smp#1 roll swell vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # verse / build — DnB kit, reese + sub, chugging guitars; screams and growls
  bars "8-12  kick kick_smp snare snare_smp ghost_smp hat_smp ohat_smp sub reese gtr_l#1 gtr_r#1 gtr_power bass_smp#1 pad third arp amen growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "12-14  kick kick_smp snare snare_smp ghost_smp hat_smp ohat_smp clap snap sub reese gtr_l#1 gtr_r#1 gtr_power bass_smp#1 pad third arp chop amen growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "14-16  kick kick_smp snare snare_smp ghost_smp hat_smp ohat_smp clap snap sub reese gtr_l#1 gtr_r#1 gtr_power bass_smp#1 pad third arp chop amen roll fill growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # DROP 1 — metal x drum & bass: full kit, supersaw lead hook, real guitars and vocal phrases
  bars "16-24  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp sub reese gtr_l#1 gtr_r#1 gtr_power bass_smp#1 lead pad third arp amen chop fill vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # DROP 1b — wobble bass joins, hoover stab, second vocal phrase; rises into the half-time break
  bars "24-32  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 lead pad third arp stab amen chop fill vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # DUBSTEP BREAKDOWN — half-time kick/snare, wobble bass, sparse chug, vocal shouts
  bars "32-38  kick#4 kick_smp#4 snare#2 snare_smp#2 crash_smp ohat_smp sub wob gtr_l#2 gtr_r#2 gtr_power bass_smp#2 siren pad third growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "38-40  kick#4 kick_smp#4 snare#2 snare_smp#2 sub wob gtr_l#2 gtr_r#2 gtr_power bass_smp#2 siren pad third roll fill swell growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # build to DROP 2 — DnB kit returns, wobble filter opens, roll and swell into the drop
  bars "40-44  kick kick_smp snare snare_smp ghost_smp hat_smp ohat_smp sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 pad third arp growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "44-47  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 pad third arp roll growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "47-48  kick kick_smp snare snare_smp hat_smp hat16_smp sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 pad third arp roll fill swell vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # DROP 2 — full Pendulum drop: reese + wobble + lead + guitars + real vocals
  bars "48-56  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 lead pad third arp stab amen chop fill vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "56-64  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 lead pad third arp stab chop amen fill vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # bridge — half-time groove, real guitar solo, melodic pad and filtered wobble
  bars "64-70  kick#4 kick_smp#4 snare#2 snare_smp#2 hat_smp ohat_smp sub wob gtr_l#2 gtr_r#2 gtr_power bass_smp#2 gtr_lead pad third arp growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "70-72  kick#4 kick_smp#4 snare#2 snare_smp#2 hat_smp ohat_smp sub wob gtr_l#2 gtr_r#2 gtr_power bass_smp#2 gtr_lead pad third arp roll fill swell growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # FINAL DROP — everything at once; wobble rate doubles for the last 8 bars
  bars "72-80  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 lead pad third arp stab amen chop fill vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "80-87  kick kick_smp snare snare_smp ghost_smp hat_smp hat16_smp ohat_smp clap snap crash_smp sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 lead pad third arp rave_stab amen chop fill vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "87-88  kick kick_smp snare snare_smp hat_smp hat16_smp sub reese wob gtr_l#1 gtr_r#1 gtr_power bass_smp#1 lead pad third arp roll fill swell vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # half-time coda — heavy wobble, guitar lead, final vocal shouts
  bars "88-90  kick#4 kick_smp#4 snare#2 snare_smp#2 sub wob gtr_l#2 gtr_r#2 gtr_power bass_smp#2 gtr_lead siren pad third growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "90-94  kick#4 kick_smp#4 snare#2 snare_smp#2 sub wob gtr_l#2 gtr_r#2 gtr_power bass_smp#2 gtr_lead pad third growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  bars "94-96  kick#4 kick_smp#4 snare#2 snare_smp#2 sub wob gtr_l#2 gtr_r#2 gtr_power bass_smp#2 gtr_lead pad third fill growl vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
  # filtered outro — pad, arp, filtered guitars and break, master closes
  bars "96-104  pad third arp hiss amen gtr_l#1 gtr_r#1 bass_smp#1 vox_humans vox_herewego vox_light vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_ready vox_readythis vox_likeitloud vox_go yell"
}

automate {
  bars "0-6    master gain 0.39 -> 0.46"
  bars "6-8    master gain 0.46 -> 0.52"
  bars "0-8    pad cutoff 300 -> 2600"
  bars "0-8    pad conv 0 -> 0.45"
  bars "0-8    gtr_l cutoff 300 -> 5000"
  bars "0-8    gtr_r cutoff 300 -> 5000"
  bars "0-8    amen cutoff 180 -> 2200"
  bars "6-8    roll gain 0.15 -> 0.85"
  bars "8-16   master gain 0.30 -> 0.34"
  bars "8-16   reese cutoff 260 -> 1500"
  bars "8-16   reese drive 1.1 -> 1.8"
  bars "14-16  roll gain 0.2 -> 0.7"
  bars "16-24  master gain 0.39 -> 0.41"
  bars "16-24  reese cutoff 800 -> 1700"
  bars "16-24  lead gain 0.34 -> 0.46"
  bars "24-32  master gain 0.41 -> 0.44"
  bars "24-32  wob cutoff 420 -> 1100"
  bars "24-32  wob lfo_cut 1.8 -> 2.8"
  bars "32-40  master gain 0.33 -> 0.29"
  bars "32-40  wob cutoff 520 -> 1200"
  bars "32-40  wob drive 2.5 -> 3.2"
  bars "32-40  wob lfo_cut 2.8 -> 2.2"
  bars "38-40  roll gain 0.15 -> 0.8"
  bars "40-48  master gain 0.33 -> 0.40"
  bars "40-48  wob cutoff 1000 -> 2400"
  bars "40-48  wob lfo 2.9 -> 3.6"
  bars "46-48  roll gain 0.2 -> 0.9"
  bars "48-64  master gain 0.43 -> 0.46"
  bars "48-64  wob cutoff 1100 -> 1900"
  bars "64-72  master gain 0.34 -> 0.31"
  bars "64-72  pad cutoff 500 -> 3200"
  bars "64-72  arp lfo_cut 0 -> 1.4"
  bars "64-72  wob cutoff 520 -> 900"
  bars "64-72  gtr_lead gain 0.72 -> 0.92"
  bars "70-72  roll gain 0.15 -> 0.9"
  bars "72-88  master gain 0.45 -> 0.48"
  bars "72-80  wob lfo 3.0 -> 3.8"
  bars "80-88  wob lfo 3.8 -> 4.6"
  bars "80-88  wob cutoff 1200 -> 2200"
  bars "88-96  master gain 0.40 -> 0.29"
  bars "88-96  wob cutoff 1100 -> 420"
  bars "88-96  reese cutoff 1600 -> 450"
  bars "96-104 master gain 0.27 -> 0.11"
  bars "96-104 pad cutoff 2200 -> 300"
  bars "96-104 pad conv 0.45 -> 0.1"
  bars "96-104 amen cutoff 3000 -> 250"
  bars "96-100 gtr_l cutoff 3200 -> 380"
  bars "96-100 gtr_r cutoff 3200 -> 380"
}

stage {
  shader tunnel
  palette ember
  hue <- 0.03 + lead.amp * 0.3
  sat 0.95
  speed 1.35
  zoom <- 1.05 + kick.hit * 0.45
  warp <- 0.45 + wob.amp * 0.55
  glow <- 0.45 + stab.amp * 0.4
  flash <- snare.hit * 0.35
  grain 0.16
  spin <- sin(time * 0.2) * 0.35
  bloom <- 0.68 + crowd * 0.4
  trails 0.4
  glitch 0.16
  aberration 0.35
  scan 0.12
  particles 0.5
  layer rings
  layer_mix 0.16
}

