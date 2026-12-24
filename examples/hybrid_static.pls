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
# D minor, drop-D register (root D2 = 73.42 Hz), 96 bpm, 72 bars (~3:00):
# clean intro -> rap verse 1 (Dm-Bb-F-C) -> heavy pre-chorus -> screamed chorus
# with real guitar hook -> rap verse 2 -> half-time bridge -> final chorus.

title "Hybrid Static — Nu-Metal / Rap-Rock"
bpm 96
seed 96
swing 0.52
master 0.32
glue 0.50
ceiling 0.95
eq_low 2.0
eq_high 5.0
scale minor
root 73.42
delay_sync 0.75
ir "samples/iron/plate_ir.wav"

track kick_verse {
  sample "samples/metal/kick_1.wav"
  sample "samples/metal/kick_2.wav"
  sample "samples/metal/kick_3.wav"
  seq "x.....x...x....."
  step 1/16
  gain 1.7
  pump 1
  comp 0.45
  eq_low 3.0
  reverb 0.03
}

track kick_chorus {
  sample "samples/metal/kick_1.wav"
  sample "samples/metal/kick_2.wav"
  sample "samples/metal/kick_3.wav"
  seq "x.x.x.x.x.x.x.x."
  step 1/16
  gain 1.65
  pump 1
  comp 0.45
  eq_low 3.0
  reverb 0.03
}

track kick_half {
  sample "samples/metal/kick_1.wav"
  sample "samples/metal/kick_2.wav"
  sample "samples/metal/kick_3.wav"
  seq "x.......x......."
  step 1/16
  gain 1.8
  pump 1
  comp 0.5
  eq_low 4.0
  reverb 0.02
}

track kick_fill {
  sample "samples/metal/kick_1.wav"
  sample "samples/metal/kick_2.wav"
  sample "samples/metal/kick_3.wav"
  seq "xxxxxxxxxxxxxxxx"
  step 1/16
  gain 1.5
  pump 1
  comp 0.4
  eq_low 3.0
  reverb 0.03
}

track snare {
  sample "samples/metal/snare_1.wav"
  sample "samples/metal/snare_2.wav"
  sample "samples/metal/snare_3.wav"
  seq "....x.......x..."
  step 1/16
  gain 1.65
  pan 0.02
  comp 0.5
  eq_high 4.0
  reverb 0.2
  conv 0.08
}

track snare_half {
  sample "samples/metal/snare_1.wav"
  sample "samples/metal/snare_2.wav"
  sample "samples/metal/snare_3.wav"
  seq "........x......."
  step 1/16
  gain 1.8
  pan 0.02
  comp 0.55
  eq_low 1.5
  eq_high 3.5
  reverb 0.28
  conv 0.12
}

track ghost {
  sample "samples/metal/snare_1.wav"
  sample "samples/metal/snare_2.wav"
  sample "samples/metal/snare_3.wav"
  seq "..x...x...x...x."
  step 1/16
  gain 0.35
  pan -0.05
  comp 0.3
  eq_high 2.0
  reverb 0.12
  conv 0.04
}

track hat_8 {
  sample "samples/metal/hihat_1.wav"
  sample "samples/metal/hihat_2.wav"
  sample "samples/metal/hihat_3.wav"
  seq "x.x.x.x.x.x.x.x."
  vel "1 .5 .7 .5 1 .5 .7 .5 1 .5 .7 .5 1 .5 .7 .5"
  step 1/16
  gain 1.12
  pan 0.22
  comp 0.25
  eq_high 1.0
  reverb 0.04
}

track hat_16 {
  sample "samples/metal/hihat_1.wav"
  sample "samples/metal/hihat_2.wav"
  sample "samples/metal/hihat_3.wav"
  seq "xxxxxxxxxxxxxxxx"
  vel "1 .45 .7 .45 1 .45 .7 .45 1 .45 .7 .45 1 .45 .7 .5"
  step 1/16
  gain 1.12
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
  gain 1.12
  pan -0.22
  comp 0.25
  eq_high 1.0
  reverb 0.08
}

track crash {
  sample "samples/metal/crash_1.wav"
  sample "samples/metal/crash_2.wav"
  seq "x...x...x...............x.......x.......x.......x.......x.......x.....x."
  step 1/1
  gain 1.0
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

track hiss {
  sample "samples/iron/vinyl_hiss.wav"
  seq "x"
  step 8/1
  gain 1.1
  pan -0.05
}

track gtr_clean {
  sample "samples/lp/gtr_clean_1.wav"
  pitch -2
  cutoff 5200
  res 0.05
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 2 . 4 . 7 . 5 . 7 . 9 . 7 . 2 . 4 . 6 . 9 . -1 . 1 . 3 . 6 ."
  step 1/8
  len 1/4
  attack 0.004
  decay 0.25
  sustain 0.55
  release 0.25
  gain 1.35
  pan -0.12
  comp 0.25
  eq_low -1.0
  eq_high 2.0
  delay 0.25
  reverb 0.28
  conv 0.28
}

track gtr_l {
  sample "samples/metal/gtr_rhythm_1.wav"
  chord pow
  pitch -2
  cutoff 6000
  res 0.1
  seq "x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x."
  notes "0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 5 . 5 5 . . 5 . 5 . 5 5 . . 5 . 2 . 2 2 . . 2 . 2 . 2 2 . . 2 . -1 . -1 -1 . . -1 . -1 . -1 -1 . . -1 ."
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
  eq_high 3.5
  duck 0.12
  conv 0.05
  reverb 0.04
}

track gtr_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 6000
  res 0.1
  seq "x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x."
  notes "0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 5 . 5 5 . . 5 . 5 . 5 5 . . 5 . 2 . 2 2 . . 2 . 2 . 2 2 . . 2 . -1 . -1 -1 . . -1 . -1 . -1 -1 . . -1 ."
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
  eq_high 3.5
  duck 0.12
  conv 0.05
  reverb 0.04
}

