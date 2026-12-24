# hybrid static — nu-metal / rap-rock in the spirit of Hybrid Theory-era Linkin Park
#
# NO SYNTHESIZERS. Every sound is a recorded sample:
#   rap verses   real CC0 rap acapella (blainksaint, Freesound 738228) sliced
#                on its 82 bpm bar grid, tempo-stretched by the engine to 96 bpm
#   screams      HaelDB male screams + Karoryfer 272 Merry Orks phrases (CC0)
#   drums        Karoryfer Big Rusty Drums close-miked kit (CC0)
#   bass         FreePats Picked Bass YR E1 recording (CC0), pitched -2 to D1
#   guitars      FreePats FSBS clean (soft E2) and dist1 (E2/E4) recordings (CC0)
#   scratches    Freesound CC0 vinyl scratches (LiftPizzas/Trapmusicallstar/ChuckChuckGoof)
#   hiss/swell   CC0 Sample Pi / Sonic Pi recordings
# Sources and edits: samples/lp/CREDITS.md and samples/metal/CREDITS.md
#
# D minor, drop-D register (root D2 = 73.42 Hz), 96 bpm, 80 bars (~3:20):
# clean intro -> rap verse 1 (Dm-Bb-F-C) -> heavy pre-chorus -> screamed chorus
# with real guitar hook -> rap verse 2 -> half-time bridge -> final chorus.

title "Hybrid Static — Nu-Metal / Rap-Rock"
bpm 96
seed 96
swing 0.50
master 0.27
glue 0.22
ceiling 0.89
eq_low 0.4
eq_high 6.0
scale minor
root 73.42
delay_sync 0.75
ir "samples/iron/plate_ir.wav"

track kick_verse {
  sample "samples/lp/drums/kick_1.wav"
  sample "samples/lp/drums/kick_2.wav"
  sample "samples/lp/drums/kick_3.wav"
  seq "x.....x...x....."
  step 1/16
  gain 3.0
  pump 1
  comp 0.35
  eq_low -1.0
  reverb 0.03
  eq_high 1.5
}

track kick_chorus {
  sample "samples/lp/drums/kick_1.wav"
  sample "samples/lp/drums/kick_2.wav"
  sample "samples/lp/drums/kick_3.wav"
  seq "x..x..x.x..x..x."
  step 1/16
  gain 3.4
  pump 1
  comp 0.35
  eq_low 1.2
  reverb 0.03
  eq_high 3.5
}

track kick_half {
  sample "samples/lp/drums/kick_1.wav"
  sample "samples/lp/drums/kick_2.wav"
  sample "samples/lp/drums/kick_3.wav"
  seq "x.......x......."
  step 1/16
  gain 3.0
  pump 1
  comp 0.5
  eq_low -1.0
  reverb 0.02
  eq_high 1.0
}

track kick_fill {
  sample "samples/lp/drums/kick_1.wav"
  sample "samples/lp/drums/kick_2.wav"
  sample "samples/lp/drums/kick_3.wav"
  seq "x.x.x.x.x.x.x.x."
  step 1/16
  gain 3.0
  pump 1
  comp 0.35
  eq_low -1.0
  reverb 0.03
}

track snare {
  sample "samples/lp/drums/snare_1.wav"
  sample "samples/lp/drums/snare_2.wav"
  sample "samples/lp/drums/snare_3.wav"
  seq "....x.......x..."
  step 1/16
  gain 3.3
  pan 0.02
  comp 0.5
  eq_high 5.0
  reverb 0.12
  conv 0.08
  eq_low 2.0
}

track snare_half {
  sample "samples/lp/drums/snare_1.wav"
  sample "samples/lp/drums/snare_2.wav"
  sample "samples/lp/drums/snare_3.wav"
  seq "........x......."
  step 1/16
  gain 3.0
  pan 0.02
  comp 0.55
  eq_low 1.5
  eq_high 3.5
  reverb 0.28
  conv 0.12
}

track ghost {
  sample "samples/lp/drums/snare_1.wav"
  sample "samples/lp/drums/snare_2.wav"
  sample "samples/lp/drums/snare_3.wav"
  seq "..x..x.x..x..x.x"
  step 1/16
  gain 1.4
  pan 0.08
  comp 0.3
  eq_high 2.0
  reverb 0.12
  conv 0.04
}

track hat_8 {
  sample "samples/lp/drums/hihat_1.wav"
  sample "samples/lp/drums/hihat_2.wav"
  sample "samples/lp/drums/hihat_3.wav"
  seq "x.x.x.x.x.x.x.x."
  vel "1 .4 .8 .4 1 .4 .8 .5 1 .4 .8 .4 1 .4 .8 .5"
  step 1/16
  gain 3.4
  pan -0.35
  comp 0.25
  eq_high 5.0
  reverb 0.04
  cutoff 18000
}

track hat_16 {
  sample "samples/lp/drums/hihat_1.wav"
  sample "samples/lp/drums/hihat_2.wav"
  sample "samples/lp/drums/hihat_3.wav"
  seq "xxxxxxxxxxxxxxxx"
  vel "1 .4 .8 .4 1 .4 .8 .5 1 .4 .8 .4 1 .4 .8 .5"
  step 1/16
  gain 3.4
  pan 0.45
  comp 0.25
  eq_high 5.0
  reverb 0.04
  cutoff 18000
}

track openhat {
  sample "samples/lp/drums/openhat_1.wav"
  sample "samples/lp/drums/openhat_2.wav"
  seq "..x...x...x...x."
  step 1/16
  gain 3.0
  pan -0.7
  comp 0.25
  eq_high 3.0
  reverb 0.08
  cutoff 18000
}

track crash {
  sample "samples/lp/drums/crash_1.wav"
  sample "samples/lp/drums/crash_2.wav"
  seq "....x...x...............x.......x.......x.......x.......x.......x.x...x.x.x.x..."
  step 1/1
  gain 3.6
  comp 0.25
  eq_high 5.0
  reverb 0.25
  conv 0.15
  cutoff 18000
}

