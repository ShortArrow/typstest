# ADR-0005: モジュールテストは、組み立てた文書の宣言として実行する

- Status: Accepted
- Date: 2026-12-11

## 背景

モジュールテストは、モジュールのトップレベルに書いた `test-` で始まる関数である。文書の中の宣言と違い、それを置く文書がない。ADR-0002 の受け渡しと ADR-0004 の切り分けは、どちらも文書に置かれた宣言を前提にしている。

試作の初めの版は、`typst eval` でモジュールの関数を呼び、戻り値として結果を受け取っていた。この経路では、本体の位置が取れない。宣言の列挙と1件だけの実行も、文書の中の宣言とは別の仕組みで作ることになる。

## 決定

### 実行の方法

CLI は、モジュールを読み込む文書を組み立て、それをコンパイルの入口にする。この文書はディスクに書かない。

```typst
#import "@preview/typstest:0.1.0": module-tests
#import "/lib.typ" as target
#module-tests(target)
```

パッケージの `module-tests` は、モジュールの `test-` 関数1つにつき、`test` の宣言を1つ置く。宣言の名前は関数の名前、本体はその関数である。

モジュールテストの結果は、文書の中の `test` と同じ形で、同じ経路を通る。本体の位置、列挙、1件だけの実行、エラーの切り分けは、ADR-0002 と ADR-0004 のものがそのまま使える。

### 何をテストに数えるか

モジュールの中で、名前が `test-` で始まる関数を数える。

Typst では、モジュールが `import` した名前も、そのモジュールの中の名前として見える。数えるかどうかは、この名前で決まる。

- ほかのファイルやパッケージで定義された関数も、モジュールの中での名前が `test-` で始まれば数える。
- typstest の宣言用の関数（`test`、`test-document`、`check`、`module-tests`）は数えない。`test-document` は名前が `test-` で始まるので、除かないとテストとして呼ばれる。モジュールがこれらを別の名前で `import` していても数えない。関数の値で見分けるためである。

## 確かめたこと

`poc/tests/compiler.rs` の次のテスト。

- `module_tests_are_collected_with_the_location_of_each_function`
- `a_typstest_function_imported_by_the_module_is_not_a_module_test`
- `module_tests_are_chosen_by_their_name_in_the_module_except_typstest_declarations`
- `a_panicking_module_test_is_located_by_listing_and_isolated_by_running_one_at_a_time`

## 決めていないこと

- 組み立てた文書が読み込む typstest のバージョン。試作は `0.1.0` に固定している。モジュールが別のバージョンを `import` していると、typstest 自身の関数を見分けられない。
- 引数が要る関数が `test-` で始まる名前を持つ場合の扱い。いまは引数なしで呼ばれ、コンパイルがエラーで止まる。ADR-0004 の手順で切り分ける対象になる。組み込みの関数に `test-` で始まる名前を付けた場合も同じである。
- typstest の関数から作った別の関数の扱い。`test-document.with("x")` や、`expect.eq` に付けた `test-` で始まる別名は、値で見分けられず、テストに数えられる。
- モジュールのパスの渡し方。試作はパスを文書の文字列にそのまま埋め込むので、`"` や `\` を含むパスを扱えない。
- 複数のモジュールを1回のコンパイルにまとめるか、モジュールごとにコンパイルするか。

## 採らなかった案

- 関数を `typst eval` で呼び、戻り値で結果を受け取る案。関数の値が JSON になる時点で位置が失われる。列挙と1件だけの実行も、文書の中の宣言とは別に作ることになる。
- モジュールの側に、テストを登録する呼び出しを書かせる案。モジュールを `import` しただけの文書に、宣言が混ざるおそれがある。
