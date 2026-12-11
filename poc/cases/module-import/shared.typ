#import "@preview/typstest:0.1.0": expect

#let test-shared() = expect.eq(1, 1)
#let test-not-imported() = expect.eq(1, 2)