track tom_hi {
  sample "samples/lp/drums/tom_hi_1.wav"
  sample "samples/lp/drums/tom_hi_2.wav"
  seq "x.x.x.x........."
  step 1/16
  gain 2.6
  pan 0.8
  reverb 0.18
  conv 0.06
}

track tom_lo {
  sample "samples/lp/drums/tom_lo_1.wav"
  sample "samples/lp/drums/tom_lo_2.wav"
  seq "........x.x.x.x."
  step 1/16
  gain 2.6
  pan -0.8
  reverb 0.18
  conv 0.06
}

track roll {
  sample "samples/lp/drums/snare_1.wav"
  sample "samples/lp/drums/snare_2.wav"
  sample "samples/lp/drums/snare_3.wav"
  sample "samples/lp/drums/tom_lo_1.wav"
  seq "x.x.x.x.x.x.x.x.xxxxxxxxxxxxxxxx"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.05
  sustain 0.25
  release 0.03
  gain 1.5
  comp 0.3
  eq_high 3.0
  reverb 0.18
}

track swell {
  sample "samples/iron/reverse_cymbal.wav"
  seq "x"
  step 2/1
  stretch 0.8
  gain 0.55
  pan -0.15
  reverb 0.2
  conv 0.3
}

track hiss {
  sample "samples/iron/vinyl_hiss.wav"
  seq "x"
  step 8/1
  gain 0.35
  pan 0.08
  cutoff 5000
  res 0.05
}

track gtr_clean {
  sample "samples/lp/gtr_clean_1.wav"
  pitch -2
  cutoff 6000
  res 0.05
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 2 . 4 . 7 . 5 . 7 . 9 . 7 . 2 . 4 . 6 . 9 . 4 . 1 . 4 . 7 ."
  step 1/8
  len 1/4
  attack 0.004
  decay 0.25
  sustain 0.55
  release 0.25
  gain 2.8
  pan -0.85
  comp 0.25
  eq_low -1.0
  eq_high 2.5
  delay 0.18
  reverb 0.22
  conv 0.28
  duck 0.12
}

track gtr_l {
  sample "samples/metal/gtr_rhythm_1.wav"
  chord pow
  pitch -2
  cutoff 6800
  res 0.06
  seq "x.xx..x.x.xx..x.x..x.x..x..x.xx.x.xx..x.x.xx..x.x..x.x..x..x.xx."
  notes "0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 5 . . 5 . 5 . . 6 . . 5 . 5 5 . 2 . 2 2 . . 2 . 2 . 2 2 . . 2 . 4 . . 4 . 4 . . 4 . . 3 . 4 7 ."
  step 1/16
  len 1/16
  attack 0.001
  decay 0.08
  sustain 0.12
  release 0.025
  gain 0.76
  pan -1.0
  drive 0.1
  comp 0.4
  eq_low -4.0
  eq_high 5.0
  duck 0.22
  conv 0.0
  reverb 0.04
}

track gtr_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 6800
  res 0.06
  seq "x.xx..x.x.xx..x.x..x.x..x..x.xx.x.xx..x.x.xx..x.x..x.x..x..x.xx."
  notes "0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 5 . . 5 . 5 . . 6 . . 5 . 5 5 . 2 . 2 2 . . 2 . 2 . 2 2 . . 2 . 4 . . 4 . 4 . . 4 . . 3 . 4 7 ."
  step 1/16
  len 1/16
  attack 0.001
  decay 0.08
  sustain 0.12
  release 0.025
  gain 0.76
  pan 1.0
  drive 0.1
  comp 0.4
  eq_low -4.0
  eq_high 5.0
  duck 0.22
  conv 0.0
  reverb 0.04
}

track gtr_power {
  sample "samples/metal/gtr_rhythm_1.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 6800
  res 0.06
  seq "..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x"
  notes ". . 0 . 0 . . 0 . . 0 . 0 . . 0 . . 5 . 5 . . 5 . . 5 . 5 . . 5 . . 2 . 2 . . 2 . . 2 . 2 . . 2 . . 4 . 4 . . 4 . . 4 . 4 . . 4"
  step 1/16
  len 1/4
  attack 0.002
  decay 0.35
  sustain 0.65
  release 0.14
  gain 0.46
  pan -0.9
  drive 0.1
  comp 0.35
  eq_low -2.5
  eq_high 5.0
  duck 0.15
  conv 0.03
  reverb 0.06
}

track gtr_hook {
  sample "samples/metal/gtr_lead_1.wav"
  sample "samples/metal/gtr_lead_2.wav"
  pitch -2
  cutoff 9500
  res 0.1
  seq "x.xxx.x.x.xxx.x.x.xxx.x.x.xxx.x."
  notes "4 . 4 6 4 . 2 . 2 . 2 5 2 . 7 . 6 . 6 2 6 . 4 . 4 . 4 3 4 . 1 ."
  step 1/8
  len 1/4
  attack 0.001
  decay 0.25
  sustain 0.55
  release 0.12
  gain 0.90
  pan -0.45
  drive 0.08
  comp 0.35
  eq_high 5.0
  delay 0.22
  reverb 0.22
  conv 0.15
  eq_low -2.0
}

track bass_riff {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 4000
  res 0.1
  seq "x.xx..x.x.xx..x.x..x.x..x..x.xx.x.xx..x.x.xx..x.x..x.x..x..x.xx."
  notes "0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 5 . . 5 . 5 . . 6 . . 5 . 5 5 . 2 . 2 2 . . 2 . 2 . 2 2 . . 2 . 4 . . 4 . 4 . . 4 . . 3 . 4 7 ."
  step 1/16
  len 1/16
  attack 0.002
  decay 0.08
  sustain 0.4
  release 0.035
  gain 1.15
  drive 0.25
  comp 0.45
  eq_low 0.0
  eq_high 0.0
  duck 0.35
  conv 0.0
}

