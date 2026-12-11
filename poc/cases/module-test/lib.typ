#import "@preview/typstest:0.1.0": expect

#let power(v, i) = v * i

#let test-power() = (
  expect.eq(power(24, 2), 48),
  expect.eq(power(0, 2), 0),
)

#let test-wrong() = expect.eq(power(2, 2), 5)

#let testimonial = "not a test"
