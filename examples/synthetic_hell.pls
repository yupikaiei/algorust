# synthetic_hell — real instruments, real death-metal vocals
#
# Every sound in this patch is a recorded performance, not a synthesizer:
#   drums   Karoryfer "Big Rusty Drums" (CC0) — real kit, close mics
#   guitar  FreePats "Electric Guitar FSBS dist1" (CC0) — real distorted E2 / E4 notes,
#           sequenced as power-chord chugs and a lead solo
#   bass    FreePats "Picked Electric Bass YR" (CC0) — real picked E1 note
#   vocals  Karoryfer "272 Merry Orks" (CC0) — real female death-metal phrases/growls,
#           plus OpenGameArt "Male Grunt/Yelling sounds" by HaelDB (CC0) — real screams
# Sources, licences and edits: samples/metal/CREDITS.md
#
# 128 bpm, E minor, 96 bars (3:00). Written as an arrangement, not a loop:
# intro · verse · pre-chorus · chorus · half-time breakdown · guitar solo · final chorus · outro.
# The phrases are one-shots recorded at 128 bpm, placed on bar lines with 96-step patterns.

title "Synthetic Hell"
bpm 128
seed 666
swing 0.5
master 0.42
glue 0.42
ceiling 0.95
eq_low 0.5
eq_high 4.0
scale minor
root 82.41
delay_sync 0.75
ir "samples/iron/hall_ir.wav"

# ---------------------------------------------------------------- real drums
track kick {
  sample "samples/metal/kick_1.wav"
  sample "samples/metal/kick_2.wav"
  sample "samples/metal/kick_3.wav"
  seq "x.x.x.x.x.x.x.x."
  seq "x.xx.x.x.x.xx.x."
  seq "x.......x...x..."
  seq "xxxxxxxxxxxxxxxx"
  step 1/16
  gain 1.05
  pump 1
  comp 0.45
  eq_low 1.5
  reverb 0.03
}

track snare {
  sample "samples/metal/snare_1.wav"
  sample "samples/metal/snare_2.wav"
  sample "samples/metal/snare_3.wav"
  seq "....x.......x..."
  seq "........x......."
  step 1/16
  gain 2.2
  pan 0.03
  comp 0.5
  eq_low 0.5
  eq_high 4.0
  reverb 0.2
  conv 0.08
}

track hat {
  sample "samples/metal/hihat_1.wav"
  sample "samples/metal/hihat_2.wav"
  sample "samples/metal/hihat_3.wav"
  seq "x.x.x.x.x.x.x.x."
  seq "xxxxxxxxxxxxxxxx"
  step 1/16
  gain 1.8
  pan 0.25
  comp 0.25
  eq_high 4.0
  reverb 0.05
}

track openhat {
  sample "samples/metal/openhat_1.wav"
  sample "samples/metal/openhat_2.wav"
  seq "..x...x...x...x."
  step 1/16
  gain 2.2
  pan -0.25
  comp 0.25
  eq_high 3.5
  reverb 0.08
}

track crash {
  sample "samples/metal/crash_1.wav"
  sample "samples/metal/crash_2.wav"
  seq "x.......x.......x.......x.......x.......x.......x.......x...x...x.......x.......x.......x....x.x"
  step 1/1
  gain 1.6
  comp 0.25
  eq_high 3.0
  reverb 0.25
  conv 0.08
}

track tom_hi {
  sample "samples/metal/tom_hi_1.wav"
  sample "samples/metal/tom_hi_2.wav"
  seq "x.x.x.x........."
  step 1/16
  gain 1.2
  pan 0.18
  reverb 0.18
  conv 0.06
}

track tom_lo {
  sample "samples/metal/tom_lo_1.wav"
  sample "samples/metal/tom_lo_2.wav"
  seq "........x.x.x.x."
  step 1/16
  gain 1.2
  pan -0.18
  reverb 0.18
  conv 0.06
}

