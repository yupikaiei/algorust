# broken glass — chopped breakbeat, 165 bpm, ringing rim shots

title "broken glass"
bpm 165
seed 21
swing 0.58
master 0.85
scale dorian
root 55

inst sub {
  osc sine
  cutoff 900
  res 0.2
  attack 0.003
  decay 0.2
  sustain 0.0
  release 0.12
  drive 0.6
}

inst chime {
  osc fm
  fm 2.0
  fmi 3.5
  cutoff 5200
  res 0.2
  attack 0.001
  decay 0.35
  sustain 0.0
  release 0.3
}

track kick {
  seq "x.....x...x....."
  sound kick
  gain 1.0
}

track snare {
  seq "....x.......x..x"
  sound snare
  gain 0.5
  pan -0.08
  reverb 0.22
}

track hat {
  seq "x.x.x.x.x.x.x.x."
  sound hat
  gain 0.22
  pan 0.3
  chance 0.85
}

track ohat {
  seq "......x.......x."
  sound openhat
  gain 0.18
  pan -0.25
  reverb 0.2
}

track rim {
  euclid(5, 16, 3)
  sound rim
  gain 0.18
  pan 0.18
  chance 0.7
}

track sub {
  seq "x...x...x.x...x."
  notes "0 -1 0 3 0"
  inst sub
  gain 0.8
}

track chime {
  seq "x.....x.....x..."
  notes "7 3 5"
  inst chime
  gain 0.2
  delay 0.35
  reverb 0.4
  pan -0.2
}

stage {
  shader bars
  palette ice
  hue <- 0.5 + chime.amp
  zoom 1.15
  speed 0.8
  glow 0.5
  flash <- snare.hit * 0.35
  spin <- sin(time * 0.2) * 0.6
}