track bass_pulse {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 3800
  res 0.1
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 4 . 4 . 4 . 4 . 4 . 4 . 4 . 4 ."
  step 1/16
  len 1/8
  attack 0.003
  decay 0.15
  sustain 0.5
  release 0.06
  gain 1.8
  drive 0.18
  comp 0.4
  eq_low 2.0
  eq_high 0.0
  duck 0.18
  conv 0.02
}

track bass_half {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 3200
  res 0.1
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "0 . . . . . . . 0 . 0 . . . . . 5 . . . . . . . 5 . 5 . . . . . 2 . . . . . . . 2 . 2 . . . . . 4 . . . . . . . 4 . 4 . . . . ."
  step 1/16
  len 1/4
  attack 0.003
  decay 0.25
  sustain 0.6
  release 0.12
  gain 1.25
  drive 0.22
  comp 0.4
  eq_low 2.0
  eq_high 0.0
  duck 0.2
  conv 0.04
}

track scratch_rhythm {
  sample "samples/lp/scratch_trap.wav"
  sample "samples/lp/scratch_chuck.wav"
  seq "..............xx..............xx..............x.............x.xx"
  step 1/16
  gain 0.55
  pan 0.7
  comp 0.2
  eq_high 3.0
  reverb 0.08
  conv 0.05
  cutoff 18000
  res 0.05
}

track scratch_fill {
  sample "samples/lp/scratch_lift.wav"
  seq "....x...................x.......x...............x.......x.......x..............."
  step 1/1
  gain 1.6
  pan -0.6
  comp 0.25
  reverb 0.12
  conv 0.08
  cutoff 18000
  res 0.05
  eq_high 3.0
}

track rap1 {
  sample "samples/lp/rap_verse1.wav"
  tempo 82
  seq "........x......................................................................."
  notes "0"
  step 1/1
  gain 4.0
  comp 0.9
  eq_low -1.5
  eq_high 2.0
  reverb 0.03
  conv 0.0
  pan 0.0
}

track rap2 {
  sample "samples/lp/rap_verse2.wav"
  tempo 82
  seq "................................................x..............................."
  notes "0"
  step 1/1
  gain 4.0
  comp 0.9
  eq_low -1.5
  eq_high 2.0
  reverb 0.03
  conv 0.0
  pan 0.0
}

track yell {
  sample "samples/lp/scream_1.wav"
  sample "samples/lp/scream_2.wav"
  sample "samples/lp/scream_3.wav"
  sample "samples/lp/scream_4.wav"
  sample "samples/lp/scream_5.wav"
  sample "samples/lp/scream_6.wav"
  sample "samples/lp/scream_7.wav"
  sample "samples/lp/scream_8.wav"
  seq "..........................x...x.....x.......x...............x.x...x.x...x.x.x..."
  notes "0"
  step 1/1
  gain 4.0
  comp 0.45
  eq_low -2.0
  eq_high 2.5
  reverb 0.18
  conv 0.08
  pan -0.2
  len 3/2
}

track vox_ready {
  sample "samples/metal/vox_are_you_ready.wav"
  seq "........................x......................................................."
  notes "0"
  step 1/1
  gain 3.6
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.12
  conv 0.06
  delay 0.05
  len 3/2
}

track vox_beginning {
  sample "samples/metal/vox_its_only_the_beginning.wav"
  seq ".........................................x...........................x.........."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.12
  conv 0.06
  delay 0.05
  pan -0.4
  len 3/2
}

track vox_stopping {
  sample "samples/metal/vox_you_aint_stopping_us_now.wav"
  seq "..............................................x...........................x....."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.12
  conv 0.06
  delay 0.05
  pan 0.4
  len 3/2
}

track kick_verse2 {
  sample "samples/lp/drums/kick_1.wav"
  sample "samples/lp/drums/kick_2.wav"
  sample "samples/lp/drums/kick_3.wav"
  seq "x..x..x...x..x.."
  step 1/16
  gain 3.0
  pump 1
  comp 0.35
  eq_low -1.0
  reverb 0.03
  eq_high 1.5
}

track gtr_clean_pre {
  sample "samples/lp/gtr_clean_1.wav"
  pitch -2
  cutoff 5000
  res 0.05
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "5 . 7 . 9 . 7 . -1 . 1 . 3 . 6 . 0 . 2 . 4 . 7 . 0 . 2 . 4 . 7 ."
  step 1/8
  len 1/4
  attack 0.004
  decay 0.25
  sustain 0.55
  release 0.25
  gain 2.0
  pan 0.85
  comp 0.25
  eq_low -1.0
  eq_high 2.4
  delay 0.16
  reverb 0.24
  conv 0.24
  duck 0.12
}

track gtr_clean_bridge {
  sample "samples/lp/gtr_clean_1.wav"
  pitch -2
  cutoff 4600
  res 0.05
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "5 . 7 . 9 . 7 . -1 . 1 . 3 . 6 . 0 . 2 . 4 . 7 . 3 . 5 . 7 . 5 ."
  step 1/8
  len 1/4
  attack 0.004
  decay 0.25
  sustain 0.55
  release 0.25
  gain 2.0
  pan 0.85
  comp 0.25
  eq_low -1.0
  eq_high 2.4
  delay 0.20
  reverb 0.26
  conv 0.26
  duck 0.12
}

track gtr_pre_l {
  sample "samples/metal/gtr_rhythm_1.wav"
  chord pow
  pitch -2
  cutoff 6800
  res 0.06
  seq "x.xx..x.x.xx..x.x..x.x..x..x.xx.x.xx..x.x.xx..x.x..x.x..x..x.xx."
  notes "5 . 5 5 . . 5 . 5 . 5 5 . . 5 . 6 . . 6 . 6 . . 6 . . 6 . 6 6 . 0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 0 . . 0 . 0 . . 0 . . 0 . 0 0 ."
  step 1/16
  len 1/16
  attack 0.001
  decay 0.08
  sustain 0.12
  release 0.025
  gain 0.70
  pan -0.74
  drive 0.1
  comp 0.4
  eq_low -4.0
  eq_high 5.0
  duck 0.22
  conv 0.0
  reverb 0.04
}

