# ich will (instrumental) — Rammstein-style industrial metal instrumental
#
# NO SYNTHESIZERS, NO VOCALS. Every sound is a recorded CC0 sample:
#   drums    Karoryfer Big Rusty Drums close-miked kit (CC0)
#   bass     FreePats Picked Electric Bass YR E1 recording (CC0), pitched -2 to D1
#   guitars  FreePats FSBS dist1 E2/E4 recordings (CC0), pitched -2 to drop D
#   textures CC0 Sample Pi reverse cymbal / vinyl hiss / percussion impacts
# Sources and edits: samples/metal/CREDITS.md, samples/lp/CREDITS.md, samples/iron/CREDITS.md
#
# D minor, drop-D, 128 bpm, 104 bars (~3:15). Instrumental homage to the
# stomping industrial groove and staccato chug of "Ich Will": EBM pulse intro ->
# verse stomp -> pre-chorus ramp -> big Dm-Bb-C-D chorus with octave-doubled
# lead motif -> stripped verse 2 -> half-time bridge -> build -> final chorus ->
# staccato outro and final hit.

title "Ich Will (Instrumental) — Industrial Metal"
bpm 128
seed 128
swing 0.50
master 0.26
glue 0.30
ceiling 0.70
eq_low 2.5
eq_high 3.5
scale minor
root 73.42
delay_sync 0.75
ir "samples/iron/plate_ir.wav"

track kick {
  sample "samples/lp/drums/kick_1.wav"
  sample "samples/lp/drums/kick_2.wav"
  sample "samples/lp/drums/kick_3.wav"
  seq "x...x...x...x..."
  seq "x..x..x.x..x..x."
  seq "x.xxx.x.x.xx.x.xx"
  seq "x.......x......."
  step 1/16
  gain 2.0
  pump 1
  comp 0.55
  eq_low 2.0
  reverb 0.03
  eq_high 1.0
}

track snare {
  sample "samples/lp/drums/snare_1.wav"
  sample "samples/lp/drums/snare_2.wav"
  sample "samples/lp/drums/snare_3.wav"
  seq "....x.......x..."
  seq "....x...x...x..."
  step 1/16
  gain 1.95
  pan 0.02
  comp 0.55
  eq_high 4.0
  reverb 0.20
  conv 0.10
}

track hat {
  sample "samples/lp/drums/hihat_1.wav"
  sample "samples/lp/drums/hihat_2.wav"
  sample "samples/lp/drums/hihat_3.wav"
  seq "xxxxxxxxxxxxxxxx"
  vel "1 .45 .7 .45 1 .45 .7 .5 1 .45 .7 .45 1 .45 .7 .55"
  step 1/16
  gain 1.25
  pan 0.24
  comp 0.35
  eq_high 4.0
  reverb 0.04
}

track openhat {
  sample "samples/lp/drums/openhat_1.wav"
  sample "samples/lp/drums/openhat_2.wav"
  seq "..x...x...x...x."
  step 1/16
  gain 1.35
  pan 0.30
  comp 0.30
  eq_high 3.0
  reverb 0.08
}

track crash {
  sample "samples/lp/drums/crash_1.wav"
  sample "samples/lp/drums/crash_2.wav"
  seq "x..............."
  step 1/16
  gain 1.45
  pan -0.12
  comp 0.2
  reverb 0.22
  conv 0.18
  eq_high 2.0
}

track tom_hi {
  sample "samples/lp/drums/tom_hi_1.wav"
  sample "samples/lp/drums/tom_hi_2.wav"
  seq "x.x.x.x........"
  step 1/16
  gain 1.8
  pan -0.25
  comp 0.4
  reverb 0.15
  conv 0.06
}
track tom_lo {
  sample "samples/lp/drums/tom_lo_1.wav"
  sample "samples/lp/drums/tom_lo_2.wav"
  seq "........x.x.x.x"
  step 1/16
  gain 1.8
  pan 0.25
  comp 0.4
  reverb 0.15
  conv 0.06
}

track roll {
  sample "samples/lp/drums/snare_2.wav"
  seq "x.x.x.x.x.x.x.x.xxxxxxxxxxxxxxxx"
  step 1/16
  gain 0.25
  pan -0.05
  comp 0.5
  reverb 0.12
  conv 0.06
}

