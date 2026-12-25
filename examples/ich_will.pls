# ich will (instrumental) — Rammstein-style industrial metal instrumental, modelled on the song
#
# Vocals omitted (instrumental). Drums, bass, guitars and textures are recorded CC0 samples;
# the original synth layers (riff, bass, arp, pad) are recreated with the engine oscillators:
#   drums    Karoryfer Big Rusty Drums close-miked kit (CC0)
#   bass     FreePats Picked Electric Bass YR E1 recording (CC0), pitched -2 to D1
#   guitars  FreePats FSBS dist1 E2/E4 + clean E2 recordings (CC0), pitched -2 to D
#   textures CC0 Sample Pi reverse cymbal / vinyl hiss / percussion impacts
# Sources and edits: samples/metal/CREDITS.md, samples/lp/CREDITS.md, samples/iron/CREDITS.md
#
# Built from analysis of the reference track (128.0 bpm, D minor, 4/4): the
# staccato high-D ostinato riff with the A answer, four-on-the-floor EBM kick,
# backbeat snare, 16th hats, dirty D bass pulse, chord loop D-Bb-G-A / D-Bb-C-D
# in the bridge and final section, and the quiet D-pedal intro / clean interlude.
# 121 bars (~3:47): quiet D-pedal ostinato intro -> verse 1 (drums enter) ->
# chorus -> stripped verse 2 -> chorus 2 -> stop-start tom breakdown ->
# D-Bb-G-A bridge groove -> clean interlude -> D-Bb-C-D final -> hit and tail.

title "Ich Will (Instrumental) — Industrial Metal"
bpm 128
seed 128
swing 0.50
master 0.28
glue 0.30
ceiling 0.70
eq_low 1.2
eq_high 7.0
scale minor
root 73.42
delay_sync 0.75
ir "samples/iron/plate_ir.wav"

inst synth_riff {
  osc saw
  unison 2
  detune 0.12
  cutoff 1400
  res 0.45
  fenv 2.1
  drive 1.3
  attack 0.002
  decay 0.07
  sustain 0.18
  release 0.04
  len 1/16
}

inst synth_riff_hi {
  osc square
  unison 2
  detune 0.08
  cutoff 2200
  res 0.4
  fenv 1.6
  drive 0.8
  attack 0.002
  decay 0.06
  sustain 0.15
  release 0.04
  len 1/16
}

inst synth_bass {
  osc square
  unison 2
  detune 0.06
  cutoff 420
  res 0.3
  fenv 1.4
  drive 0.9
  attack 0.002
  decay 0.1
  sustain 0.5
  release 0.05
  len 1/8
}

inst synth_arp {
  osc saw
  unison 3
  detune 0.16
  cutoff 1500
  res 0.35
  fenv 1.3
  attack 0.003
  decay 0.14
  sustain 0.3
  release 0.2
  len 1/8
}

inst synth_pad {
  osc saw
  unison 3
  detune 0.18
  cutoff 900
  res 0.2
  attack 0.9
  decay 0.4
  sustain 1.0
  release 1.2
  len 1/1
}

track kick {
  sample "samples/lp/drums/kick_1.wav"
  sample "samples/lp/drums/kick_2.wav"
  sample "samples/lp/drums/kick_3.wav"
  seq "x...x...x...x..."
  seq "x...x..xx...x..x"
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
  seq "x...x...x...x..."
  step 1/16
  gain 1.90
  pan 0.02
  comp 0.55
  eq_high 5.0
  reverb 0.18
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
  pan 0.22
  comp 0.35
  eq_high 5.5
  reverb 0.04
}

track openhat {
  sample "samples/lp/drums/openhat_1.wav"
  sample "samples/lp/drums/openhat_2.wav"
  seq "..x...x...x...x."
  step 1/16
  gain 1.30
  pan -0.24
  comp 0.30
  eq_high 5.0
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
  eq_high 4.0
}

