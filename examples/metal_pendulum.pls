# metal pendulum (real take) — metal x dubstep with real recorded drums, bass, guitars and vocals
#
# NO SYNTHESIZERS IN THIS PATCH. Every track is a recorded sample:
#   drums   Karoryfer Big Rusty Drums (CC0) real close-miked kit + CC0 amen_174 real break
#   bass    FreePats Picked Electric Bass YR (CC0), real E1 recording pitched to F#
#   guitar  FreePats Electric Guitar FSBS dist1 (CC0), real distorted E2/E4 recordings
#   vocals  Karoryfer 272 Merry Orks + HaelDB male screams (CC0)
# The dubstep wobble is a real recorded bass note through the engine's filter LFO
# (no oscillator); the Pendulum-style lead is a real recorded guitar lead.
# Sources, licences and edits: samples/metal/CREDITS.md
#
# 174 bpm, F# minor, 104 bars (~2:23): filtered intro -> DnB/metal verse ->
# DnB metal drop -> half-time dubstep drop with filter-wobbled real bass ->
# half-time breakdown -> build -> huge DnB drop -> real guitar solo bridge ->
# final drop -> half-time coda -> filtered outro.

title "Synthetic Hell — Real Metal / Dubstep Mix"
bpm 174
seed 174
swing 0.52
master 0.20
glue 0.38
ceiling 0.95
eq_low 2.5
eq_high 2.5
scale minor
root 46.25
delay_sync 0.75
ir "samples/iron/plate_ir.wav"

# ---------------------------------------------------------------- real drums
track kick {
  sample "samples/metal/kick_1.wav"
  sample "samples/metal/kick_2.wav"
  sample "samples/metal/kick_3.wav"
  seq "x......x..x....."
  seq "x.x.x.x.x.x.x.x."
  seq "x.......x......."
  seq "x...x...x...x..."
  step 1/16
  gain 1.7
  pump 1
  comp 0.45
  eq_low 3.0
  reverb 0.03
}

track snare {
  sample "samples/metal/snare_1.wav"
  sample "samples/metal/snare_2.wav"
  sample "samples/metal/snare_3.wav"
  seq "....x.......x..."
  seq "........x......."
  step 1/16
  gain 1.7
  pan 0.02
  comp 0.5
  eq_high 3.5
  reverb 0.2
  conv 0.08
}

track hat {
  sample "samples/metal/hihat_1.wav"
  sample "samples/metal/hihat_2.wav"
  sample "samples/metal/hihat_3.wav"
  seq "x.x.x.x.x.x.x.x."
  seq "xxxxxxxxxxxxxxxx"
  vel "1 .45 .7 .45 1 .45 .7 .45 1 .45 .7 .45 1 .45 .7 .5"
  step 1/16
  gain 0.95
  pan 0.22
  comp 0.25
  eq_high 1.0
  reverb 0.04
}

track openhat {
  sample "samples/metal/openhat_1.wav"
  sample "samples/metal/openhat_2.wav"
  seq "..x...x...x...x."
  step 1/16
  gain 1.0
  pan -0.22
  comp 0.25
  eq_high 1.0
  reverb 0.08
}

track crash {
  sample "samples/metal/crash_1.wav"
  sample "samples/metal/crash_2.wav"
  seq "x...x...x.......x.......x.......x.......x.......x.......x.......x.......x.......x.......x......x........"
  step 1/1
  gain 0.9
  comp 0.25
  eq_high 1.0
  reverb 0.25
  conv 0.08
}

track tom_hi {
  sample "samples/metal/tom_hi_1.wav"
  sample "samples/metal/tom_hi_2.wav"
  seq "x.x.x.x........."
  step 1/16
  gain 1.0
  pan 0.18
  reverb 0.18
  conv 0.06
}