track swell {
  sample "samples/iron/reverse_cymbal.wav"
  seq "x"
  step 2/1
  stretch 0.8
  gain 0.50
  pan -0.15
  reverb 0.25
  conv 0.30
}
track hiss {
  sample "samples/iron/vinyl_hiss.wav"
  seq "x"
  step 8/1
  gain 0.32
  pan 0.08
  cutoff 5000
  res 0.05
}
track impact {
  sample "samples/iron/perc_impact1.wav"
  sample "samples/iron/perc_impact2.wav"
  seq "x..............."
  step 1/16
  gain 0.85
  pan 0.0
  comp 0.3
  reverb 0.30
  conv 0.25
  eq_low 3.0
  eq_high 1.0
}

track bass {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 4200
  res 0.12
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0 5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 5 . 5 5 . 5 . 5 . 5 5 . 5 . 12 5 6 . 6 6 . 6 . 6 . 6 6 . 6 . 6 6 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 3 . 3 3 . 3 . 3 . 3 3 . 3 . 10 3 5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 4 . 4 4 . 4 . 4 . 4 4 . 4 . 11 4"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 6 . 6 6 . 6 . 6 . 6 6 . 6 . 13 6 0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 4 . 4 4 . 4 . 4 . 4 4 . 4 . 11 4"
  step 1/16
  len 1/8
  attack 0.002
  decay 0.1
  sustain 0.5
  release 0.04
  gain 1.05
  drive 0.7
  comp 0.5
  eq_low 3.0
  eq_high 1.0
  duck 0.22
  conv 0.03
}
track bass_sub {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 95
  res 0.05
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "0 . . . . . . . 0 . 0 . . . . . 0 . . . . . . . 0 . 0 . . . . . 5 . . . . . . . 5 . 5 . . . . . 0 . . . . . . . 0 . 0 . . . . ."
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "0 . . . . . . . 0 . 0 . . . . . 5 . . . . . . . 5 . 5 . . . . . 6 . . . . . . . 6 . 6 . . . . . 0 . . . . . . . 0 . 0 . . . . ."
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "0 . . . . . . . 0 . 0 . . . . . 3 . . . . . . . 3 . 3 . . . . . 5 . . . . . . . 5 . 5 . . . . . 4 . . . . . . . 4 . 4 . . . . ."
  seq "x.......x.x.....x.......x.x.....x.......x.x.....x.......x.x....."
  notes "5 . . . . . . . 5 . 5 . . . . . 6 . . . . . . . 6 . 6 . . . . . 0 . . . . . . . 0 . 0 . . . . . 4 . . . . . . . 4 . 4 . . . . ."
  step 1/16
  len 1/4
  attack 0.008
  decay 0.25
  sustain 0.7
  release 0.06
  gain 1.9
  comp 0.35
  eq_low 3.0
  duck 0.30
  reverb 0.0
}
track bass_pulse {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 750
  res 0.55
  fenv 1.2
  drive 0.9
  lfo 0.5
  lfo_cut 1.1
  lfo_shape tri
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 ."
  step 1/16
  len 1/8
  attack 0.002
  decay 0.1
  sustain 0.5
  release 0.05
  gain 1.0
  comp 0.5
  eq_low 2.5
  duck 0.25
  reverb 0.04
  conv 0.03
}