track gtr_l {
  sample "samples/metal/gtr_rhythm_1.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  chord pow
  seq "xx.xx.xx.xx.xx.xxx.xx.xx.xx.xx.x"
  seq "x.xx.xxxx.xx.xxxx.xx.xxxx.xx.xxx"
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  seq "xx.xx.xx.xx.xx.xxx.xx.xx.xx.xx.x"
  notes "0 0 . 0 0 . 0 0 . 2 2 . 3 3 . 3 0 0 . 0 0 . 0 0 . 6 6 . 3 3 . 3"
  notes "0 . 0 0 . 0 0 0 2 . 2 2 . 2 2 2 6 . 6 6 . 6 6 6 3 . 3 3 . 3 3 3"
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 3 . 3 . 3 . 3 ."
  notes "0 0 . 0 0 . 0 0 . 2 2 . 3 3 . 3 0 0 . 0 5 . 5 5 . 6 6 . 3 3 . 3"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.09
  sustain 0.15
  release 0.03
  gain 1.05
  pan -0.55
  drive 0.25
  comp 0.45
  eq_low 0.5
  eq_high 4.0
  duck 0.1
  conv 0.03
}

track gtr_r {
  sample "samples/metal/gtr_rhythm_3.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  chord pow
  seq "xx.xx.xx.xx.xx.xxx.xx.xx.xx.xx.x"
  seq "x.xx.xxxx.xx.xxxx.xx.xxxx.xx.xxx"
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  seq "xx.xx.xx.xx.xx.xxx.xx.xx.xx.xx.x"
  notes "0 0 . 0 0 . 0 0 . 2 2 . 3 3 . 3 0 0 . 0 0 . 0 0 . 6 6 . 3 3 . 3"
  notes "0 . 0 0 . 0 0 0 2 . 2 2 . 2 2 2 6 . 6 6 . 6 6 6 3 . 3 3 . 3 3 3"
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 3 . 3 . 3 . 3 ."
  notes "0 0 . 0 0 . 0 0 . 2 2 . 3 3 . 3 0 0 . 0 5 . 5 5 . 6 6 . 3 3 . 3"
  step 1/16
  len 1/16
  attack 0.001
  decay 0.09
  sustain 0.15
  release 0.03
  gain 1.05
  pan 0.55
  drive 0.25
  comp 0.45
  eq_low 0.5
  eq_high 4.0
  duck 0.1
  conv 0.03
}

track gtr_power {
  sample "samples/metal/gtr_rhythm_1.wav"
  sample "samples/metal/gtr_rhythm_2.wav"
  sample "samples/metal/gtr_rhythm_3.wav"
  chord pow
  seq "x...x...x...x..."
  notes "0 . . . 2 . . . 6 . . . 3 . . ."
  step 1/16
  len 1/4
  attack 0.002
  decay 0.22
  sustain 0.5
  release 0.14
  gain 1.0
  drive 0.2
  comp 0.4
  eq_low 0.5
  eq_high 3.5
  duck 0.06
  conv 0.07
  reverb 0.05
}

track gtr_lead {
  sample "samples/metal/gtr_lead_1.wav"
  sample "samples/metal/gtr_lead_2.wav"
  seq "x.xxx.xxx.x.x.x.x.xxx.xxx.x.x..."
  notes "7 . 7 8 9 . 8 7 5 . 4 . 3 . 4 . 2 . 3 4 5 . 4 3 2 . 1 . 0 . . ."
  step 1/8
  len 1/4
  attack 0.001
  decay 0.25
  sustain 0.55
  release 0.12
  gain 0.85
  pan 0.08
  drive 0.15
  comp 0.35
  eq_high 3.5
  delay 0.25
  reverb 0.22
  conv 0.12
}

track bass {
  sample "samples/metal/bass_1.wav"
  seq "xx.xx.xx.xx.xx.xxx.xx.xx.xx.xx.x"
  seq "x.xx.xxxx.xx.xxxx.xx.xxxx.xx.xxx"
  seq "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x."
  seq "xx.xx.xx.xx.xx.xxx.xx.xx.xx.xx.x"
  notes "0 0 . 0 0 . 0 0 . 2 2 . 3 3 . 3 0 0 . 0 0 . 0 0 . 6 6 . 3 3 . 3"
  notes "0 . 0 0 . 0 0 0 2 . 2 2 . 2 2 2 6 . 6 6 . 6 6 6 3 . 3 3 . 3 3 3"
  notes "0 . 0 . 0 . 0 . 0 . 0 . 0 . 0 . 5 . 5 . 5 . 5 . 3 . 3 . 3 . 3 ."
  notes "0 0 . 0 0 . 0 0 . 2 2 . 3 3 . 3 0 0 . 0 5 . 5 5 . 6 6 . 3 3 . 3"
  step 1/16
  len 1/8
  attack 0.002
  decay 0.1
  sustain 0.45
  release 0.05
  gain 0.62
  drive 0.35
  comp 0.45
  eq_low 1.0
  eq_high 0.5
  duck 0.12
  conv 0.03
}