track gtr_pre_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 6800
  res 0.06
  seq "x.xx..x.x.xx..x.x..x.x..x..x.xx.x.xx..x.x.xx..x.x..x.x..x..x.xx."
  notes "5 . 5 5 . . 5 . 5 . 5 5 . . 5 . 6 . . 6 . 6 . . 6 . . 6 . 6 6 . 0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 0 . . 0 . 0 . . 0 . . 0 . 0 0 ."
  step 1/16
  len 1/16
  attack 0.001
  decay 0.08
  sustain 0.12
  release 0.025
  gain 0.70
  pan 0.74
  drive 0.1
  comp 0.4
  eq_low -4.0
  eq_high 5.0
  duck 0.22
  conv 0.0
  reverb 0.04
}

track gtr_pre_power {
  sample "samples/metal/gtr_rhythm_1.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 6800
  res 0.06
  seq "..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x"
  notes ". . 5 . 5 . . 5 . . 5 . 5 . . 5 . . 6 . 6 . . 6 . . 6 . 6 . . 6 . . 0 . 0 . . 0 . . 0 . 0 . . 0 . . 0 . 0 . . 0 . . 0 . 0 . . 0"
  step 1/16
  len 1/4
  attack 0.002
  decay 0.3
  sustain 0.6
  release 0.14
  gain 0.42
  pan -0.4
  drive 0.1
  comp 0.35
  eq_low -4.0
  eq_high 5.0
  duck 0.15
  conv 0.03
  reverb 0.06
}

track gtr_end {
  sample "samples/metal/gtr_rhythm_1.wav"
  chord pow
  pitch -2
  cutoff 6000
  res 0.1
  seq "............................................................................x..."
  notes "0"
  step 1/1
  len 1/1
  attack 0.002
  decay 1.2
  sustain 0.85
  release 2.5
  gain 1.5
  pan 0.0
  drive 0.12
  comp 0.3
  eq_low 1.5
  eq_high 3.0
  duck 0.15
  conv 0.35
  reverb 0.5
  delay 0.25
  loop 1
}

track bass_pre_riff {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 4000
  res 0.1
  seq "x.xx..x.x.xx..x.x..x.x..x..x.xx.x.xx..x.x.xx..x.x..x.x..x..x.xx."
  notes "5 . 5 5 . . 5 . 5 . 5 5 . . 5 . 6 . . 6 . 6 . . 6 . . 6 . 6 6 . 0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 0 . . 0 . 0 . . 0 . . 0 . 0 0 ."
  step 1/16
  len 1/16
  attack 0.002
  decay 0.08
  sustain 0.4
  release 0.035
  gain 1.2
  drive 0.25
  comp 0.45
  eq_low 0.0
  eq_high 0.0
  duck 0.35
  conv 0.0
}

track bass_pre_half {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 3200
  res 0.1
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "5 . . . . . . . 5 . 5 . . . . . 6 . . . . . . . 6 . 6 . . . . . 0 . . . . . . . 0 . 0 . . . . . 0 . . . . . . . 0 . 0 . . . . ."
  step 1/16
  len 1/4
  attack 0.003
  decay 0.25
  sustain 0.6
  release 0.12
  gain 1.2
  drive 0.22
  comp 0.4
  eq_low 2.0
  eq_high 0.0
  duck 0.2
  conv 0.04
}

track bass_bridge {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 3200
  res 0.1
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "5 . . . . . . . 5 . 5 . . . . . 6 . . . . . . . 6 . 6 . . . . . 0 . . . . . . . 0 . 0 . . . . . 3 . . . . . . . 3 . 3 . . . . ."
  step 1/16
  len 1/4
  attack 0.003
  decay 0.25
  sustain 0.6
  release 0.12
  gain 1.2
  drive 0.22
  comp 0.4
  eq_low 2.0
  eq_high 0.0
  duck 0.2
  conv 0.04
}

track bass_sub {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 110
  res 0.05
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "0 . . . . . . . 0 . 0 . . . . . 5 . . . . . . . 5 . 5 . . . . . 2 . . . . . . . 2 . 2 . . . . . 4 . . . . . . . 4 . 4 . . . . ."
  step 1/16
  len 1/4
  attack 0.01
  decay 0.25
  sustain 0.75
  release 0.1
  gain 4.0
  drive 0.0
  comp 0.35
  eq_low 3.5
  eq_high 0.0
  duck 0.2
  conv 0.0
  reverb 0.0
}

track vox_lead_a {
  sample "samples/lp/vox_lead_a.wav"
  seq "................................x.x.x.x.x.x.x...................x.x.x.x.x......."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -3 . -1 . 0 . -1 . -3 . -1 . 0 . . . . . . . . . . . . . . . . . . . -3 . -1 . 0 . -1 . 2 . . . . . . ."
  step 1/1
  gain 4.0
  comp 0.9
  eq_low -2.0
  eq_high 2.5
  reverb 0.10
  conv 0.12
  delay 0.03
  pitch 3
  pan 0.0
  cutoff 14000
  len 1/1
}

track vox_lead_a_dbl {
  sample "samples/lp/vox_lead_a_dbl.wav"
  seq "................................x.x.x.x.x.x.x...................x.x.x.x.x......."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -3 . -1 . 0 . -1 . -3 . -1 . 0 . . . . . . . . . . . . . . . . . . . -3 . -1 . 0 . -1 . 2 . . . . . . ."
  step 1/1
  gain 4.0
  comp 0.8
  eq_low -2.0
  eq_high 2.0
  reverb 0.16
  conv 0.08
  delay 0.06
  pitch 3
  pan -0.85
  cutoff 12000
  len 1/1
}