track tom_lo {
  sample "samples/metal/tom_lo_1.wav"
  sample "samples/metal/tom_lo_2.wav"
  seq "........x.x.x.x."
  step 1/16
  gain 1.05
  pan -0.18
  reverb 0.18
  conv 0.06
}

track roll {
  sample "samples/metal/snare_1.wav"
  sample "samples/metal/snare_2.wav"
  sample "samples/metal/snare_3.wav"
  sample "samples/metal/tom_lo_1.wav"
  seq "x.x.x.x.x.x.x.x.xxxxxxxxxxxxxxxx"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.05
  sustain 0.25
  release 0.03
  gain 0.45
  comp 0.3
  eq_high 3.0
  reverb 0.18
}

track swell {
  sample "samples/iron/reverse_cymbal.wav"
  seq "x"
  step 2/1
  stretch 0.8
  gain 0.5
  pan -0.15
  reverb 0.2
  conv 0.3
}

track amen {
  sample "samples/iron/amen_174.wav"
  seq "x"
  step 1/1
  cutoff 5500
  res 0.15
  gain 0.45
  duck 0.3
  conv 0.15
  comp 0.4
  eq_low 0.5
  eq_high 2.5
}

track boom {
  sample "samples/iron/bd_boom.wav"
  seq "x"
  step 8/1
  gain 0.55
  conv 0.2
  comp 0.25
}

# ---------------------------------------------------------------- real bass
# Real picked E1 bass, pitched +2 to F#1. All bass sounds come from the same recording.
track bass {
  sample "samples/metal/bass_low.wav"
  pitch 2
  cutoff 5000
  res 0.1
  seq "x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx.x.xx.xx."
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  seq "x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 0 . 0 0 . 0 . 0 0 . 0 0 . 5 . 5 5 . 5 5 . 5 . 5 5 . 5 5 . 2 . 2 2 . 2 2 . 2 . 2 2 . 2 2 . 6 . 6 6 . 6 6 . 6 . 6 6 . 6 6 ."
  notes "0 . . . . . . . 0 . 0 . . . . . 5 . . . . . . . 5 . 5 . . . . . 2 . . . . . . . 2 . 2 . . . . . 6 . . . . . . . 6 . 6 . . . . ."
  notes "0 . . 7 . . 0 . 7 . . 0 . . 7 . 5 . . 12 . . 5 . 12 . . 5 . . 12 . 2 . . 9 . . 2 . 9 . . 2 . . 9 . 6 . . 13 . . 6 . 13 . . 6 . . 13 ."
  notes "0 . 7 . 0 . 7 . 0 . 7 . 0 . 7 . 5 . 12 . 5 . 12 . 5 . 12 . 5 . 12 . 2 . 9 . 2 . 9 . 2 . 9 . 2 . 9 . 6 . 13 . 6 . 13 . 6 . 13 . 6 . 13 ."
  step 1/16
  len 1/8
  attack 0.002
  decay 0.1
  sustain 0.45
  release 0.04
  gain 1.35
  drive 0.25
  comp 0.45
  eq_low 4.5
  eq_high 0.0
  duck 0.2
  conv 0.03
}

# Real bass through the filter LFO: the "dubstep wobble" with no oscillator.
track bass_wob {
  sample "samples/metal/bass_low.wav"
  pitch 2
  cutoff 420
  res 0.72
  fenv 1.2
  drive 1.2
  lfo 2.9
  lfo_cut 2.5
  lfo_shape tri
  attack 0.003
  decay 0.1
  sustain 0.8
  release 0.06
  len 1/8
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "0 . 7 . 0 . 7 . 0 . 7 . 0 . 7 . 5 . 12 . 5 . 12 . 5 . 12 . 5 . 12 . 2 . 9 . 2 . 9 . 2 . 9 . 2 . 9 . 6 . 13 . 6 . 13 . 6 . 13 . 6 . 13 ."
  notes "0 . . . . . . . 7 . 0 . . . . . 12 . . . . . . . 5 . 12 . . . . . 2 . . . . . . . 9 . 2 . . . . . 13 . . . . . . . 6 . 13 . . . . ."
  step 1/16
  gain 1.3
  duck 0.35
  comp 0.4
  eq_low 3.5
  eq_high 0.5
  reverb 0.04
  conv 0.03
}