track gtr_chug_l {
  sample "samples/metal/gtr_rhythm_1.wav"
  chord pow
  pitch -2
  cutoff 7000
  res 0.1
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0 5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 5 . 5 5 . 5 . 5 . 5 5 . 5 . 12 5 6 . 6 6 . 6 . 6 . 6 6 . 6 . 6 6 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 3 . 3 3 . 3 . 3 . 3 3 . 3 . 10 3 5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 4 . 4 4 . 4 . 4 . 4 4 . 4 . 11 4"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 6 . 6 6 . 6 . 6 . 6 6 . 6 . 13 6 0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 4 . 4 4 . 4 . 4 . 4 4 . 4 . 11 4"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.08
  sustain 0.12
  release 0.025
  gain 0.86
  pan -1.0
  drive 0.25
  comp 0.45
  eq_low 0.5
  eq_high 5.0
  duck 0.10
  conv 0.04
  reverb 0.05
}
track gtr_chug_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 7000
  res 0.1
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0 5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 5 . 5 5 . 5 . 5 . 5 5 . 5 . 12 5 6 . 6 6 . 6 . 6 . 6 6 . 6 . 6 6 0 . 0 0 . 0 . 0 . 0 0 . 0 . 7 0"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 3 . 3 3 . 3 . 3 . 3 3 . 3 . 10 3 5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 4 . 4 4 . 4 . 4 . 4 4 . 4 . 11 4"
  seq "x.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xxx.xx.x.x.xx.x.xx"
  notes "5 . 5 5 . 5 . 5 . 5 5 . 5 . 5 5 6 . 6 6 . 6 . 6 . 6 6 . 6 . 13 6 0 . 0 0 . 0 . 0 . 0 0 . 0 . 0 0 4 . 4 4 . 4 . 4 . 4 4 . 4 . 11 4"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.08
  sustain 0.12
  release 0.025
  gain 0.86
  pan 1.0
  drive 0.25
  comp 0.45
  eq_low 0.5
  eq_high 5.0
  duck 0.10
  conv 0.04
  reverb 0.05
}
track gtr_power_l {
  sample "samples/metal/gtr_rhythm_2.wav"
  chord pow
  pitch -2
  cutoff 6000
  res 0.1
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 6 . . . . . . . 6 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 3 . . . . . . . 3 . . . . . . . 5 . . . . . . . 5 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "5 . . . . . . . 5 . . . . . . . 6 . . . . . . . 6 . . . . . . . 0 . . . . . . . 0 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  step 1/16
  len 1/2
  attack 0.002
  decay 0.22
  sustain 0.5
  release 0.16
  gain 0.74
  pan -0.85
  drive 0.15
  comp 0.4
  eq_low 1.0
  eq_high 5.0
  duck 0.05
  conv 0.07
  reverb 0.06
}
track gtr_power_r {
  sample "samples/metal/gtr_rhythm_1.wav"
  chord pow
  pitch -2
  cutoff 6000
  res 0.1
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 6 . . . . . . . 6 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 3 . . . . . . . 3 . . . . . . . 5 . . . . . . . 5 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "5 . . . . . . . 5 . . . . . . . 6 . . . . . . . 6 . . . . . . . 0 . . . . . . . 0 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  step 1/16
  len 1/2
  attack 0.002
  decay 0.22
  sustain 0.5
  release 0.16
  gain 0.74
  pan 0.85
  drive 0.15
  comp 0.4
  eq_low 1.0
  eq_high 5.0
  duck 0.05
  conv 0.07
  reverb 0.06
}
track gtr_hook {
  sample "samples/metal/gtr_lead_1.wav"
  sample "samples/metal/gtr_lead_2.wav"
  pitch -2
  cutoff 7000
  res 0.1
  seq "x.xxx.x.x.xxx.x.x.xxx.x.x.xxx.x."
  notes "7 . 7 6 5 . 7 . 5 . 4 5 4 . 2 . 4 . 4 5 7 . 5 . 4 . 2 0 2 . 0 ."
  step 1/8
  len 1/4
  attack 0.001
  decay 0.25
  sustain 0.55
  release 0.12
  gain 0.86
  pan -0.45
  drive 0.15
  comp 0.35
  eq_high 5.0
  delay 0.24
  reverb 0.24
  conv 0.16
  eq_low 0.0
}
track gtr_hook_r {
  sample "samples/metal/gtr_lead_1.wav"
  sample "samples/metal/gtr_lead_2.wav"
  pitch -2
  cutoff 7000
  res 0.1
  seq "x.xxx.x.x.xxx.x.x.xxx.x.x.xxx.x."
  notes "7 . 7 6 5 . 7 . 5 . 4 5 4 . 2 . 4 . 4 5 7 . 5 . 4 . 2 0 2 . 0 ."
  step 1/8
  len 1/4
  attack 0.001
  decay 0.25
  sustain 0.55
  release 0.12
  gain 0.86
  pan 0.45
  drive 0.15
  comp 0.35
  eq_high 5.0
  delay 0.24
  reverb 0.24
  conv 0.16
  eq_low 0.0
}