track gtr_power {
  sample "samples/metal/gtr_rhythm_1.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 6500
  res 0.1
  seq "x...x...x.x....xx...x...x.x....xx...x...x.x....xx...x...x.x....x"
  notes "0 . . . 0 . . . 0 . 0 . . . . 0 5 . . . 5 . . . 5 . 5 . . . . 5 2 . . . 2 . . . 2 . 2 . . . . 2 -1 . . . -1 . . . -1 . -1 . . . . -1"
  step 1/16
  len 1/4
  attack 0.002
  decay 0.22
  sustain 0.5
  release 0.14
  gain 0.55
  pan 0.04
  drive 0.1
  comp 0.35
  eq_low 1.5
  eq_high 3.5
  duck 0.06
  conv 0.08
  reverb 0.06
}

track gtr_hook {
  sample "samples/metal/gtr_lead_1.wav"
  sample "samples/metal/gtr_lead_2.wav"
  pitch -2
  cutoff 6500
  res 0.1
  seq "x.xxx.x.x.xxx.x.x.xxx.x.x.xxx.x."
  notes "4 . 4 3 2 . 4 .  5 . 7 5 2 . 5 .  4 . 6 4 2 . 4 .  3 . 6 3 1 . 3 ."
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
  eq_high 3.0
  delay 0.3
  reverb 0.25
  conv 0.22
  eq_low 0.5
}

track bass_riff {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 4400
  res 0.1
  seq "x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x.x.xx..x."
  notes "0 . 0 0 . . 0 . 0 . 0 0 . . 0 . 5 . 5 5 . . 5 . 5 . 5 5 . . 5 . 2 . 2 2 . . 2 . 2 . 2 2 . . 2 . 6 . 6 6 . . 6 . 6 . 6 6 . . 6 ."
  step 1/16
  len 1/16
  attack 0.002
  decay 0.08
  sustain 0.4
  release 0.035
  gain 1.35
  drive 0.3
  comp 0.45
  eq_low 4.5
  eq_high 0.0
  duck 0.2
  conv 0.03
}

track bass_pulse {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 3800
  res 0.1
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 6 . 6 . 6 . 6 . 6 . 6 . 6 . 6 ."
  step 1/16
  len 1/8
  attack 0.003
  decay 0.15
  sustain 0.5
  release 0.06
  gain 1.25
  drive 0.18
  comp 0.4
  eq_low 4.0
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
  notes "0 . . . . . . . 0 . 0 . . . . . 5 . . . . . . . 5 . 5 . . . . . 2 . . . . . . . 2 . 2 . . . . . 6 . . . . . . . 6 . 6 . . . . ."
  step 1/16
  len 1/4
  attack 0.003
  decay 0.25
  sustain 0.6
  release 0.12
  gain 1.35
  drive 0.22
  comp 0.4
  eq_low 4.5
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
  pan 0.25
  comp 0.2
  eq_high 2.0
  reverb 0.08
  conv 0.05
}

track scratch_fill {
  sample "samples/lp/scratch_lift.wav"
  seq "....x...................x.......x...............x.......x.......x......."
  step 1/1
  gain 1.8
  pan -0.15
  comp 0.25
  reverb 0.12
  conv 0.08
}

track rap1 {
  sample "samples/lp/rap_verse1.wav"
  tempo 82
  seq "........x..............................................................."
  notes "0"
  step 1/1
  gain 2.20
  comp 0.42
  eq_low -1.5
  eq_high 2.0
  reverb 0.08
  conv 0.05
}

track rap2 {
  sample "samples/lp/rap_verse2.wav"
  tempo 82
  seq "................................................x......................."
  notes "0"
  step 1/1
  gain 2.20
  comp 0.42
  eq_low -1.5
  eq_high 2.0
  reverb 0.08
  conv 0.05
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
  seq "..........................x...x...x...x...x...x.............x.x...x.x..."
  notes "0"
  step 1/1
  gain 2.60
  comp 0.45
  eq_low -2.0
  eq_high 2.5
  reverb 0.2
  conv 0.12
}

