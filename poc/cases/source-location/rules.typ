#import "@preview/typstest:0.1.0": expect

#let has-overview() = expect.contains(query(heading).map(it => it.body), [Overview])
