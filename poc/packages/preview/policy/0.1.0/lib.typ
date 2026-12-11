#import "@preview/typstest:0.1.0": expect
#let at-most-ten-headings() = expect.le(query(heading).len(), 10)
