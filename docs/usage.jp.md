# typstest の使い方（設計案）

この文書は、typstest を使う人が何を書き、何を実行し、何を見るかを先に決めるための設計案である。CLI は未実装で、`typstest` コマンドの出力例はすべて案である。Typst パッケージ側の振る舞いのうち `poc/` で確かめたものは、末尾の「確かめた範囲」に挙げる。

要求の出どころは [PRD.jp.md](../PRD.jp.md)、API の名前を決めた理由は [ADR-0001](adr/0001-api-names-under-typst-language-constraints.md) にある。

## 使い方は3段階ある

| 段階 | 入れるもの | できること |
|---|---|---|
| 1 | Typst パッケージだけ | `check` による、ふだんのコンパイル時の検証 |
| 2 | パッケージと CLI | `test` と `test-document` の実行、結果の一覧 |
| 3 | CLI だけ | 既存の文書を書き換えずに行う Lint |

段階 1 だけで止めてもよい。段階 3 は段階 1・2 と独立していて、テストを1つも書いていない文書にも使える。

## 段階 1：コンパイル時に条件を確かめる

文書の先頭でパッケージを読み込み、確かめたい条件を `check` に渡す。

```typst
#import "@preview/typstest:0.1.0": check, expect

#let sampling-rate = 500

#check("sampling-rate", () => expect.ge(sampling-rate, 1000))
```

実行するのは、いつもの `typst compile` である。条件を満たさないと、コンパイルが失敗して PDF は作られない。

```text
$ typst compile main.typ
error: assertion failed: check `sampling-rate` failed: ge: expected 1000, actual 500
   ┌─ @preview/typstest:0.1.0/src/declare.typ:40:4
   │
   ...
  while calling `check` at main.typ:5:1
    check("sampling-rate", () => expect.ge(sampling-rate, 1000))
```

エラーの先頭が指すのはパッケージ内部の行で、利用者の書いた行は末尾の `while calling` に出る。これは Typst の仕様で、パッケージ側からは変えられない。

`check` は条件を満たすあいだ何も出力しない。`typst compile` で作られるページは、`check` を書く前と変わらない。段落の途中に書いても同じである。

## 段階 2：テストを書いて CLI で実行する

### テストを書く

`test` に名前と本体を渡す。本体はアサーションを返す関数である。

```typst
#import "@preview/typstest:0.1.0": test, expect

#let power(voltage, current) = voltage * current

#test("calculate-power", () => {
  expect.eq(power(24, 2), 48)
  expect.eq(power(12, 3), 36)
})

#test("wrong-power", () => expect.eq(power(2, 2), 5))

#test("zero-current", () => expect.eq(power(24, 0), 0))
```

アサーションが1つなら波括弧は要らない。複数あるときは、波括弧の中に1行ずつ並べるか、`(a, b)` のように配列で返す。

`typst compile` では、テストの本体は実行されない。本体の中の計算にかかる時間は、ふだんの文書生成には加わらない。

### 使えるアサーション

引数は「確かめる値、期待する値」の順である。

| アサーション | 成功する条件 | 試作にあるか |
|---|---|---|
| `expect.eq(actual, expected)` | 等しい | ある |
| `expect.ne(actual, expected)` | 等しくない | ある |
| `expect.gt` / `expect.ge` | より大きい / 以上 | `ge` だけある |
| `expect.lt` / `expect.le` | より小さい / 以下 | `le` だけある |
| `expect.is-true(value)` / `expect.is-false(value)` | `true` である / `false` である | ある |
| `expect.is-none(value)` | `none` である | ある |
| `expect.type(value, int)` | 型が一致する | ある |
| `expect.contains(collection, value)` | 要素を含む | ある |
| `expect.matches(value, regex(…))` | 正規表現に合う | ない |
| `expect.approx(actual, expected, tolerance: …)` | 差が許容範囲に収まる | ない |

### 実行する

```text
$ typstest test main.typ
typstest 0.1.0 (typst 0.15.1)

main.typ
  PASS calculate-power
  FAIL wrong-power
  PASS zero-current

FAIL wrong-power
  --> main.typ:10:22
  eq: expected 5, actual 4

Tests: 2 passed, 1 failed
```

- 終了コードは、すべて成功なら 0、1件でも失敗があれば 1 である。
- 位置は、テストの本体（`() =>` の `(`）を指す。
- `--filter power` を付けると、名前に `power` を含むテストだけを実行する。
- `typstest list main.typ` は、本体を実行せずにテストの名前だけを並べる。

