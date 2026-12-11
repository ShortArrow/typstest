#import "@preview/typstest:0.1.0": test-document
#import "@preview/policy:0.1.0": at-most-ten-headings
#import "rules.typ": has-overview

#test-document("from-package", at-most-ten-headings)
#test-document("from-project-file", has-overview)

= Overview
