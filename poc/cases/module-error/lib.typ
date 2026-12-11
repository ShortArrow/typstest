#import "@preview/typstest:0.1.0": expect, test-document

#let test-good() = expect.eq(1, 1)
#let test-boom() = panic("fatal error in module test")