track tom_hi {
  sample "samples/lp/drums/tom_hi_1.wav"
  sample "samples/lp/drums/tom_hi_2.wav"
  seq "x.x.x.x........."
  step 1/16
  gain 1.85
  pan -0.25
  comp 0.4
  reverb 0.16
  conv 0.06
}
track tom_lo {
  sample "samples/lp/drums/tom_lo_1.wav"
  sample "samples/lp/drums/tom_lo_2.wav"
  seq "........x.x.x.x."
  step 1/16
  gain 1.85
  pan 0.25
  comp 0.4
  reverb 0.16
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
  gain 0.30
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

track riff_l {
  sample "samples/metal/gtr_lead_1.wav"
  pitch -2
  cutoff 8000
  res 0.12
  seq "xx..xxxx..xxxxxx"
  notes "0 0 . . 0 0 0 0 . . 0 0 0 0 4 4"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.06
  sustain 0.18
  release 0.03
  gain 1.0
  pan -0.38
  drive 0.35
  comp 0.35
  eq_low 0.0
  eq_high 6.0
  delay 0.10
  reverb 0.14
  conv 0.08
}

track riff_r {
  sample "samples/metal/gtr_lead_2.wav"
  pitch -2
  cutoff 8000
  res 0.12
  seq "xx..xxxx..xxxxxx"
  notes "0 0 . . 0 0 0 0 . . 0 0 0 0 4 4"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.06
  sustain 0.18
  release 0.03
  gain 1.0
  pan 0.38
  drive 0.35
  comp 0.35
  eq_low 0.0
  eq_high 6.0
  delay 0.10
  reverb 0.14
  conv 0.08
}

track chug_l {
  sample "samples/metal/gtr_rhythm_1.wav"
  chord pow
  pitch -2
  cutoff 3500
  res 0.1
  seq "xx..xxxx..xxxxxx"
  notes "0 0 . . 0 0 0 0 . . 0 0 0 0 0 0"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.07
  sustain 0.10
  release 0.025
  gain 0.62
  pan -0.95
  drive 0.25
  comp 0.45
  eq_low 2.0
  eq_high 2.5
  duck 0.12
  reverb 0.05
}

track chug_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  pitch -2
  cutoff 3500
  res 0.1
  seq "xx..xxxx..xxxxxx"
  notes "0 0 . . 0 0 0 0 . . 0 0 0 0 0 0"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.07
  sustain 0.10
  release 0.025
  gain 0.62
  pan 0.95
  drive 0.25
  comp 0.45
  eq_low 2.0
  eq_high 2.5
  duck 0.12
  reverb 0.05
}

track power_l {
  sample "samples/metal/gtr_rhythm_2.wav"
  chord pow
  pitch -2
  cutoff 5000
  res 0.1
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 3 . . . . . . . 3 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 6 . . . . . . . 6 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 2 . . . . . . . 2 . . . . . . . 3 . . . . . . . 3 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  step 1/16
  len 1/2
  attack 0.002
  decay 0.22
  sustain 0.5
  release 0.16
  gain 0.62
  pan -0.85
  drive 0.18
  comp 0.4
  eq_low 1.5
  eq_high 4.0
  duck 0.06
  conv 0.07
  reverb 0.06
}

track power_r {
  sample "samples/metal/gtr_rhythm_2.wav"
  chord pow
  pitch -2
  cutoff 5000
  res 0.1
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 3 . . . . . . . 3 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 6 . . . . . . . 6 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 2 . . . . . . . 2 . . . . . . . 3 . . . . . . . 3 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  step 1/16
  len 1/2
  attack 0.002
  decay 0.22
  sustain 0.5
  release 0.16
  gain 0.62
  pan 0.85
  drive 0.18
  comp 0.4
  eq_low 1.5
  eq_high 4.0
  duck 0.06
  conv 0.07
  reverb 0.06
}