track vox_lead_b {
  sample "samples/lp/vox_lead_b.wav"
  seq ".................................x.x.x.x...x.x.x.................x.x...x.x.x...."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -2 . -3 . 0 . -3 . . . -3 . -1 . -3 . . . . . . . . . . . . . . . . . -2 . -3 . . . 1 . -2 . 1 . . . ."
  step 1/1
  gain 4.0
  comp 0.9
  eq_low -2.0
  eq_high 2.5
  reverb 0.10
  conv 0.12
  delay 0.03
  pitch 3
  pan 0.0
  cutoff 14000
  len 1/1
}

track vox_lead_b_dbl {
  sample "samples/lp/vox_lead_b_dbl.wav"
  seq ".................................x.x.x.x...x.x.x.................x.x...x.x.x...."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -2 . -3 . 0 . -3 . . . -3 . -1 . -3 . . . . . . . . . . . . . . . . . -2 . -3 . . . 1 . -2 . 1 . . . ."
  step 1/1
  gain 4.0
  comp 0.8
  eq_low -2.0
  eq_high 2.0
  reverb 0.16
  conv 0.08
  delay 0.06
  pitch 3
  pan 0.9
  cutoff 12000
  len 1/1
}

track gtr_power_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 6800
  res 0.06
  seq "..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x"
  notes ". . 0 . 0 . . 0 . . 0 . 0 . . 0 . . 5 . 5 . . 5 . . 5 . 5 . . 5 . . 2 . 2 . . 2 . . 2 . 2 . . 2 . . 4 . 4 . . 4 . . 4 . 4 . . 4"
  step 1/16
  len 1/4
  attack 0.002
  decay 0.35
  sustain 0.65
  release 0.14
  gain 0.46
  pan 0.9
  drive 0.1
  comp 0.35
  eq_low -2.5
  eq_high 5.0
  duck 0.15
  conv 0.03
  reverb 0.06
}

track gtr_clean_r {
  sample "samples/lp/gtr_clean_2.wav"
  pitch -2
  cutoff 6000
  res 0.05
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 2 . 4 . 7 . 5 . 7 . 9 . 7 . 2 . 4 . 6 . 9 . 4 . 1 . 4 . 7 ."
  step 1/8
  len 1/4
  attack 0.004
  decay 0.25
  sustain 0.55
  release 0.25
  gain 2.8
  pan 0.85
  comp 0.25
  eq_low -1.0
  eq_high 2.5
  delay 0.16
  reverb 0.24
  conv 0.28
  duck 0.12
}

track rap1_dbl {
  sample "samples/lp/rap_verse1_dbl.wav"
  tempo 82
  seq "........x......................................................................."
  notes "0"
  step 1/1
  gain 4.0
  comp 0.8
  eq_low -2.0
  eq_high 2.5
  reverb 0.03
  conv 0.0
  pan 0.6
}

track rap2_dbl {
  sample "samples/lp/rap_verse2_dbl.wav"
  tempo 82
  seq "................................................x..............................."
  notes "0"
  step 1/1
  gain 4.0
  comp 0.8
  eq_low -2.0
  eq_high 2.5
  reverb 0.03
  conv 0.0
  pan -0.6
}

track vox_lead_a_dbl2 {
  sample "samples/lp/vox_lead_a2.wav"
  seq "................................x.x.x.x.x.x.x...................x.x.x.x.x......."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -3 . -1 . 0 . -1 . -3 . -1 . 0 . . . . . . . . . . . . . . . . . . . -3 . -1 . 0 . -1 . 2 . . . . . . ."
  step 1/1
  gain 2.6
  comp 0.8
  eq_low -2.0
  eq_high 2.0
  reverb 0.16
  conv 0.08
  delay 0.12
  pitch 3
  pan 0.9
  cutoff 12000
  len 1/1
}

track vox_lead_b_dbl2 {
  sample "samples/lp/vox_lead_b2.wav"
  seq ".................................x.x.x.x...x.x.x.................x.x...x.x.x...."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -2 . -3 . 0 . -3 . . . -3 . -1 . -3 . . . . . . . . . . . . . . . . . -2 . -3 . . . 1 . -2 . 1 . . . ."
  step 1/1
  gain 2.6
  comp 0.8
  eq_low -2.0
  eq_high 2.0
  reverb 0.16
  conv 0.08
  delay 0.12
  pitch 3
  pan -0.9
  cutoff 12000
  len 1/1
}

track gtr_hook_r {
  sample "samples/metal/gtr_lead_2.wav"
  pitch -2
  cutoff 9500
  res 0.1
  seq "x.xxx.x.x.xxx.x.x.xxx.x.x.xxx.x."
  notes "4 . 4 6 4 . 2 . 2 . 2 5 2 . 7 . 6 . 6 2 6 . 4 . 4 . 4 3 4 . 1 ."
  step 1/8
  len 1/4
  attack 0.001
  decay 0.25
  sustain 0.55
  release 0.12
  gain 0.90
  pan 0.45
  drive 0.08
  comp 0.35
  eq_high 5.0
  delay 0.22
  reverb 0.22
  conv 0.15
  eq_low -2.0
}

track yell_r {
  sample "samples/lp/scream_8.wav"
  sample "samples/lp/scream_7.wav"
  sample "samples/lp/scream_6.wav"
  sample "samples/lp/scream_5.wav"
  sample "samples/lp/scream_4.wav"
  sample "samples/lp/scream_3.wav"
  sample "samples/lp/scream_2.wav"
  sample "samples/lp/scream_1.wav"
  seq "..........................x...x.....x.......x...............x.x...x.x...x.x.x..."
  notes "0"
  step 1/1
  gain 3.2
  comp 0.45
  eq_low -2.0
  eq_high 2.5
  reverb 0.18
  conv 0.08
  pan 0.5
  len 3/2
}

track vox_bridge_a {
  sample "samples/lp/vox_lead_a.wav"
  seq "........................................................x.x.x.x................."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -3 . -2 . -3 . -2 . . . . . . . . . . . . . . . . ."
  step 1/1
  gain 4.0
  comp 0.7
  eq_low -1.5
  eq_high 2.0
  reverb 0.10
  conv 0.05
  delay 0.04
  pitch 3
  pan -0.2
  cutoff 12000
  len 3/2
}

