#import "@preview/typstest:0.1.0": test, expect

#let power(v, i) = v * i

#test("calculate-power", () => (
  expect.eq(power(24, 2), 48),
  expect.eq(power(12, 3), 36),
))

#test("wrong-power", () => expect.eq(power(2, 2), 5))
