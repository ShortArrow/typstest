#import "@preview/typstest:0.1.0": test, expect

#test("keyword-named", () => (
  expect.is-true(true),
  expect.is-true(1),
  expect.is-false(false),
  expect.is-false(none),
  expect.is-none(none),
  expect.is-none(0),
))