track vox_bridge_b {
  sample "samples/lp/vox_lead_b.wav"
  seq ".........................................................x.x.x.x................"
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -4 . -1 . -4 . -1 . . . . . . . . . . . . . . . ."
  step 1/1
  gain 4.0
  comp 0.7
  eq_low -1.5
  eq_high 2.0
  reverb 0.10
  conv 0.05
  delay 0.04
  pitch 3
  pan 0.25
  cutoff 12000
  len 3/2
}

track bass_sub_pre {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 80
  res 0.05
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "5 . . . . . . . 5 . 5 . . . . . 6 . . . . . . . 6 . 6 . . . . . 0 . . . . . . . 0 . 0 . . . . . 0 . . . . . . . 0 . 0 . . . . ."
  step 1/16
  len 1/4
  attack 0.01
  decay 0.25
  sustain 0.75
  release 0.1
  gain 2.8
  drive 0.0
  comp 0.4
  eq_low 2.0
  eq_high 0.0
  duck 0.2
  conv 0.0
  reverb 0.0
}

track gtr_pre_power_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 6800
  res 0.06
  seq "..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x..x.x..x"
  notes ". . 5 . 5 . . 5 . . 5 . 5 . . 5 . . 6 . 6 . . 6 . . 6 . 6 . . 6 . . 0 . 0 . . 0 . . 0 . 0 . . 0 . . 0 . 0 . . 0 . . 0 . 0 . . 0"
  step 1/16
  len 1/4
  attack 0.002
  decay 0.3
  sustain 0.6
  release 0.14
  gain 0.42
  pan 0.4
  drive 0.1
  comp 0.35
  eq_low -4.0
  eq_high 5.0
  duck 0.15
  conv 0.03
  reverb 0.06
}

track vox_pre {
  sample "samples/lp/vox_lead_pre.wav"
  seq "..........................x.x.x............................................."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . -3 . -2 . -1 . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . ."
  step 1/1
  gain 4.0
  comp 0.7
  eq_low -1.5
  eq_high 2.0
  reverb 0.12
  conv 0.06
  delay 0.06
  pitch 3
  pan 0.0
  cutoff 12000
  len 3/2
}

track vox_lead_a_body {
  sample "samples/lp/vox_lead_a.wav"
  seq "................................x.x.x.x.x.x.x...................x.x.x.x.x......."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -3 . -1 . 0 . -1 . -3 . -1 . 0 . . . . . . . . . . . . . . . . . . . -3 . -1 . 0 . -1 . 2 . . . . . . ."
  step 1/1
  gain 3.0
  comp 0.6
  eq_low 0.0
  eq_high -1.0
  reverb 0.08
  conv 0.04
  delay 0.0
  pitch 3
  pan -0.35
  cutoff 3200
  len 1/1
}

track vox_lead_b_body {
  sample "samples/lp/vox_lead_b.wav"
  seq ".................................x.x.x.x...x.x.x.................x.x...x.x.x...."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -2 . -3 . 0 . -3 . . . -3 . -1 . -3 . . . . . . . . . . . . . . . . . -2 . -3 . . . 1 . -2 . 1 . . . ."
  step 1/1
  gain 3.0
  comp 0.6
  eq_low 0.0
  eq_high -1.0
  reverb 0.08
  conv 0.04
  delay 0.0
  pitch 3
  pan 0.35
  cutoff 3200
  len 1/1
}

track rap1_body {
  sample "samples/lp/rap_verse1_dbl.wav"
  tempo 82
  seq "........x......................................................................."
  notes "0"
  step 1/1
  gain 3.4
  comp 0.55
  eq_low 0.0
  eq_high -1.0
  reverb 0.02
  conv 0.0
  pan -0.25
  delay 0.0
  cutoff 3200
}

track rap2_body {
  sample "samples/lp/rap_verse2_dbl.wav"
  tempo 82
  seq "................................................x..............................."
  notes "0"
  step 1/1
  gain 3.8
  comp 0.55
  eq_low 0.0
  eq_high -1.0
  reverb 0.02
  conv 0.0
  pan 0.25
  delay 0.0
  cutoff 3200
}

track gtr_clean_pre_l {
  sample "samples/lp/gtr_clean_2.wav"
  pitch -2
  cutoff 5000
  res 0.05
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "5 . 7 . 9 . 7 . -1 . 1 . 3 . 6 . 0 . 2 . 4 . 7 . 0 . 2 . 4 . 7 ."
  step 1/8
  len 1/4
  attack 0.004
  decay 0.25
  sustain 0.55
  release 0.25
  gain 2.0
  pan -0.85
  comp 0.25
  eq_low -1.0
  eq_high 2.4
  delay 0.16
  reverb 0.24
  conv 0.24
  duck 0.12
}

track gtr_clean_bridge_l {
  sample "samples/lp/gtr_clean_2.wav"
  pitch -2
  cutoff 4600
  res 0.05
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "5 . 7 . 9 . 7 . -1 . 1 . 3 . 6 . 0 . 2 . 4 . 7 . 3 . 5 . 7 . 5 ."
  step 1/8
  len 1/4
  attack 0.004
  decay 0.25
  sustain 0.55
  release 0.25
  gain 2.0
  pan -0.85
  comp 0.25
  eq_low -1.0
  eq_high 2.4
  delay 0.20
  reverb 0.26
  conv 0.26
  duck 0.12
}

track vox_pre_body {
  sample "samples/lp/vox_lead_pre_dbl.wav"
  seq "..........................x.x.x............................................."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . -3 . -2 . -1 . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . ."
  step 1/1
  gain 3.2
  comp 0.55
  eq_low 0.0
  eq_high -1.0
  reverb 0.08
  conv 0.03
  delay 0.06
  pitch 3
  pan 0.1
  cutoff 3500
}

