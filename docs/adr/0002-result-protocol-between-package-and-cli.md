# ADR-0002: パッケージとCLIのあいだで結果を受け渡す方法

- Status: Accepted
- Date: 2026-12-11

## 背景

テストの宣言は Typst の文書の中に書かれ、実行するのは Typst コンパイラである。CLI には、コンパイラに何を実行させるかを伝え、実行の結果を受け取る手段が要る。PRD 22節は、この受け渡しの方法を Phase 0 で決めるとしていた。

## 決定

### CLI からパッケージへ

`sys.inputs` の2つのキーで伝える。

| キー | 値 | パッケージの動作 |
|---|---|---|
| `typstest` | 未指定 | 通常の文書生成。`test` と `test-document` の本体を評価しない。`check` は評価し、違反をコンパイルエラーにする。 |
| `typstest` | `test` | 本体を評価し、結果を文書に置く。 |
| `typstest` | `list` | 本体を評価せず、宣言だけを文書に置く。 |
| `typstest-only` | 宣言の名前 | `test` のとき、その名前の宣言だけを評価する。 |

### パッケージから CLI へ

文書には、宣言1件につき、`<typstest-result>` のラベルを付けた `metadata` を1つ置く。CLI はコンパイル後の文書からこのラベルの要素を集める。値は次のフィールドを持つ辞書である。

| フィールド | 内容 |
|---|---|
| `kind` | `unit` / `document` / `check` |
| `name` | 宣言の名前 |
| `assertions` | アサーションの結果の配列。`list` のときはない。 |
| `body` | 本体の関数そのもの |

アサーションの結果1件は、`kind`・`passed`・`expected`・`actual` を持つ。`expected` と `actual` は `repr` で文字列にした値である。

### 本体のソース位置

CLI は `body` の関数の値から、本体が書かれたファイル・行・列を読む。パッケージは位置を文字列にして渡さない。

位置を読めるのは、コンパイラを Rust のライブラリとして呼んだときだけである。`typst` コマンドで結果を JSON に出すと、`body` は `(..) => ..` という文字列になり、位置は失われる。

## 確かめたこと

- `poc/tests/phase0.rs` の `test_body_runs_only_in_test_mode`、`results_are_transported_as_metadata`、`normal_mode_emits_no_results`、`tests_can_be_listed_without_running_and_run_one_at_a_time`
- `poc/tests/compiler.rs` の `each_result_carries_the_location_of_its_body_in_the_user_file`、`check_and_document_test_carry_locations_too`、`location_of_a_named_body_points_to_where_it_is_defined`

## 決めていないこと

- モジュールの `test-` 関数の結果を、Rust のライブラリ経由で受け取る方法。試作は `typst eval` で `run-module` を呼んでおり、`metadata` を使っていない。
- PRD 7.4節が挙げる、アサーションごとのメッセージとソース位置。試作が返す位置は、宣言ごとに1つである。
- PRD 11.2節のテストIDの形式。

## 採らなかった案

- 位置をパッケージの側で文字列にして渡す案。Typst の関数は、自分が書かれた位置を Typst のコードから読めない。
- 結果をファイルに書き出す案。Typst の文書はファイルに書き込めない。
