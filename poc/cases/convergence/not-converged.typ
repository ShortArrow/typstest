#import "@preview/typstest:0.1.0": test-document, expect

#let s = state("x", 0)
#context s.update(s.final() + 1)
#test-document("unstable", () => expect.eq(s.final(), 0))
