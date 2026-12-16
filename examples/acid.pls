# acid tunnel — rolling 303 bass, four-to-the-floor, hypnotic visuals
# try: algorust serve examples/acid.pls

title "acid tunnel"
bpm 132
seed 7
swing 0.54
master 0.85
scale minor
root 55

inst acid {
  osc saw
  cutoff 380
  res 0.72
  fenv 2.6
  drive 0.5
  attack 0.004
  decay 0.13
  sustain 0.2
  release 0.1
}

inst stab {
  osc supersaw
  unison 3
  detune 0.14
  cutoff 1800
  res 0.3
  attack 0.006
  decay 0.28
  sustain 0.0
  release 0.25
}

track kick {
  euclid(4, 16)
  sound kick
  gain 1.0
}

track hat {
  seq "..x...x...x...x."
  sound hat
  gain 0.3
  pan 0.22
}

track clap {
  euclid(2, 16, 4)
  sound clap
  gain 0.4
  reverb 0.35
}

track bass {
  seq "x.xxx.x.x.xxx.x."
  notes "0 0 -1 0 0 3 0 -1 0 5 3 0 0 -1 0 7"
  inst acid
  gain 0.7
}

track stab {
  seq "..x.......x....."
  notes "0 3 5 7"
  chord min
  inst stab
  gain 0.28
  reverb 0.5
  delay 0.25
}

track pad {
  seq "x..............."
  notes "0"
  chord maj7
  inst stab
  osc supersaw
  cutoff 1100
  gain 0.16
  reverb 0.8
  len 4
}

stage {
  shader tunnel
  palette ultraviolet
  hue <- 0.55 + bass.amp * 0.35
  zoom <- 1.0 + kick.hit * 0.45
  warp <- 0.4 + bass.amp * 1.2
  glow 0.6
  grain 0.12
  flash <- clap.hit * 0.25
}
