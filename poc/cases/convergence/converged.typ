#import "@preview/typstest:0.1.0": test-document, expect

#let s = state("x", 0)
#s.update(1)
#test-document("stable", () => expect.eq(s.final(), 1))