# ---------------------------------------------------------------- real guitars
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
  gain 0.62
  pan -0.55
  drive 0.1
  comp 0.4
  eq_low 1.5
  eq_high 2.5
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
  gain 0.62
  pan 0.55
  drive 0.1
  comp 0.4
  eq_low 1.5
  eq_high 2.5
  duck 0.12
  conv 0.05
  reverb 0.04
}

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
  gain 0.52
  drive 0.1
  comp 0.35
  eq_low 1.5
  eq_high 2.5
  duck 0.06
  conv 0.08
  reverb 0.06
}

# Real recorded guitar lead hook for the drops.
track gtr_hook {
  sample "samples/metal/gtr_lead_1.wav"
  sample "samples/metal/gtr_lead_2.wav"
  pitch 2
  cutoff 6500
  res 0.1
  seq "x.xxx.x.x.xxx.x.x.xxx.xxx.xxx.x."
  notes "7 . 9 10 9 . 7 . 6 . 4 5 6 . 7 . 9 . 10 11 10 . 9 8 7 . 6 5 4 . 3 ."
  step 1/8
  len 1/4
  attack 0.001
  decay 0.25
  sustain 0.55
  release 0.12
  gain 0.68
  pan 0.06
  drive 0.08
  comp 0.35
  eq_high 2.5
  delay 0.3
  reverb 0.25
  conv 0.22
  eq_low 0.5
}

# Real recorded guitar solo for the bridge and coda.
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
  gain 0.68
  pan 0.06
  drive 0.08
  comp 0.35
  eq_high 2.5
  delay 0.3
  reverb 0.25
  conv 0.22
  eq_low 0.5
}

# ---------------------------------------------------------------- real vocals