CLI は Typst コンパイラを内蔵しており、文書のコンパイルにはそれを使う。手元の `typst` コマンドの版とは関係しないので、1行目に内蔵している版を出す。

### 文書の構造を確かめる

見出しや図表など、文書全体を見て確かめたいことは `test-document` に書く。本体の中で Typst の `query` が使える。

```typst
#import "@preview/typstest:0.1.0": test-document, expect

#test-document("required-sections", () => {
  let titles = query(heading).map(it => it.body)
  expect.contains(titles, [概要])
  expect.contains(titles, [試験方法])
})

= 概要
```

`query(heading)` のように文書全体を調べる式は、宣言より後ろの要素も拾う。この種の検証なら、宣言は文書のどこに置いても結果は同じである。

本体は宣言を書いた位置で評価される。そのため、位置に依存する式は置き場所で結果が変わる。次の表は、番号付きの見出しが1ページに1つずつ、計3つある文書での結果である。

| 本体の式 | 宣言が先頭 | 宣言が末尾（3ページ目） |
|---|---|---|
| `query(heading).len()` | 3 | 3 |
| `counter(heading).final()` | (3,) | (3,) |
| `here().page()` | 1 | 3 |
| `counter(heading).get()` | (0,) | (3,) |
| `query(selector(heading).before(here())).len()` | 0 | 3 |

文書全体について確かめるときは、`query(…)` と `.final()` を使う。

### `check` は CLI でも実行される

`typstest test` は `check` も実行する。このときは最初の違反で止まらず、すべての `check` の結果を並べる。

| 宣言 | `typst compile` | `typstest test` |
|---|---|---|
| `check` | 実行する。違反でコンパイル失敗 | 実行する。違反は FAIL として並ぶ |
| `test` | 実行しない | 実行する |
| `test-document` | 実行しない | 実行する |

### ライブラリの関数をテストする

パッケージやテンプレートの作者は、関数と同じファイルに `test-` で始まる関数を置く。

```typst
// lib.typ
#import "@preview/typstest:0.1.0": expect

#let power(v, i) = v * i

#let test-power() = {
  expect.eq(power(24, 2), 48)
  expect.eq(power(0, 2), 0)
}
```

```text
$ typstest test --module lib.typ
lib.typ
  PASS test-power
```

`lib.typ` を読み込んだ文書をコンパイルしても、`test-` 関数は呼ばれない。利用者の文書に出力が混ざることもない。

テストに数えるのは、モジュールの中で、名前が `test-` で始まる関数である。ほかのファイルで定義した関数も、`import` した後の名前が `test-` で始まれば数える。typstest の宣言用の関数（`test`、`test-document`、`check`）は、どんな名前で `import` していても数えない。

`--module` は、文書としてではなくモジュールとして扱うファイルを指す。PRD にはない引数で、この文書で足した案である。

## 段階 3：文書を書き換えずに Lint をかける

```text
$ typstest lint main.typ
warning[style.hardcoded-font]
  --> main.typ:3:12

error[document.unresolved-todo]
  --> design.typ:81:5
  Unresolved TODO found.

Lint: 1 warning, 1 error
```

Lint はソースを構文として読むだけで、コンパイルはしない。パッケージの `import` も要らない。`typstest explain document.unresolved-todo` で、ルールの説明と直し方を読める。

## プロジェクトとして使う

### 設定ファイルを作る

`typstest init` は、いまのディレクトリに `typstest.toml` を作る。

```toml
[project]
entrypoints = ["main.typ"]
test-modules = ["src/lib.typ"]
exclude = ["vendor/**"]

[lint.rules]
"document.unresolved-todo" = "deny"
"style.hardcoded-font" = "allow"

[execution]
offline = true
timeout-seconds = 60
```

### 引数を省いたときの対象

| コマンド | 引数なしで対象になるもの |
|---|---|
| `typstest test` | `entrypoints` の各文書と、`test-modules` の各モジュール |
| `typstest lint` | `entrypoints` の各文書と、そこから `import`・`include` で届くファイル。`exclude` に合うものは除く |
| `typstest check` | 上の2つの両方 |

コマンドラインでファイルや `--module` を渡すと、その実行に限って `entrypoints` と `test-modules` の代わりに使う。設定と足し合わせることはしない。

