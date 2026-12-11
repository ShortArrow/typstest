/// 実行モードは `sys.inputs` の `typstest` で決まる。
/// - 未指定: 通常の文書生成。`test` と `test-document` の本体は評価しない。
/// - `test`: 本体を評価し、結果を `<typstest-result>` 付きの `metadata` として文書に置く。
/// - `list`: 本体を評価せず、宣言の種別・名前・本体の関数だけを置く。
///
/// `typstest-only` に名前を渡すと、`test` モードでその名前の宣言だけを評価する。

#let mode = sys.inputs.at("typstest", default: "normal")
#let only = sys.inputs.at("typstest-only", default: none)

#let emit(value) = [#metadata(value)<typstest-result>]

/// 本体が返すのは、アサーションの配列か、それを `(a, b)` の形で並べた配列である。
#let assertions-of(returned) = returned.flatten()

/// `body` は関数のまま含める。CLI は関数の値から、本体が書かれたソース上の位置を読む。
#let listed(kind, name, body) = (kind: kind, name: name, body: body)

#let evaluated(kind, name, body) = (kind: kind, name: name, assertions: assertions-of(body()), body: body)

#let is-selected(name) = only == none or only == name

#let test(name, body) = {
  if mode == "list" { emit(listed("unit", name, body)) }
  if mode == "test" and is-selected(name) { emit(evaluated("unit", name, body)) }
}

/// 本体を文書コンテキストの中で評価するので、本体から `query` などを使える。
#let test-document(name, body) = {
  if mode == "list" { emit(listed("document", name, body)) }
  if mode == "test" and is-selected(name) { context emit(evaluated("document", name, body)) }
}

/// 通常の文書生成では違反をコンパイルエラーにし、`test` モードでは結果として置く。
#let check(name, body) = {
  if mode == "list" { emit(listed("check", name, body)) }
  if mode == "test" and is-selected(name) { emit(evaluated("check", name, body)) }
  if mode == "normal" {
    let violations = assertions-of(body())
      .filter(assertion => not assertion.passed)
      .map(assertion => assertion.kind + ": expected " + assertion.expected + ", actual " + assertion.actual)
    assert(violations.len() == 0, message: "check `" + name + "` failed: " + violations.join("; "))
  }
}

/// モジュールのトップレベルにある `test-*` 関数を実行し、結果の配列を返す。
#let run-module(module) = {
  dictionary(module)
    .pairs()
    .filter(((name, value)) => name.starts-with("test-") and type(value) == function)
    .map(((name, body)) => evaluated("unit", name, body))
}