track vox_bridge_a_dbl {
  sample "samples/lp/vox_lead_a_dbl.wav"
  seq "........................................................x.x.x.x................."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -3 . -2 . -3 . -2 . . . . . . . . . . . . . . . . ."
  step 1/1
  gain 3.4
  comp 0.6
  eq_low -1.5
  eq_high 2.0
  reverb 0.12
  conv 0.06
  delay 0.02
  pitch 3
  pan -0.5
  cutoff 12000
  len 3/2
}

track vox_bridge_b_dbl {
  sample "samples/lp/vox_lead_b_dbl.wav"
  seq ".........................................................x.x.x.x................"
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -4 . -1 . -4 . -1 . . . . . . . . . . . . . . . ."
  step 1/1
  gain 3.4
  comp 0.6
  eq_low -1.5
  eq_high 2.0
  reverb 0.12
  conv 0.06
  delay 0.02
  pitch 3
  pan 0.5
  cutoff 12000
  len 3/2
}

track vox_lead_a_harm {
  sample "samples/lp/vox_lead_a.wav"
  seq "................................x.x.x.x.x.x.x...................x.x.x.x.x......."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . -1 . 1 . 2 . 1 . -1 . 1 . 2 . . . . . . . . . . . . . . . . . . . -1 . 1 . 2 . 1 . 4 . . . . . . ."
  step 1/1
  gain 2.8
  comp 0.5
  eq_low -2.0
  eq_high 2.0
  reverb 0.18
  conv 0.08
  delay 0.04
  pitch 3
  pan 0.4
  cutoff 9000
  len 1/1
}

track vox_lead_b_harm {
  sample "samples/lp/vox_lead_b.wav"
  seq ".................................x.x.x.x...x.x.x.................x.x...x.x.x...."
  notes ". . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . 0 . -1 . 2 . -1 . . . -1 . 1 . -1 . . . . . . . . . . . . . . . . . 0 . -1 . . . 3 . 0 . 3 . . . ."
  step 1/1
  gain 2.8
  comp 0.5
  eq_low -2.0
  eq_high 2.0
  reverb 0.18
  conv 0.08
  delay 0.04
  pitch 3
  pan -0.4
  cutoff 9000
  len 1/1
}

arrange {
  bars "0-2  gtr_clean bass_pulse hiss scratch_rhythm scratch_fill gtr_clean_r"
  bars "2-4  gtr_clean bass_pulse hiss scratch_rhythm scratch_fill gtr_clean_r"
  bars "4-6  gtr_clean bass_pulse hiss scratch_rhythm scratch_fill kick_verse hat_8 crash gtr_clean_r"
  bars "6-8  gtr_clean bass_pulse hiss scratch_rhythm scratch_fill kick_verse hat_8 snare ghost openhat swell gtr_clean_r"
  bars "8-12  rap1 rap1_dbl rap1_body kick_verse snare hat_8 ghost openhat bass_riff gtr_clean gtr_clean_r scratch_rhythm scratch_fill hiss crash"
  bars "12-16  rap1 rap1_dbl rap1_body kick_verse2 snare hat_8 ghost openhat bass_riff bass_sub gtr_clean gtr_clean_r scratch_rhythm scratch_fill hiss"
  bars "16-20  rap1 rap1_dbl rap1_body kick_verse2 snare hat_8 ghost openhat bass_riff bass_sub gtr_clean gtr_clean_r gtr_l gtr_r scratch_rhythm scratch_fill hiss"
  bars "20-22  rap1 rap1_dbl rap1_body kick_verse snare hat_16 ghost openhat bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r scratch_rhythm scratch_fill"
  bars "22-24  rap1 rap1_dbl rap1_body kick_verse snare hat_16 ghost openhat bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r roll swell scratch_rhythm scratch_fill"
  bars "24-26  vox_ready kick_half snare_half hat_8 bass_pre_riff bass_sub_pre gtr_clean_pre gtr_clean_pre_l gtr_pre_l gtr_pre_r gtr_pre_power gtr_pre_power_r scratch_rhythm scratch_fill hiss crash"
  bars "26-28  vox_ready kick_half snare_half hat_8 bass_pre_riff bass_sub_pre gtr_clean_pre gtr_clean_pre_l gtr_pre_l gtr_pre_r gtr_pre_power gtr_pre_power_r vox_pre vox_pre_body yell yell_r scratch_rhythm scratch_fill hiss"
  bars "28-30  vox_pre vox_pre_body kick_chorus snare hat_16 ghost openhat bass_pre_riff bass_sub_pre gtr_clean_pre gtr_clean_pre_l gtr_pre_l gtr_pre_r gtr_pre_power gtr_pre_power_r scratch_rhythm scratch_fill"
  bars "30-31  vox_pre vox_pre_body kick_chorus snare hat_16 ghost openhat bass_pre_riff bass_sub_pre gtr_clean_pre gtr_clean_pre_l gtr_pre_l gtr_pre_r gtr_pre_power gtr_pre_power_r roll swell yell yell_r scratch_rhythm scratch_fill"
  bars "31-32  vox_pre vox_pre_body kick_fill snare hat_16 ghost openhat bass_pre_riff bass_sub_pre gtr_clean_pre gtr_clean_pre_l gtr_pre_l gtr_pre_r gtr_pre_power gtr_pre_power_r roll tom_hi tom_lo scratch_rhythm scratch_fill"
  bars "32-38  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body yell yell_r kick_chorus snare hat_16 ghost openhat crash bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r gtr_hook gtr_hook_r scratch_rhythm scratch_fill vox_lead_a_harm vox_lead_b_harm"
  bars "38-40  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body yell yell_r kick_chorus snare hat_16 ghost openhat crash bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r gtr_hook gtr_hook_r scratch_rhythm scratch_fill roll swell vox_lead_a_harm vox_lead_b_harm"
  bars "40-44  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body vox_beginning kick_chorus snare hat_16 ghost openhat crash bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r gtr_hook gtr_hook_r scratch_rhythm scratch_fill vox_lead_a_harm vox_lead_b_harm"
  bars "44-46  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body yell yell_r kick_half snare_half hat_8 bass_riff bass_sub vox_lead_a_harm vox_lead_b_harm"
  bars "46-48  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body vox_stopping kick_chorus snare hat_16 ghost openhat crash bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r gtr_hook gtr_hook_r scratch_rhythm scratch_fill roll swell vox_lead_a_harm vox_lead_b_harm"
  bars "48-52  rap2 rap2_dbl rap2_body kick_verse snare hat_8 ghost openhat bass_riff bass_sub gtr_clean gtr_clean_r scratch_rhythm scratch_fill hiss crash"
  bars "52-54  rap2 rap2_dbl rap2_body kick_verse2 snare hat_16 ghost openhat bass_riff bass_sub gtr_clean gtr_clean_r gtr_l gtr_r gtr_power gtr_power_r scratch_rhythm scratch_fill"
  bars "54-56  rap2 rap2_dbl rap2_body kick_chorus snare hat_16 ghost openhat bass_riff bass_sub gtr_clean gtr_clean_r gtr_l gtr_r gtr_power gtr_power_r roll swell scratch_rhythm scratch_fill"
  bars "56-60  gtr_clean_bridge gtr_clean_bridge_l bass_bridge kick_half snare_half hat_8 ghost openhat scratch_rhythm scratch_fill hiss crash vox_bridge_a vox_bridge_b vox_bridge_a_dbl vox_bridge_b_dbl"
  bars "60-62  gtr_clean_bridge gtr_clean_bridge_l bass_pre_riff kick_half snare_half vox_bridge_a vox_bridge_b vox_bridge_a_dbl vox_bridge_b_dbl hiss"
  bars "62-64  kick_fill snare hat_16 ghost openhat bass_pre_riff bass_sub_pre gtr_pre_l gtr_pre_r gtr_pre_power gtr_pre_power_r roll tom_hi tom_lo swell yell yell_r scratch_rhythm scratch_fill vox_bridge_a vox_bridge_b vox_bridge_a_dbl vox_bridge_b_dbl"
  bars "64-68  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body vox_lead_a_harm vox_lead_b_harm vox_stopping kick_chorus snare hat_16 ghost openhat crash bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r gtr_hook gtr_hook_r scratch_rhythm scratch_fill"
  bars "68-70  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body vox_lead_a_harm vox_lead_b_harm vox_beginning yell yell_r kick_half snare_half hat_8 bass_riff bass_sub"
  bars "70-74  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body vox_lead_a_harm vox_lead_b_harm kick_chorus snare hat_16 ghost openhat crash bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r gtr_hook gtr_hook_r scratch_rhythm scratch_fill roll swell"
  bars "74-76  vox_lead_a vox_lead_a_dbl vox_lead_a_dbl2 vox_lead_a_body vox_lead_b vox_lead_b_dbl vox_lead_b_dbl2 vox_lead_b_body vox_lead_a_harm vox_lead_b_harm vox_stopping yell yell_r kick_chorus snare hat_16 ghost openhat crash bass_riff bass_sub gtr_l gtr_r gtr_power gtr_power_r gtr_hook gtr_hook_r scratch_rhythm scratch_fill roll swell"
  bars "76-77  kick_half snare_half tom_hi tom_lo roll gtr_end crash yell yell_r"
  bars "77-80  gtr_end"
}