track bass {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 4200
  res 0.12
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 3 . 3 . 3 . 3 . 3 . 3 . 3 . 3 . 4 . 4 . 4 . 4 . 4 . 4 . 4 . 4 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 6 . 6 . 6 . 6 . 6 . 6 . 6 . 6 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 3 . 3 . 3 . 3 . 3 . 3 . 3 . 3 . 4 . 4 . 4 . 4 . 4 . 4 . 4 . 4 ."
  step 1/16
  len 1/8
  attack 0.002
  decay 0.1
  sustain 0.5
  release 0.04
  gain 1.1
  drive 0.55
  comp 0.5
  eq_low 4.0
  eq_high 0.5
  duck 0.25
  conv 0.03
}

track bass_sub {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 95
  res 0.05
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 3 . . . . . . . 3 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 5 . . . . . . . 5 . . . . . . . 6 . . . . . . . 6 . . . . . . . 0 . . . . . . . 0 . . . . . . ."
  seq "x.......x.......x.......x.......x.......x.......x.......x......."
  notes "0 . . . . . . . 0 . . . . . . . 2 . . . . . . . 2 . . . . . . . 3 . . . . . . . 3 . . . . . . . 4 . . . . . . . 4 . . . . . . ."
  step 1/16
  len 1/4
  attack 0.008
  decay 0.25
  sustain 0.7
  release 0.06
  gain 1.8
  comp 0.35
  eq_low 2.5
  duck 0.30
  reverb 0.0
}

track bass_pulse {
  sample "samples/metal/bass_low.wav"
  pitch -2
  cutoff 700
  res 0.55
  fenv 1.2
  drive 0.9
  lfo 0.5
  lfo_cut 1.0
  lfo_shape tri
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 ."
  step 1/16
  len 1/8
  attack 0.002
  decay 0.1
  sustain 0.5
  release 0.05
  gain 1.0
  comp 0.5
  eq_low 2.0
  duck 0.25
  reverb 0.04
  conv 0.03
}

track clean_l {
  sample "samples/lp/gtr_clean_1.wav"
  pitch -2
  cutoff 4200
  res 0.08
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 . 5 . 9 . 7 . 12 . 5 . 9 . 7 . 9 . 2 . 6 . 4 . 9 . 2 . 6 . 4 . 6 . 3 . 7 . 5 . 10 . 3 . 7 . 5 . 7 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "4 . 8 . 6 . 11 . 4 . 8 . 6 . 8 . 4 . 8 . 6 . 11 . 4 . 8 . 6 . 8 . 0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 . 0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 ."
  step 1/16
  len 1/4
  attack 0.003
  decay 0.3
  sustain 0.45
  release 0.2
  gain 0.82
  pan -0.72
  comp 0.25
  eq_low 0.5
  eq_high 4.0
  delay 0.25
  reverb 0.40
  conv 0.30
}

track clean_r {
  sample "samples/lp/gtr_clean_1.wav"
  pitch -2
  cutoff 4200
  res 0.08
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 . 5 . 9 . 7 . 12 . 5 . 9 . 7 . 9 . 2 . 6 . 4 . 9 . 2 . 6 . 4 . 6 . 3 . 7 . 5 . 10 . 3 . 7 . 5 . 7 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "4 . 8 . 6 . 11 . 4 . 8 . 6 . 8 . 4 . 8 . 6 . 11 . 4 . 8 . 6 . 8 . 0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 . 0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 ."
  step 1/16
  len 1/4
  attack 0.003
  decay 0.3
  sustain 0.45
  release 0.2
  gain 0.82
  pan 0.72
  comp 0.25
  eq_low 0.5
  eq_high 4.0
  delay 0.25
  reverb 0.40
  conv 0.30
}

track synth_riff {
  inst synth_riff
  seq "xx..xxxx..xxxxxx"
  notes "14 14 . . 14 14 14 14 . . 14 14 14 14 18 18"
  step 1/16
  gain 0.42
  pan 0.0
  comp 0.35
  eq_low 0.0
  eq_high 3.0
  delay 0.10
  reverb 0.12
  conv 0.06
}

