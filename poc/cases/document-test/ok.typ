#import "@preview/typstest:0.1.0": test-document, expect

#test-document("required-sections", () => {
  let titles = query(heading).map(it => it.body)
  (
    expect.contains(titles, [Overview]),
    expect.contains(titles, [Design]),
  )
})

= Overview
= Design