arrange {
  bars "0-4  kick#2 hat bass_pulse bass_sub hiss gtr_chug_l#1 gtr_chug_r#1 hiss impact"
  bars "4-8  kick#2 snare hat openhat bass_pulse bass_sub gtr_chug_l#1 gtr_chug_r#1 hiss swell"
  bars "8-9  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 crash hiss"
  bars "9-10  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "10-11  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "11-12  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "12-13  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "13-14  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "14-15  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "15-16  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "16-17  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 crash hiss"
  bars "17-18  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "18-19  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "19-20  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "20-21  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "21-22  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "22-23  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 hiss"
  bars "23-24  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 tom_hi tom_lo roll hiss"
  bars "24-25  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 hiss swell crash swell"
  bars "25-26  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 hiss swell"
  bars "26-27  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 hiss swell"
  bars "27-28  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 hiss swell"
  bars "28-29  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 hiss swell roll tom_hi tom_lo"
  bars "29-30  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 hiss swell roll tom_hi tom_lo"
  bars "30-31  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 hiss swell roll tom_hi tom_lo gtr_hook gtr_hook_r"
  bars "31-32  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 hiss swell roll tom_hi tom_lo gtr_hook gtr_hook_r"
  bars "32-33  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r crash impact"
  bars "33-34  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "34-35  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "35-36  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "36-37  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r crash"
  bars "37-38  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "38-39  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "39-40  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r roll swell"
  bars "40-41  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r crash"
  bars "41-42  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "42-43  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "43-44  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "44-45  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r crash"
  bars "45-46  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "46-47  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "47-48  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r roll swell"
  bars "48-49  kick#2 snare hat bass_pulse bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 hiss crash impact"
  bars "49-50  kick#2 snare hat bass_pulse bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 hiss"
  bars "50-51  kick#2 snare hat bass_pulse bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 hiss"
  bars "51-52  kick#2 snare hat bass_pulse bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 hiss"
  bars "52-53  kick#2 snare hat bass_pulse bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 hiss"
  bars "53-54  kick#2 snare hat bass_pulse bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 hiss"
  bars "54-55  kick#2 snare hat bass_pulse bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 hiss"
  bars "55-56  kick#2 snare hat bass_pulse bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 hiss roll tom_lo"
  bars "56-57  kick#4 snare openhat bass#3 bass_sub#3 gtr_chug_l#3 gtr_chug_r#3 gtr_power_l#3 gtr_power_r#3 swell hiss crash"
  bars "57-58  kick#4 snare openhat bass#3 bass_sub#3 gtr_chug_l#3 gtr_chug_r#3 gtr_power_l#3 gtr_power_r#3 swell hiss"
  bars "58-59  kick#4 snare openhat bass#3 bass_sub#3 gtr_chug_l#3 gtr_chug_r#3 gtr_power_l#3 gtr_power_r#3 swell hiss"
  bars "59-60  kick#4 snare openhat bass#3 bass_sub#3 gtr_chug_l#3 gtr_chug_r#3 gtr_power_l#3 gtr_power_r#3 swell hiss"
  bars "60-61  kick#4 snare openhat bass#3 bass_sub#3 gtr_chug_l#3 gtr_chug_r#3 gtr_power_l#3 gtr_power_r#3 swell hiss crash"
  bars "61-62  kick#4 snare openhat bass#3 bass_sub#3 gtr_chug_l#3 gtr_chug_r#3 gtr_power_l#3 gtr_power_r#3 swell hiss"
  bars "62-63  kick#4 snare openhat bass#3 bass_sub#3 gtr_chug_l#3 gtr_chug_r#3 gtr_power_l#3 gtr_power_r#3 swell hiss hat snare#2 roll tom_hi tom_lo"
  bars "63-64  kick#4 snare openhat bass#3 bass_sub#3 gtr_chug_l#3 gtr_chug_r#3 gtr_power_l#3 gtr_power_r#3 swell hiss hat snare#2 roll tom_hi tom_lo"
  bars "64-65  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 swell crash"
  bars "65-66  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 swell"
  bars "66-67  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 swell gtr_hook gtr_hook_r"
  bars "67-68  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 swell gtr_hook gtr_hook_r"
  bars "68-69  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 swell crash gtr_hook gtr_hook_r roll tom_hi tom_lo"
  bars "69-70  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 swell gtr_hook gtr_hook_r roll tom_hi tom_lo"
  bars "70-71  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 swell gtr_hook gtr_hook_r roll tom_hi tom_lo"
  bars "71-72  kick#1 snare#2 hat openhat bass#4 bass_sub#4 gtr_chug_l#4 gtr_chug_r#4 gtr_power_l#4 gtr_power_r#4 swell gtr_hook gtr_hook_r roll tom_hi tom_lo"
  bars "72-73  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r crash impact"
  bars "73-74  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "74-75  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r roll swell"
  bars "75-76  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "76-77  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r crash"
  bars "77-78  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "78-79  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r roll swell"
  bars "79-80  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "80-81  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r crash"
  bars "81-82  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "82-83  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r roll swell"
  bars "83-84  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "84-85  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r crash"
  bars "85-86  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "86-87  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r roll swell"
  bars "87-88  kick#3 snare hat openhat bass#2 bass_sub#2 gtr_chug_l#2 gtr_chug_r#2 gtr_power_l#2 gtr_power_r#2 gtr_hook gtr_hook_r"
  bars "88-89  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r crash impact"
  bars "89-90  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r"
  bars "90-91  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r"
  bars "91-92  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r tom_hi tom_lo"
  bars "92-93  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r crash"
  bars "93-94  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r"
  bars "94-95  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r"
  bars "95-96  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r tom_hi tom_lo"
  bars "96-97  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r crash"
  bars "97-98  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r"
  bars "98-99  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r"
  bars "99-100  kick#2 snare hat openhat bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1 gtr_hook gtr_hook_r tom_hi tom_lo"
  bars "100-102  kick#1 snare crash impact bass#1 bass_sub#1 gtr_chug_l#1 gtr_chug_r#1 gtr_power_l#1 gtr_power_r#1"
  bars "102-104  crash hiss swell impact"
}

