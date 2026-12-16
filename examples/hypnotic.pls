# slow burn — dubby minimal, long delay, everything filtered

title "slow burn"
bpm 122
seed 4
swing 0.52
master 0.8
scale phrygian
root 55

inst dub {
  osc square
  cutoff 260
  res 0.55
  fenv 1.8
  attack 0.01
  decay 0.3
  sustain 0.15
  release 0.25
}

inst pad {
  osc supersaw
  unison 4
  detune 0.2
  cutoff 900
  res 0.15
  attack 0.8
  decay 1.0
  sustain 0.6
  release 1.2
}

track kick {
  euclid(4, 16)
  sound kick
  gain 0.9
}

track hat {
  seq "x...x...x...x..."
  sound hat
  gain 0.12
  pan -0.4
  reverb 0.3
}

track rim {
  euclid(3, 16, 2)
  sound rim
  gain 0.12
  pan 0.45
  delay 0.5
  chance 0.6
}

track bass {
  seq "x.......x...x..."
  notes "0 . 0 -1"
  inst dub
  gain 0.72
  delay 0.3
}

track pad {
  seq "x..............."
  notes "0"
  chord min
  inst pad
  gain 0.2
  reverb 0.9
  len 8
}

stage {
  shader rings
  palette ember
  hue <- 0.06 + pad.amp * 0.3
  zoom <- 1.0 + kick.hit * 0.25
  speed 0.6
  glow 0.7
  grain 0.2
  size 0.7
}