# ------------------------------------------------------- real vocal phrases

track vox_humans {
  sample "samples/metal/vox_the_humans_are_coming.wav"
  seq "....x..........................................................................................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_go {
  sample "samples/metal/vox_go.wav"
  seq ".......x....................................................x................................x.."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_herewego {
  sample "samples/metal/vox_here_we_go.wav"
  seq "........x.............................................................x........................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_light {
  sample "samples/metal/vox_light_it_up.wav"
  seq "................x..............................................................................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_ready {
  sample "samples/metal/vox_are_you_ready.wav"
  seq "........................x......................................................................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_readythis {
  sample "samples/metal/vox_are_you_ready_for_this.wav"
  seq "............................x..................................................................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_outsiders {
  sample "samples/metal/vox_well_exterminate_the_outsiders.wav"
  seq "................................x.......................................x......................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_rotting {
  sample "samples/metal/vox_rotting_in_synthetic_hell.wav"
  seq "....................................x.......................................x..................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_stopping {
  sample "samples/metal/vox_you_aint_stopping_us_now.wav"
  seq "........................................x.......................................x..............."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_beginning {
  sample "samples/metal/vox_its_only_the_beginning.wav"
  seq "............................................x.......................................x.....x....."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_hell {
  sample "samples/metal/vox_hell_yeah.wav"
  seq "................................................x.......................................x......."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_noise {
  sample "samples/metal/vox_bring_the_noise.wav"
  seq "..................................................x............................................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_letsgo {
  sample "samples/metal/vox_lets_go.wav"
  seq "....................................................x..........................................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_turnitup {
  sample "samples/metal/vox_turn_it_up.wav"
  seq "......................................................x........................................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_tenfour {
  sample "samples/metal/vox_one_two_three_four.wav"
  seq "........................................................x......................................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
  delay 0.07
}

track vox_likeitloud {
  sample "samples/metal/vox_like_it_loud.wav"
  seq "..................................................................x............................."
  notes "0"
  step 1/1
  gain 2.4
  comp 0.4
  eq_low -2.5
  eq_high 2.5
  reverb 0.18
  conv 0.10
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
  seq "..........x...x.....x.x...x...................................x.....x..........................."
  notes "0"
  step 1/1
  gain 1.4
  comp 0.4
  eq_low -2.0
  eq_high 2.5
  reverb 0.25
  conv 0.1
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
  comp 0.35
  eq_low -1.5
  reverb 0.22
  conv 0.12
}

arrange {
  # intro — 8 bars: the band establishes E; voices arrive at bar 4, "go" at bar 7
  bars "0-4  kick#1 snare#1 hat#1 crash gtr_l#1 gtr_r#1 bass#1 vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "4-7  crash kick#1 snare#1 hat#1 gtr_l#1 gtr_r#1 bass#1 vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "7-8  crash kick#4 snare#1 hat#1 gtr_l#1 gtr_r#1 bass#1 tom_hi tom_lo vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  # verse 1 — 16 bars, chug riff, male screams and growls
  bars "8-12  kick#1 snare#1 hat#1 crash gtr_l#1 gtr_r#1 bass#1 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "12-16  crash kick#1 snare#1 hat#1 gtr_l#1 gtr_r#1 bass#1 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "16-20  crash kick#1 snare#1 hat#1 gtr_l#1 gtr_r#1 bass#1 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "20-23  crash kick#1 snare#1 hat#1 gtr_l#1 gtr_r#1 bass#1 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "23-24  crash kick#4 snare#1 hat#1 gtr_l#1 gtr_r#1 bass#1 tom_hi tom_lo vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  # pre-chorus — "are you ready" / "are you ready for this"; the chorus riff opens up
  bars "24-28  kick#1 snare#1 hat#1 crash gtr_l#1 gtr_r#1 bass#1 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "28-31  crash kick#1 snare#1 hat#2 gtr_l#2 gtr_r#2 bass#2 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "31-32  crash kick#4 snare#1 hat#2 gtr_l#2 gtr_r#2 bass#2 gtr_power openhat tom_hi tom_lo vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  # chorus 1 — open power chords E-G-D-A, four real death-metal phrase lines
  bars "32-40  kick#2 snare#1 hat#2 openhat crash gtr_l#2 gtr_r#2 gtr_power bass#2 vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "40-47  crash kick#2 snare#1 hat#2 openhat gtr_l#2 gtr_r#2 gtr_power bass#2 vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "47-48  crash kick#4 snare#1 hat#2 gtr_l#2 gtr_r#2 gtr_power bass#2 tom_hi tom_lo vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  # breakdown — half-time snare on 3, heavy E-C-A riff, call-and-response shouts
  bars "48-56  kick#3 snare#2 crash gtr_l#3 gtr_r#3 bass#3 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "56-59  crash kick#3 snare#2 gtr_l#3 gtr_r#3 bass#3 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "59-60  crash kick#4 snare#1 gtr_l#3 gtr_r#3 bass#3 growl tom_hi tom_lo vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  # solo — real recorded E4 guitar lead over the full band
  bars "60-68  kick#2 snare#1 hat#2 openhat crash gtr_l#4 gtr_r#4 bass#4 gtr_lead vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "68-71  crash kick#2 snare#1 hat#2 openhat gtr_l#4 gtr_r#4 bass#4 gtr_lead vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "71-72  crash kick#4 snare#1 hat#2 gtr_l#4 gtr_r#4 bass#4 gtr_lead tom_hi tom_lo vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  # final chorus — everything, four phrase lines again
  bars "72-80  kick#2 snare#1 hat#2 openhat crash gtr_l#2 gtr_r#2 gtr_power bass#2 vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "80-87  crash kick#2 snare#1 hat#2 openhat gtr_l#2 gtr_r#2 gtr_power bass#2 vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "87-88  crash kick#4 snare#1 hat#2 gtr_l#2 gtr_r#2 gtr_power bass#2 tom_hi tom_lo vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  # outro — half-time riff, final "go", closing crash and tom fill
  bars "88-90  kick#3 snare#2 crash gtr_l#3 gtr_r#3 bass#3 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "90-93  crash kick#3 snare#2 gtr_l#3 gtr_r#3 bass#3 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "93-95  crash kick#3 snare#2 gtr_l#3 gtr_r#3 bass#3 growl vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
  bars "95-96  kick#4 snare#1 gtr_l#3 gtr_r#3 bass#3 crash tom_hi tom_lo vox_humans vox_go vox_herewego vox_light vox_ready vox_readythis vox_outsiders vox_rotting vox_stopping vox_beginning vox_hell vox_noise vox_letsgo vox_turnitup vox_tenfour vox_likeitloud yell"
}

# ---------------------------------------------------------------- automation
# Section dynamics and fader rides (master gain is the whole-mix fader).
automate {
  bars "0-8    master gain 0.30 -> 0.35"
  bars "8-24   master gain 0.36 -> 0.39"
  bars "24-28  master gain 0.39 -> 0.42"
  bars "28-32  master gain 0.42 -> 0.46"
  bars "32-48  master gain 0.49 -> 0.50"
  bars "48-60  master gain 0.40 -> 0.42"
  bars "60-72  master gain 0.45 -> 0.47"
  bars "72-88  master gain 0.51 -> 0.52"
  bars "88-96  master gain 0.43 -> 0.32"
}

# --------------------------------------------------------------- stage
stage {
  shader tunnel
  palette ember
  hue 0.03
  sat 0.9
  bright 0.7
  speed 1.0
  zoom 1.05
  warp <- 0.45 + bass.amp * 0.4
  glow 0.5
  grain 0.15
  flash <- kick.hit * 0.55
  spin 0
  size 1.0
  bloom <- 0.65 + gtr_l.amp * 0.35
  trails 0.35
  glitch 0.12
  aberration 0.35
  scan 0.12
  particles 0.45
  layer rings
  layer_mix 0.15
  overlay 0
}