track vox_ready {
  sample "samples/metal/vox_are_you_ready.wav"
  seq "........................x..............................................."
  notes "0"
  step 1/1
  gain 3.70
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_light {
  sample "samples/metal/vox_light_it_up.wav"
  seq "................................x......................................."
  notes "0"
  step 1/1
  gain 3.70
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_beginning {
  sample "samples/metal/vox_its_only_the_beginning.wav"
  seq "........................................x..............................."
  notes "0"
  step 1/1
  gain 3.70
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_stopping {
  sample "samples/metal/vox_you_aint_stopping_us_now.wav"
  seq "............................................x..........................."
  notes "0"
  step 1/1
  gain 3.70
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_hell {
  sample "samples/metal/vox_hell_yeah.wav"
  seq "................................................................x.....x."
  notes "0"
  step 1/1
  gain 3.70
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

track vox_go {
  sample "samples/metal/vox_go.wav"
  seq "..........................................................x............."
  notes "0"
  step 1/1
  gain 3.70
  comp 0.5
  eq_low -1.5
  eq_high 2.5
  reverb 0.15
  conv 0.09
  delay 0.07
}

arrange {
  bars "0-2  gtr_clean bass_pulse hiss scratch_rhythm scratch_fill"
  bars "2-4  gtr_clean bass_pulse hiss scratch_rhythm scratch_fill kick_verse snare hat_8 ghost"
  bars "4-6  gtr_clean bass_pulse hiss scratch_rhythm scratch_fill kick_verse snare hat_8 ghost openhat gtr_l gtr_r swell crash"
  bars "6-8  gtr_clean bass_pulse hiss scratch_rhythm scratch_fill kick_verse snare hat_8 ghost openhat gtr_l gtr_r swell crash"
  bars "8-12  rap1 kick_verse snare hat_8 ghost bass_riff gtr_clean scratch_rhythm scratch_fill crash"
  bars "12-16  rap1 kick_verse snare hat_8 ghost openhat bass_riff gtr_clean gtr_l gtr_r scratch_rhythm scratch_fill"
  bars "16-22  rap1 kick_verse snare hat_8 ghost openhat bass_riff gtr_clean gtr_l gtr_r scratch_rhythm scratch_fill"
  bars "22-24  rap1 kick_verse snare hat_16 ghost openhat bass_riff gtr_clean gtr_l gtr_r gtr_power roll swell scratch_rhythm scratch_fill"
  bars "24-28  vox_ready kick_chorus snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power yell scratch_rhythm scratch_fill crash"
  bars "28-30  kick_chorus snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power yell scratch_rhythm scratch_fill"
  bars "30-31  kick_chorus snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power roll swell scratch_rhythm scratch_fill yell"
  bars "31-32  kick_fill snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power roll tom_hi tom_lo scratch_rhythm scratch_fill"
  bars "32-40  vox_light yell kick_chorus snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power gtr_hook scratch_rhythm scratch_fill"
  bars "40-48  vox_beginning vox_stopping yell kick_chorus snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power gtr_hook scratch_rhythm scratch_fill"
  bars "48-52  rap2 kick_verse snare hat_8 ghost openhat bass_riff gtr_clean scratch_rhythm scratch_fill crash"
  bars "52-54  rap2 kick_verse snare hat_16 ghost openhat bass_riff gtr_clean gtr_l gtr_r scratch_rhythm scratch_fill"
  bars "54-56  rap2 kick_chorus snare hat_16 ghost openhat bass_riff gtr_clean gtr_l gtr_r gtr_power roll swell scratch_rhythm scratch_fill"
  bars "56-60  gtr_clean bass_half kick_half snare_half hat_8 ghost openhat scratch_rhythm scratch_fill crash vox_go"
  bars "60-62  vox_go yell kick_chorus snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power scratch_rhythm scratch_fill"
  bars "62-64  yell kick_fill snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power roll tom_hi tom_lo swell scratch_rhythm scratch_fill"
  bars "64-70  vox_hell yell kick_chorus snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power gtr_hook scratch_rhythm scratch_fill"
  bars "70-72  vox_hell kick_fill snare hat_16 ghost openhat bass_riff gtr_l gtr_r gtr_power gtr_hook roll tom_hi tom_lo scratch_rhythm scratch_fill yell crash"
}

automate {
  bars "0-4    master gain 0.42 -> 0.51"
  bars "4-8    master gain 0.51 -> 0.62"
  bars "0-8    gtr_clean cutoff 2800 -> 5200"
  bars "8-24   master gain 0.62 -> 0.67"
  bars "8-24   gtr_clean cutoff 5200 -> 6000"
  bars "24-32  master gain 0.66 -> 0.70"
  bars "28-32  roll gain 0.10 -> 0.55"
  bars "30-32  swell gain 0.30 -> 0.55"
  bars "32-48  master gain 0.70 -> 0.73"
  bars "40-48  master gain 0.73 -> 0.75"
  bars "48-56  master gain 0.68 -> 0.70"
  bars "54-56  roll gain 0.12 -> 0.55"
  bars "56-64  master gain 0.62 -> 0.70"
  bars "56-60  gtr_clean cutoff 6000 -> 4200"
  bars "62-64  roll gain 0.15 -> 0.60"
  bars "64-72  master gain 0.72 -> 0.76"
  bars "70-72  master gain 0.76 -> 0.70"
  bars "70-72  roll gain 0.15 -> 0.55"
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
