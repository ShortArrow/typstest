#import "@preview/typstest:0.1.0": test, expect

#test("good", () => expect.eq(1, 1))
#test("boom", () => panic("fatal error in test body"))
