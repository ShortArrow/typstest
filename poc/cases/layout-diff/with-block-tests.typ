#import "@preview/typstest:0.1.0": test, test-document, check, expect
#set page(width: 120mm, height: 80mm)
= Title

First paragraph of the body text.

#test("unit", () => expect.eq(1, 1))

Second paragraph continues here.

#test-document("doc", () => expect.eq(query(heading).len(), 1))

Third paragraph.