track synth_riff_hi {
  inst synth_riff_hi
  seq "xx..xxxx..xxxxxx"
  notes "14 14 . . 14 14 14 14 . . 14 14 14 14 18 18"
  step 1/16
  gain 0.26
  pan 0.22
  comp 0.3
  eq_high 4.0
  delay 0.16
  reverb 0.16
  conv 0.08
}

track synth_bass {
  inst synth_bass
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 3 . 3 . 3 . 3 . 3 . 3 . 3 . 3 . 4 . 4 . 4 . 4 . 4 . 4 . 4 . 4 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 5 . 6 . 6 . 6 . 6 . 6 . 6 . 6 . 6 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 2 . 3 . 3 . 3 . 3 . 3 . 3 . 3 . 3 . 4 . 4 . 4 . 4 . 4 . 4 . 4 . 4 ."
  step 1/16
  gain 0.55
  pan 0.0
  comp 0.4
  eq_low 2.0
  eq_high 1.0
  duck 0.22
  reverb 0.03
  conv 0.03
}

track synth_arp {
  inst synth_arp
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 . 5 . 9 . 7 . 12 . 5 . 9 . 7 . 9 . 2 . 6 . 4 . 9 . 2 . 6 . 4 . 6 . 3 . 7 . 5 . 10 . 3 . 7 . 5 . 7 ."
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "4 . 8 . 6 . 11 . 4 . 8 . 6 . 8 . 4 . 8 . 6 . 11 . 4 . 8 . 6 . 8 . 0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 . 0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 ."
  step 1/16
  gain 0.36
  pan 0.0
  comp 0.3
  eq_low 0.5
  eq_high 2.5
  delay 0.25
  reverb 0.35
  conv 0.25
}

track synth_arp_br {
  inst synth_arp
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  notes "0 . 4 . 2 . 7 . 0 . 4 . 2 . 4 . 5 . 9 . 7 . 12 . 5 . 9 . 7 . 9 . 3 . 7 . 5 . 10 . 3 . 7 . 5 . 7 . 4 . 8 . 6 . 11 . 4 . 8 . 6 . 8 ."
  step 1/16
  gain 0.26
  pan -0.25
  comp 0.3
  eq_low 0.5
  eq_high 2.5
  delay 0.25
  reverb 0.35
  conv 0.25
}

track synth_pad {
  inst synth_pad
  seq "x...............x..............."
  notes "0 . . . . . . . . . . . . . . . 0 . . . . . . . . . . . . . . . 5 . . . . . . . . . . . . . . . 5 . . . . . . . . . . . . . . ."
  seq "x...............x..............."
  notes "4 . . . . . . . . . . . . . . . 4 . . . . . . . . . . . . . . . 4 . . . . . . . . . . . . . . . 4 . . . . . . . . . . . . . . ."
  step 1/16
  gain 0.24
  comp 0.25
  eq_low 1.0
  eq_high 1.5
  reverb 0.45
  conv 0.35
}

