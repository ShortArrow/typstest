#import "@preview/typstest:0.1.0": test, test-document, check, expect
#set page(width: 120mm, height: 80mm)
= Title

First paragraph of the body text.

Second paragraph #check("inline", () => expect.eq(1, 1)) continues here.

Third paragraph.