track vox_humans {
  sample "samples/metal/vox_the_humans_are_coming.wav"
  tempo 128
  seq "....x...........................................................x......................................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_herewego {
  sample "samples/metal/vox_here_we_go.wav"
  tempo 128
  seq "........x...................................................................................x..........."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_light {
  sample "samples/metal/vox_light_it_up.wav"
  tempo 128
  seq "............x..........................................................................................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_outsiders {
  sample "samples/metal/vox_well_exterminate_the_outsiders.wav"
  tempo 128
  seq "................x...............................x.......................x..............................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_rotting {
  sample "samples/metal/vox_rotting_in_synthetic_hell.wav"
  tempo 128
  seq "....................x...............................x.......................x..........................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_stopping {
  sample "samples/metal/vox_you_aint_stopping_us_now.wav"
  tempo 128
  seq "........................x...............................x.......................x......................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_beginning {
  sample "samples/metal/vox_its_only_the_beginning.wav"
  tempo 128
  seq "............................x...............................x.......................x..................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_hell {
  sample "samples/metal/vox_hell_yeah.wav"
  tempo 128
  seq "................................x.......................................................x..............."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_noise {
  sample "samples/metal/vox_bring_the_noise.wav"
  tempo 128
  seq "..................................x....................................................................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_letsgo {
  sample "samples/metal/vox_lets_go.wav"
  tempo 128
  seq "....................................x..................................................................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_turnitup {
  sample "samples/metal/vox_turn_it_up.wav"
  tempo 128
  seq "......................................x................................................................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_ready {
  sample "samples/metal/vox_are_you_ready.wav"
  tempo 128
  seq "........................................x..............................................................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_readythis {
  sample "samples/metal/vox_are_you_ready_for_this.wav"
  tempo 128
  seq "............................................x..........................................................."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_likeitloud {
  sample "samples/metal/vox_like_it_loud.wav"
  tempo 128
  seq "....................................................................x.....................x............."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_go {
  sample "samples/metal/vox_go.wav"
  tempo 128
  seq ".......x.......x...............................x.......................x...............x.......x........"
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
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
  gain 2.0
  comp 0.45
  eq_low -2.0
  eq_high 2.0
  reverb 0.2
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
  gain 1.1
  drive 0.15
  comp 0.4
  eq_low -1.5
  eq_high 2.0
  reverb 0.22
  conv 0.12
}

automate {
  bars "0-4    master gain 0.22 -> 0.26"
  bars "4-6    master gain 0.26 -> 0.29"
  bars "6-8    master gain 0.29 -> 0.31"
  bars "0-8    gtr_l cutoff 280 -> 4800"
  bars "0-8    gtr_r cutoff 280 -> 4800"
  bars "0-8    bass cutoff 300 -> 4500"
  bars "0-8    amen cutoff 180 -> 2200"
  bars "6-8    roll gain 0.12 -> 0.55"
  bars "8-16   master gain 0.26 -> 0.30"
  bars "8-16   gtr_l cutoff 4800 -> 6200"
  bars "8-16   gtr_r cutoff 4800 -> 6200"
  bars "16-24  master gain 0.31 -> 0.33"
  bars "24-32  master gain 0.31 -> 0.34"
  bars "24-32  bass_wob cutoff 420 -> 1100"
  bars "24-32  bass_wob lfo_cut 1.8 -> 2.8"
  bars "32-40  master gain 0.29 -> 0.25"
  bars "32-40  bass_wob cutoff 500 -> 1100"
  bars "32-40  bass_wob drive 1.2 -> 1.8"
  bars "32-40  bass_wob lfo_cut 2.8 -> 2.2"
  bars "38-40  roll gain 0.12 -> 0.5"
  bars "40-48  master gain 0.28 -> 0.32"
  bars "40-48  bass_wob cutoff 900 -> 2200"
  bars "40-48  bass_wob lfo 2.9 -> 3.6"
  bars "46-48  roll gain 0.12 -> 0.6"
  bars "48-64  master gain 0.33 -> 0.36"
  bars "48-64  bass_wob cutoff 1000 -> 1800"
  bars "55-56  roll gain 0.2 -> 0.45"
  bars "63-64  roll gain 0.2 -> 0.45"
  bars "64-72  master gain 0.29 -> 0.26"
  bars "64-72  bass_wob cutoff 480 -> 800"
  bars "64-72  gtr_lead gain 0.5 -> 0.7"
  bars "70-72  roll gain 0.12 -> 0.6"
  bars "72-88  master gain 0.34 -> 0.37"
  bars "72-80  bass_wob lfo 3.0 -> 3.8"
  bars "80-88  bass_wob lfo 3.8 -> 4.6"
  bars "80-88  bass_wob cutoff 1100 -> 2100"
  bars "86-88  roll gain 0.15 -> 0.5"
  bars "88-96  master gain 0.31 -> 0.25"
  bars "88-96  bass_wob cutoff 1000 -> 420"
  bars "94-96  roll gain 0.15 -> 0.45"
  bars "96-104 master gain 0.21 -> 0.08"
  bars "96-104 gtr_l cutoff 4800 -> 320"
  bars "96-104 gtr_r cutoff 4800 -> 320"
  bars "96-104 bass cutoff 4500 -> 300"
  bars "96-104 amen cutoff 2200 -> 220"
}

stage {
  shader tunnel
  palette ember
  hue <- 0.03 + gtr_hook.amp * 0.3
  sat 0.95
  speed 1.35
  zoom <- 1.05 + kick.hit * 0.45
  warp <- 0.45 + bass_wob.amp * 0.55
  glow <- 0.45 + gtr_power.amp * 0.4
  flash <- snare.hit * 0.4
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
