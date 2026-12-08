// Title cards for the demo video. Build with `typst compile slides.typ`

#let bg = rgb("#0f0832")
#let accent = rgb("#ff6fa8")
#let dim = rgb("#a9a3d6")

#set page(paper: "presentation-16-9", fill: bg, margin: 1.5cm)
#set text(fill: rgb("#fff3dd"), size: 22pt, font: "Futura")

// Title
#align(center + horizon)[
  #text(size: 60pt, weight: "bold", fill: accent)[Star Birbs at Brown]
  #v(0.3em)
  #text(fill: dim)[Chloe and Jason]
]

// Star Birds references, cropped by crop_refs.py
#page(margin: 1cm)[
  #grid(columns: (1fr,) * 4, rows: (1fr,) * 3, gutter: 0.4cm,
    ..range(12).map(n =>
      image("img/ref-" + str(n) + ".jpg", width: 100%, height: 100%, fit: "cover")))
]

// Credits
#align(horizon)[
  #text(size: 44pt, weight: "bold", fill: accent)[Credits]
  #v(0.5em)
  #grid(columns: (1fr, 1fr), align: top, gutter: 1cm,
    [
      #text(weight: "bold")[Chloe]
      #set text(fill: dim)
      #set par(leading: 0.8em)
      Procedural generation \
      Instanced rendering \
      Post-processing \
      HDR and bloom \
      Color grading
    ],
    [
      #text(weight: "bold")[Jason]
      #set text(fill: dim)
      #set par(leading: 0.8em)
      Shadow mapping \
      Toon shading \
      Cameras
      // \ Particles
    ],
  )
]