automate {
  bars "0-8  master gain 0.15 -> 0.21"
  bars "8-24  master gain 0.21 -> 0.24"
  bars "24-32  master gain 0.22 -> 0.29"
  bars "32-48  master gain 0.26 -> 0.28"
  bars "48-56  master gain 0.22 -> 0.24"
  bars "56-64  master gain 0.18 -> 0.23"
  bars "64-72  master gain 0.23 -> 0.30"
  bars "72-88  master gain 0.29 -> 0.32"
  bars "88-100  master gain 0.26 -> 0.23"
  bars "100-102  master gain 0.25 -> 0.22"
  bars "102-104  master gain 0.14 -> 0.08"
  bars "0-8  gtr_chug_l cutoff 500 -> 3600"
  bars "0-8  gtr_chug_r cutoff 500 -> 3600"
  bars "0-8  bass_pulse cutoff 420 -> 1300"
  bars "32-48  gtr_hook gain 0.60 -> 0.80"
  bars "72-88  gtr_hook gain 0.75 -> 0.95"
  bars "72-88  gtr_hook_r gain 0.75 -> 0.95"
  bars "30-32  roll gain 0.10 -> 0.55"
  bars "62-64  roll gain 0.10 -> 0.55"
  bars "70-72  roll gain 0.10 -> 0.65"
  bars "23-24  roll gain 0.10 -> 0.55"
  bars "55-56  roll gain 0.10 -> 0.50"
  bars "47-48  roll gain 0.10 -> 0.55"
  bars "79-80  roll gain 0.10 -> 0.40"
  bars "87-88  roll gain 0.12 -> 0.60"
  bars "6-8  swell gain 0.25 -> 0.50"
  bars "30-32  swell gain 0.30 -> 0.55"
  bars "62-64  swell gain 0.30 -> 0.55"
  bars "70-72  swell gain 0.30 -> 0.60"
  bars "0-4  hiss gain 0.20 -> 0.30"
  bars "56-64  hiss gain 0.30 -> 0.40"
  bars "100-104  hiss gain 0.35 -> 0.50"
}

stage {
  shader tunnel
  palette ember
  speed 1.2
  zoom <- 1.05 + kick.hit * 0.4
  glow <- 0.5 + gtr_chug_l.amp * 0.4
}
