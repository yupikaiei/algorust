# rave signal — hard 4/4, supersaw stabs, strobe-driven visuals

title "rave signal"
bpm 150
seed 13
swing 0.5
master 0.9
scale minor
root 55

inst hoover {
  osc supersaw
  unison 5
  detune 0.22
  cutoff 2600
  res 0.25
  attack 0.004
  decay 0.22
  sustain 0.0
  release 0.18
  drive 0.4
}

inst lead {
  osc saw
  cutoff 3000
  res 0.4
  fenv 1.4
  attack 0.002
  decay 0.1
  sustain 0.3
  release 0.08
}

track kick {
  seq "xxxx"
  step 1/4
  sound kick
  gain 1.1
}

track hat {
  seq "xxxxxxxxxxxxxxxx"
  sound hat
  gain 0.22
  pan 0.28
  chance 0.9
}

track ohat {
  seq "....x.......x..."
  sound openhat
  gain 0.2
  pan -0.28
}

track clap {
  euclid(2, 16, 4)
  sound clap
  gain 0.5
  reverb 0.25
}

track bass {
  euclid(8, 16, 0)
  notes "0 0 0 0 0 0 0 0 3 3 3 3 -1 -1 -1 -1"
  osc square
  cutoff 420
  res 0.5
  fenv 1.2
  gain 0.6
}

track stab {
  seq "..x...x...x...x."
  notes "0 3 5 7"
  chord min
  inst hoover
  gain 0.32
  reverb 0.45
  delay 0.2
}

track lead {
  seq "x..x..x...x..x.."
  notes "7 10 12 10 7 5 3 5"
  inst lead
  gain 0.3
  delay 0.4
  reverb 0.3
  pan 0.1
}

stage {
  shader bulbs
  palette rave
  hue <- 0.85 + lead.amp * 0.3
  zoom <- 1.0 + kick.hit * 0.7
  speed 1.6
  warp <- 0.5 + stab.amp
  flash <- clap.hit * 0.5
  glow 0.55
  grain 0.1
  spin <- sin(time * 0.15)
}
