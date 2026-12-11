#import "@preview/typstest:0.1.0": check, expect
#let sampling-rate = 500
Body.
#check("sampling-rate", () => expect.ge(sampling-rate, 1000))
#check("channels", () => expect.eq(2, 4))