arrange {
  bars "0-1  riff_l riff_r bass_pulse bass_sub hiss impact swell synth_riff synth_bass#1 synth_pad"
  bars "1-2  riff_l riff_r bass_pulse bass_sub hiss synth_riff synth_bass#1 synth_pad"
  bars "2-3  riff_l riff_r bass_pulse bass_sub hiss synth_riff synth_bass#1 synth_pad"
  bars "3-4  riff_l riff_r bass_pulse bass_sub hiss synth_riff synth_bass#1 synth_pad"
  bars "4-5  riff_l riff_r bass_pulse bass_sub hiss swell synth_riff synth_bass#1 synth_pad"
  bars "5-6  riff_l riff_r bass_pulse bass_sub hiss synth_riff synth_bass#1 synth_pad"
  bars "6-7  riff_l riff_r bass_pulse bass_sub hiss synth_riff synth_bass#1 synth_pad"
  bars "7-8  riff_l riff_r bass_pulse bass_sub hiss synth_riff synth_bass#1 synth_pad"
  bars "8-9  riff_l riff_r bass_pulse bass_sub hiss swell synth_riff synth_bass#1 synth_pad"
  bars "9-10  riff_l riff_r bass_pulse bass_sub hiss synth_riff synth_bass#1 synth_pad"
  bars "10-11  riff_l riff_r bass_pulse bass_sub hiss tom_hi tom_lo roll swell synth_riff synth_bass#1"
  bars "11-12  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 crash impact synth_riff synth_bass#1"
  bars "12-13  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_bass#1"
  bars "13-14  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_bass#1"
  bars "14-15  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_bass#1"
  bars "15-16  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 crash synth_riff synth_bass#1"
  bars "16-17  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_bass#1"
  bars "17-18  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_bass#1"
  bars "18-19  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_bass#1"
  bars "19-20  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 tom_hi tom_lo roll synth_riff synth_bass#1"
  bars "20-21  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 crash synth_riff synth_riff_hi synth_bass#1"
  bars "21-22  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "22-23  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "23-24  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 roll swell synth_riff synth_riff_hi synth_bass#1"
  bars "24-25  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 crash synth_riff synth_riff_hi synth_bass#1"
  bars "25-26  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "26-27  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 tom_hi tom_lo synth_riff synth_riff_hi synth_bass#1"
  bars "27-28  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 roll swell synth_riff synth_riff_hi synth_bass#1"
  bars "28-29  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 crash synth_riff synth_riff_hi synth_bass#1"
  bars "29-30  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "30-31  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "31-32  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 roll swell synth_riff synth_riff_hi synth_bass#1"
  bars "32-33  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 crash synth_riff synth_riff_hi synth_bass#1"
  bars "33-34  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "34-35  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 tom_hi tom_lo synth_riff synth_riff_hi synth_bass#1"
  bars "35-36  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 roll swell synth_riff synth_riff_hi synth_bass#1"
  bars "36-37  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r crash synth_riff synth_bass#1"
  bars "37-38  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r synth_riff synth_bass#1"
  bars "38-39  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r synth_riff synth_bass#1"
  bars "39-40  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r synth_riff synth_bass#1"
  bars "40-41  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r crash synth_riff synth_bass#1"
  bars "41-42  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r synth_riff synth_bass#1"
  bars "42-43  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r synth_riff synth_bass#1"
  bars "43-44  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r synth_riff synth_bass#1"
  bars "44-45  kick#1 snare#1 hat bass_pulse bass#1 bass_sub#1 riff_l riff_r chug_l chug_r roll tom_lo swell synth_riff synth_bass#1"
  bars "45-46  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 crash synth_riff synth_riff_hi synth_bass#1"
  bars "46-47  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "47-48  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "48-49  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 roll swell synth_riff synth_riff_hi synth_bass#1"
  bars "49-50  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 crash synth_riff synth_riff_hi synth_bass#1"
  bars "50-51  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "51-52  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 synth_riff synth_riff_hi synth_bass#1"
  bars "52-53  kick#1 snare#1 hat openhat bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 roll swell synth_riff synth_riff_hi synth_bass#1"
  bars "53-54  kick#1 snare#1 crash bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 impact synth_riff synth_bass#1"
  bars "54-55  tom_hi tom_lo roll snare#2 riff_l riff_r swell hiss synth_riff"
  bars "55-56  kick#1 snare#1 crash bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 impact synth_riff synth_bass#1"
  bars "56-57  tom_hi tom_lo roll snare#2 riff_l riff_r swell hiss synth_riff"
  bars "57-58  kick#1 snare#1 crash bass#1 bass_sub#1 riff_l riff_r chug_l chug_r power_l#1 power_r#1 impact synth_riff synth_bass#1"
  bars "58-59  tom_hi tom_lo roll snare#2 riff_l riff_r swell hiss synth_riff"
  bars "59-60  tom_hi tom_lo roll snare#1 swell impact riff_l riff_r synth_riff"
  bars "60-61  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r crash impact synth_riff synth_bass#2 synth_arp_br"
  bars "61-62  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "62-63  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "63-64  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "64-65  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r crash synth_riff synth_bass#2 synth_arp_br"
  bars "65-66  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "66-67  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "67-68  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r roll tom_hi tom_lo swell synth_riff synth_bass#2 synth_arp_br"
  bars "68-69  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r crash impact synth_riff synth_bass#2 synth_arp_br"
  bars "69-70  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "70-71  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "71-72  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "72-73  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r crash synth_riff synth_bass#2 synth_arp_br"
  bars "73-74  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "74-75  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "75-76  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r roll tom_hi tom_lo swell synth_riff synth_bass#2 synth_arp_br"
  bars "76-77  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r crash impact synth_riff synth_bass#2 synth_arp_br"
  bars "77-78  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "78-79  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "79-80  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "80-81  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r crash synth_riff synth_bass#2 synth_arp_br"
  bars "81-82  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "82-83  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r synth_riff synth_bass#2 synth_arp_br"
  bars "83-84  kick#1 snare#1 hat openhat bass#2 bass_sub#2 power_l#2 power_r#2 riff_l riff_r chug_l chug_r roll tom_hi tom_lo swell synth_riff synth_bass#2 synth_arp_br"
  bars "84-85  clean_l clean_r hiss riff_l riff_r swell synth_riff synth_arp synth_pad"
  bars "85-86  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "86-87  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "87-88  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "88-89  clean_l clean_r hiss riff_l riff_r swell synth_riff synth_arp synth_pad"
  bars "89-90  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "90-91  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "91-92  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "92-93  clean_l clean_r hiss riff_l riff_r swell synth_riff synth_arp synth_pad"
  bars "93-94  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "94-95  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "95-96  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "96-97  clean_l clean_r hiss riff_l riff_r swell synth_riff synth_arp synth_pad"
  bars "97-98  clean_l clean_r hiss riff_l riff_r synth_riff synth_arp synth_pad"
  bars "98-99  clean_l clean_r hiss riff_l riff_r bass_sub#1 kick#1 hat synth_riff synth_arp synth_pad"
  bars "99-100  clean_l clean_r hiss riff_l riff_r bass_sub#1 kick#1 hat bass#1 snare#1 tom_lo roll synth_riff synth_bass#1 synth_arp synth_pad"
  bars "100-101  clean_l clean_r hiss riff_l riff_r bass_sub#1 kick#1 hat bass#1 snare#1 tom_lo roll impact crash openhat synth_riff synth_bass#1 synth_arp synth_pad"
  bars "101-102  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r crash impact synth_riff synth_riff_hi synth_bass#3"
  bars "102-103  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "103-104  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "104-105  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r roll tom_hi tom_lo swell synth_riff synth_riff_hi synth_bass#3"
  bars "105-106  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r crash synth_riff synth_riff_hi synth_bass#3"
  bars "106-107  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "107-108  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "108-109  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r roll tom_hi tom_lo swell synth_riff synth_riff_hi synth_bass#3"
  bars "109-110  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r crash synth_riff synth_riff_hi synth_bass#3"
  bars "110-111  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "111-112  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "112-113  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r roll tom_hi tom_lo swell synth_riff synth_riff_hi synth_bass#3"
  bars "113-114  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r crash synth_riff synth_riff_hi synth_bass#3"
  bars "114-115  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "115-116  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "116-117  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r roll tom_hi tom_lo swell synth_riff synth_riff_hi synth_bass#3"
  bars "117-118  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r crash synth_riff synth_riff_hi synth_bass#3"
  bars "118-119  kick#2 snare#1 hat openhat bass#3 bass_sub#3 power_l#3 power_r#3 riff_l riff_r chug_l chug_r synth_riff synth_riff_hi synth_bass#3"
  bars "119-120  kick#1 snare#1 crash impact bass#1 bass_sub#1 chug_l chug_r riff_l riff_r power_l#1 power_r#1 synth_riff synth_bass#1"
  bars "120-121  crash hiss swell impact"
}

