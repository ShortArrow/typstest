# ADR-0001: Typstの言語仕様に合わせた公開APIの名前

- Status: Accepted
- Date: 2026-12-11

## 背景

PRDの初版は、文書テストを `test.document`、真偽値と `none` のアサーションを `expect.true` / `expect.false` / `expect.none` と書く案だった。Typst 0.15.1 では、この2つはどちらも書けない。

- ユーザー定義関数はフィールドを持てない。`test` を関数にすると `test.document` は `cannot access fields on user-defined functions` で失敗する。
- `true` / `false` / `none` はキーワードで、関数名として定義できない。モジュールのフィールドとして読むこともできない。

どちらも `poc/tests/phase0.rs` の `user_defined_function_cannot_have_fields` と `keyword_cannot_name_a_function_or_be_read_as_a_module_field` で確かめている。

## 決定

- 文書テストは `test-document` とする。同じ形に揃え、レイアウト検証は `test-layout`、スナップショットは `test-snapshot` とする。
- キーワードと衝突するアサーションは `expect.is-true` / `expect.is-false` / `expect.is-none` とする。
- `expect.type` はそのままの名前にする。組み込みの `type` と同名だが、モジュール内では `std.type` で組み込みを参照できる。

## 採らなかった案

- `test` をモジュールにして `test.unit` / `test.document` と書く案。`test.document` の表記は残るが、もっとも多く書かれる `#test("name", …)` が書けなくなる。
- `expect` を辞書にして `"none"` などを文字列キーで持たせる案。参照はできるが、呼び出しが `(expect.none)(value)` の形になり、ほかのアサーションと書き方が揃わない。
