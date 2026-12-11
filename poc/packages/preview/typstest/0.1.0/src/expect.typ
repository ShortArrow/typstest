/// アサーションは失敗してもコンパイルを止めず、検証結果1件を入れた配列を返す。
///
/// 配列で返すのは、コードブロックの中に並べたアサーションを Typst が連結するためである。
/// 辞書どうしの連結は同じキーを上書きするので、辞書で返すと最後の1件しか残らない。

#let result(kind, passed, expected, actual) = ((
  kind: kind,
  passed: passed,
  expected: repr(expected),
  actual: repr(actual),
),)

#let eq(actual, expected) = result("eq", actual == expected, expected, actual)
#let ne(actual, expected) = result("ne", actual != expected, expected, actual)
#let ge(actual, expected) = result("ge", actual >= expected, expected, actual)
#let le(actual, expected) = result("le", actual <= expected, expected, actual)
#let contains(collection, value) = result("contains", value in collection, value, collection)
#let type(value, expected) = result("type", std.type(value) == expected, expected, std.type(value))
#let is-true(value) = result("is-true", value == true, true, value)
#let is-false(value) = result("is-false", value == false, false, value)
#let is-none(value) = result("is-none", value == none, none, value)