automate {
  bars "0-10  master gain 0.15 -> 0.23"
  bars "10-20  master gain 0.24 -> 0.27"
  bars "20-36  master gain 0.30 -> 0.32"
  bars "36-45  master gain 0.25 -> 0.27"
  bars "45-53  master gain 0.31 -> 0.33"
  bars "53-60  master gain 0.27 -> 0.26"
  bars "60-84  master gain 0.28 -> 0.30"
  bars "84-101  master gain 0.20 -> 0.28"
  bars "101-119  master gain 0.34 -> 0.37"
  bars "119-121  master gain 0.30 -> 0.11"
  bars "0-10  riff_l cutoff 700 -> 5000"
  bars "0-10  riff_r cutoff 700 -> 5000"
  bars "0-10  bass_pulse cutoff 420 -> 1300"
  bars "20-36  riff_l gain 0.85 -> 1.00"
  bars "20-36  riff_r gain 0.85 -> 1.00"
  bars "45-53  riff_l gain 0.88 -> 1.00"
  bars "45-53  riff_r gain 0.88 -> 1.00"
  bars "101-119  riff_l gain 0.92 -> 1.05"
  bars "101-119  riff_r gain 0.92 -> 1.05"
  bars "19-20  roll gain 0.10 -> 0.55"
  bars "23-24  roll gain 0.10 -> 0.45"
  bars "27-28  roll gain 0.10 -> 0.45"
  bars "31-32  roll gain 0.10 -> 0.45"
  bars "35-36  roll gain 0.10 -> 0.55"
  bars "44-45  roll gain 0.10 -> 0.50"
  bars "48-49  roll gain 0.10 -> 0.40"
  bars "52-53  roll gain 0.10 -> 0.55"
  bars "57-58  roll gain 0.15 -> 0.55"
  bars "59-60  roll gain 0.15 -> 0.65"
  bars "67-68  roll gain 0.10 -> 0.50"
  bars "75-76  roll gain 0.10 -> 0.50"
  bars "83-84  roll gain 0.10 -> 0.55"
  bars "99-101  roll gain 0.10 -> 0.60"
  bars "104-105  roll gain 0.10 -> 0.45"
  bars "108-109  roll gain 0.10 -> 0.45"
  bars "112-113  roll gain 0.10 -> 0.45"
  bars "116-117  roll gain 0.10 -> 0.50"
  bars "118-119  roll gain 0.12 -> 0.60"
  bars "9-11  swell gain 0.25 -> 0.55"
  bars "34-36  swell gain 0.25 -> 0.55"
  bars "51-53  swell gain 0.25 -> 0.55"
  bars "58-60  swell gain 0.25 -> 0.55"
  bars "66-68  swell gain 0.25 -> 0.50"
  bars "82-84  swell gain 0.25 -> 0.55"
  bars "98-101  swell gain 0.30 -> 0.62"
  bars "116-119  swell gain 0.30 -> 0.60"
  bars "0-8  hiss gain 0.18 -> 0.30"
  bars "84-101  hiss gain 0.30 -> 0.42"
  bars "119-121  hiss gain 0.30 -> 0.45"
  bars "84-101  clean_l gain 0.70 -> 0.92"
  bars "84-101  clean_r gain 0.70 -> 0.92"
  bars "0-10  synth_riff cutoff 700 -> 3000"
  bars "0-10  synth_riff gain 0.32 -> 0.46"
  bars "84-101  synth_arp gain 0.30 -> 0.46"
  bars "84-101  synth_pad gain 0.18 -> 0.30"
  bars "101-119  synth_riff_hi gain 0.22 -> 0.38"
}

stage {
  shader tunnel
  palette ember
  speed 1.2
  zoom <- 1.05 + kick.hit * 0.4
  glow <- 0.5 + riff_l.amp * 0.4
}