`typstest.toml` がないときは、ファイルを引数で渡す。引数もなければ終了コード 2 で止まる。

### CI で使う

`typstest check` は Lint、`check`、テストをまとめて実行する。

```text
$ typstest check --format json > report.json
```

| 終了コード | 意味 |
|---|---|
| 0 | すべて成功 |
| 1 | テストの失敗、Lint のエラー、または宣言の誤り（名前の重複など） |
| 2 | 設定・引数の誤り |
| 3 | Typst のコンパイルエラー |
| 4 | typstest 内部のエラー |

## うまくいかないとき

### テストの本体がエラーで止まる

本体の中で `panic` したり、存在しない変数を読んだりすると、Typst はコンパイル全体を止める。同じコンパイルで実行していたほかのテストの結果も取れなくなる。

そこで CLI は次の順で実行する。

1. 1回のコンパイルで、すべての宣言を実行する。
2. エラーで止まったら、本体を実行しないモードで宣言の名前を列挙する。
3. 宣言を1件ずつ、別々のコンパイルで実行する。

エラーで止まった宣言だけが `ERROR` になり、ほかは PASS か FAIL で報告される。

```text
  PASS good
  ERROR boom
    --> main.typ:4:15
    panicked with: "fatal error in test body"
```

PRD 10.6節は、テスト単位のコンパイル分離を将来の機能としている。上の手順はそれを MVP に前倒しする案である。

### 文書が収束しない

Typst は、文書が収束しなくても警告を出すだけで、終了コードは 0 のままである。`test-document` の結果もふつうに返ってくるが、その値は信用できない。

CLI はこの警告を検出し、その文書の `test-document` の結果を PASS・FAIL のまま出さずに `ERROR` へ置き換える。Typst の警告文も添える。パッケージだけを使っているときは、この置き換えは起きない。

### アサーションをテストの外に書いてしまう

```typst
#expect.eq(total, 100)
```

`test` にも `check` にも渡していないアサーションは、検証されない。結果の値がそのまま本文に印字される。CLI の Lint ルール `document.stray-assertion` で検出する。

### テストの名前が重なる

`include` で取り込んだファイルを含め、1つの文書の中に同じ名前の宣言が2つあると、`typstest test` はどちらも実行せず、エラーとして報告する。終了コードは 1 である。

## 確かめた範囲

`poc/` のテストで、Typst 0.15.1 に対して確かめてある。

- `check` の違反で `typst compile` が失敗し、上のエラー文が出る。
- `typst compile` では `test` と `test-document` の本体が実行されない。
- `typst compile` で作られるページの画像は、宣言を書いても変わらない。段落の途中に書いた `check` でも変わらない。
- 結果は名前・成否・期待値・実測値の組として取り出せる。
- 波括弧の中に並べたアサーションは、1件も失われない。
- `test-document` から、宣言より後ろの見出しが見える。
- `test-` 関数を列挙して、文書なしで実行できる。結果の形は `test` と同じで、関数ごとの位置も取れる。
- モジュールが `test-document` を `import` していても、それはテストに数えられない。`test` や `check` を `test-` で始まる別の名前で `import` していても同じである。
- ほかのファイルで定義した `test-` 関数を `import` すると、テストに数えられる。位置は定義したファイルを指す。
- エラーで止まる `test-` 関数も、列挙と1件ずつの実行で切り分けられる。
- 本体を実行せずに宣言の名前を列挙でき、1件ずつ実行できる。
- 未収束は警告として現れ、終了コードは 0 のままである。
- Typst コンパイラを Rust のライブラリとして呼び、ネットワークに接続せずに結果を集められる。
- 結果ごとに、本体が書かれたファイル・行・列を取り出せる。`test`、`test-document`、`check` のどれでも取れる。
- 本体が別のファイルやパッケージで定義された関数のとき、位置はその定義場所を指す。パッケージの中の位置は、プロジェクトのファイルと区別できる。
- エラーで止まる宣言の位置は、本体を実行しない列挙から取れる。1件ずつの実行で、止まる宣言とほかの宣言を切り分けられる。

次のことは、確かめた範囲の外にある。

- テストを実行するモードでは、段落の途中に置いた宣言があると、ページの画像がバイト単位では一致しなくなる。文字の位置は変わらない。独立した行に置いた宣言では一致する。
- CLI の出力、終了コード、`init`、`--filter`、`--module`、`list`、Lint、上に書いた実行の順序は未実装である。