automate {
  bars "0-4    master gain 0.22 -> 0.30"
  bars "4-8    master gain 0.24 -> 0.28"
  bars "8-16   master gain 0.26 -> 0.29"
  bars "16-24  master gain 0.30 -> 0.33"
  bars "24-28  master gain 0.26 -> 0.29"
  bars "28-32  master gain 0.29 -> 0.33"
  bars "32-38  master gain 0.30 -> 0.31"
  bars "38-40  master gain 0.28 -> 0.29"
  bars "40-44  master gain 0.31 -> 0.32"
  bars "44-46  master gain 0.24 -> 0.25"
  bars "46-48  master gain 0.31 -> 0.33"
  bars "48-56  master gain 0.27 -> 0.31"
  bars "56-60  master gain 0.19 -> 0.21"
  bars "60-62  master gain 0.25 -> 0.28"
  bars "62-64  master gain 0.28 -> 0.32"
  bars "64-72  master gain 0.38 -> 0.40"
  bars "72-76  master gain 0.40 -> 0.41"
  bars "76-77  master gain 0.34 -> 0.33"
  bars "77-80  master gain 0.32 -> 0.14"
  bars "0-8    gtr_clean cutoff 2800 -> 6000"
  bars "12-16  gtr_l cutoff 4200 -> 5500"
  bars "12-16  gtr_r cutoff 4200 -> 5500"
  bars "6-8    swell gain 0.30 -> 0.55"
  bars "22-24  roll gain 0.12 -> 0.55"
  bars "30-32  roll gain 0.15 -> 0.60"
  bars "30-32  swell gain 0.35 -> 0.55"
  bars "54-56  roll gain 0.12 -> 0.55"
  bars "62-64  roll gain 0.15 -> 0.60"
  bars "62-64  swell gain 0.35 -> 0.60"
  bars "76-77  roll gain 0.15 -> 0.55"
  bars "0-4    hiss gain 0.45 -> 0.30"
  bars "56-62  hiss gain 0.40 -> 0.25"
}

stage {
  shader tunnel
  palette ember
  hue <- 0.02 + gtr_hook.amp * 0.25
  sat 0.95
  speed 1.25
  zoom <- 1.05 + kick_chorus.hit * 0.45
  warp <- 0.4 + bass_riff.amp * 0.6
  glow <- 0.45 + gtr_power.amp * 0.45
  flash <- snare.hit * 0.45
  grain 0.18
  spin <- sin(time * 0.2) * 0.3
  bloom <- 0.7 + crowd * 0.35
  trails 0.42
  glitch 0.18
  aberration 0.35
  scan 0.12
  particles 0.45
  layer rings
  layer_mix 0.16
}