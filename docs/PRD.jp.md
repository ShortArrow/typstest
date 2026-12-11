# typstest — Product Requirements Document

| 項目 | 内容 |
|---|---|
| Product Name | typstest |
| Repository | typstest |
| CLI Command | `typstest` |
| Typst Package | `@preview/typstest` |
| Version | 0.1.0 |
| Status | Draft |
| Language | Rust / Typst |
| License | MIT OR Apache-2.0 |
| Category | Testing / Linting / Document Quality Assurance |
| Created | 2026-12-11 |

> Test your documents like you test your code.

## 1. 概要

typstestは、Typstで記述された文書、ライブラリ、テンプレートに対するテスト、静的解析、コンパイル時検証および品質管理を提供するOSSである。

Typstを単なる組版システムではなく、プログラマブルな文書記述言語として扱い、ソフトウェア開発におけるテスト駆動開発、静的解析、継続的インテグレーションの概念を文書開発に導入する。

typstestは以下の概念を統合する。

- Rustの組み込みユニットテスト
- Cargoのテストランナー
- Clippyの静的解析
- xUnitのアサーション
- Schema Validation
- Document as Code
- Policy as Code

Typstが文書をコードにするなら、typstestは文書品質をコードにする。

## 2. 背景と課題

### 2.1 文書の正当性

既存の文書作成システムにおいて、コンパイルの成功は文書の正当性を保証しない。

例えば、以下の問題は正常にコンパイルされた文書にも存在し得る。

- 必須章の欠落
- 図表番号の不整合
- 要求仕様に対する設計の欠落
- 要求仕様に対する試験項目の欠落
- 計算結果の誤り
- 用語の表記揺れ
- 組織標準への違反
- フォントや文字サイズの不統一
- 外部データの不整合
- ページ数制限への違反
- 未解決のTODO
- 改訂履歴の欠落

これらの検証は、一般的に人間によるレビューに依存している。

typstestが価値を置くのは、1つの文書を作るうえでの勘所を機械的に検証し、人間またはAIがレビューすべき点をあぶり出すことである。機械で確かめられることを機械に任せ、人間やAIによるレビューを判断が要る点に集める。組織標準への準拠は、その用途の1つである。

### 2.2 既存ツールの課題

Typstには既にアサーション、テストランナー、静的解析ツールが存在する。

| ツール | 主な役割 |
|---|---|
| Typst assert | 値や条件の検証 |
| Tytanic | ユニットテスト、回帰テスト |
| testyfy | アサーション、データ検証 |
| Tinymist | 言語サービス、Lint、テスト、カバレッジ |
| textlint | 自然言語の校正 |

しかし、文書内に記述された検証ルール、静的解析、文書構造、意味的な制約を一元的に管理する仕組みは十分に整備されていない。

typstestは既存ツールを全面的に置き換えるのではなく、文書品質保証という領域を中心に統合する。

## 3. プロダクトビジョン

### 3.1 Vision

すべての文書に、機械的に検証可能な品質要件を記述できるようにする。

### 3.2 Mission

Typst文書の正当性を、文書自身および外部から適用される品質ポリシーによって検証可能にする。

### 3.3 Design Principles

1. **Document as Code**

   文書とその品質要件を同一の開発プロセスで管理する。

2. **Native Typst Syntax**

   独自構文を導入せず、Typstの既存構文によってテストを記述する。

3. **Inline First**

   テストは対象となる関数、データ、文書要素の近傍に記述できる。

4. **Policy as Code**

   文書作成標準を再利用可能なコードとして定義する。

5. **Fail Early**

   問題を文書の納品時ではなく、編集時またはコンパイル時に検出する。

6. **Zero Visual Impact**

   テストコードは生成される文書の可視内容やレイアウトに影響を与えない。

7. **Compiler Compatibility**

   公式Typstコンパイラとの互換性を維持する。

8. **Offline First**

   検証処理はインターネット接続を前提としない。

9. **Deterministic**

   同一の入力、依存関係、実行環境および設定から再現可能な検証結果を得る。

10. **Progressive Adoption**

    Typstパッケージのみの利用から、CLI、CI/CDによる高度な品質管理まで段階的に導入できる。

11. **Review Focus**

    検証結果は、人間やAIによるレビューを置き換えるためではなく、レビューすべき点を示すために出す。

## 4. 対象ユーザー

| ユーザー | ユースケース |
|---|---|
| Typst利用者 | 文書の内容・構造の検証 |
| Typstパッケージ開発者 | 関数のユニットテスト |
| テンプレート開発者 | テンプレート利用時の制約検証 |
| ソフトウェアエンジニア | 要求仕様書、設計仕様書の管理 |
| システムエンジニア | 要求トレーサビリティの検証 |
| 研究者 | 論文、数式、実験データの検証 |
| 品質保証担当者 | 文書品質の自動検査 |
| 技術文書作成者 | 文書作成標準への準拠 |
| 組織・企業 | 品質ポリシーの共通化 |

## 5. プロダクト構成

typstestは以下のコンポーネントから構成する。

| コンポーネント | 責務 |
|---|---|
| typstest-package | Typst内で利用する公開API |
| typstest-core | テスト実行、診断、設定管理 |
| typstest-lint | 構文木ベースの静的解析 |
| typstest-compiler | Typstコンパイラ統合 |
| typstest-rules | 標準検証ルール |
| typstest-cli | CLIインターフェース |
| typstest-lsp | エディタ統合（将来） |

ユーザーはTypstパッケージ単体でも基本的なコンパイル時検証を利用できる。

CLIを追加することで静的解析、複数テストの実行、文書全体の検証、診断の集約、CI/CD連携を利用できる。

## 6. 検証モデル

typstestは検証対象に応じて、以下のレイヤーを定義する。

| Layer | Name | 検証対象 |
|---|---|---|
| L0 | Syntax | Typstソースコード |
| L1 | Evaluation | 関数、値、型 |
| L2 | Structure | 章、図表、ラベル |
| L3 | Semantics | 文書要素間の意味的関係 |
| L4 | Layout | コンパイル後の配置 |
| L5 | Policy | 組織固有の品質基準 |
| L6 | Regression | 過去の検証結果との差分 |

L0からL3を初期開発の中心とする。

L4以降については、公式コンパイラから取得可能な情報に基づき段階的に実装する。

## 7. 機能要求

### 7.1 インラインユニットテスト

**Requirement ID: FR-001**

**Priority: Must**

Typstソースコード内にテストを直接記述できること。

```typst
#import "@preview/typstest:0.1.0": test, expect

#let power(voltage, current) = {
  voltage * current
}

#test("calculate-power", () => (
  expect.eq(power(24, 2), 48),
  expect.eq(power(12, 3), 36),
))

#test("zero-current", () => (
  expect.eq(power(24, 0), 0),
))
```

テスト本体は遅延評価可能な関数として渡す。

通常のコンパイル時には、テスト本体を評価しない。

以下の条件を満たすこと。

- 通常の文書生成時にテストが実行されない。
- テストコードが文書に表示されない。
- テスト名によるフィルタリングが可能である。
- テスト結果を個別に取得できる。
- 複数のアサーションを集約できる。
- テストIDの重複を検出できる。

### 7.2 モジュール単位のテスト

**Requirement ID: FR-002**

**Priority: Must**

ライブラリやテンプレートの関数と同一ファイル内にテストを記述できること。

```typst
#import "@preview/typstest:0.1.0": expect

#let power(v, i) = v * i

#let test-power() = (
  expect.eq(power(24, 2), 48),
  expect.eq(power(0, 2), 0),
)
```

CLIは対象モジュールに定義されたテスト関数を検出し、通常の文書へのインポートとは独立して実行する。

MVPでは明示的に指定されたモジュールのトップレベルに定義された `test-*` 関数を対象とする。対象かどうかはモジュールの中での名前で決め、ほかのファイルから `import` した関数も含める。typstestの宣言用の関数（`test-document` など）は含めない（ADR-0005）。

ファイル名やディレクトリ名への強い依存を避ける。

インラインテストとモジュールテストは共通の結果形式を使用する。

### 7.3 コンパイル時アサーション

**Requirement ID: FR-003**

**Priority: Must**

テスト実行モードとは独立して、通常のTypstコンパイル時にも条件を検証できること。

```typst
#import "@preview/typstest:0.1.0": check, expect

#let sampling-rate = 1000

#check("sampling-rate", () =>
  expect.ge(sampling-rate, 1000)
)
```

条件違反時には公式Typstコンパイラのエラーとして扱う。

`test` と `check` は明確に区別する。

| API | 通常コンパイル | typstest実行 |
|---|---|---|
| `test` | スキップ | 実行 |
| `check` | 実行 | 実行 |
| `test-document` | スキップ | 実行 |

CLIによる実行時は、可能な限り即時停止を避け、複数の違反を集約する。

### 7.4 Assertion API

**Requirement ID: FR-004**

**Priority: Must**

以下の基本アサーションを提供する。

```typst
#expect.eq(actual, expected)
#expect.ne(actual, expected)

#expect.gt(actual, expected)
#expect.ge(actual, expected)
#expect.lt(actual, expected)
#expect.le(actual, expected)

#expect.is-true(condition)
#expect.is-false(condition)

#expect.is-none(value)
#expect.type(value, int)

#expect.contains(collection, value)
#expect.matches(value, regex("REQ-[0-9]+"))

#expect.approx(actual, expected, tolerance: 0.001)
```

各アサーションは原則として、即座にコンパイルを停止させるのではなく、構造化された検証結果を返す。戻り値は、検証結果1件を入れた配列とする（ADR-0003）。

検証結果には以下を含める。

- アサーション種別
- 成否
- 期待値
- 実測値
- メッセージ
- 取得可能な場合はソース位置

`check` は通常コンパイル時に、この検証結果をコンパイルエラーへ変換する。

任意のTypst実行時エラーの捕捉は、基本アサーションとは別の機能として扱う。

### 7.5 文書構造テスト

**Requirement ID: FR-005**

**Priority: Must**

コンパイルされた文書の構造を検証できること。

```typst
#import "@preview/typstest:0.1.0": test-document, expect

#test-document("required-sections", () => {
  let titles = query(heading).map(it => it.body)

  (
    expect.contains(titles, [概要]),
    expect.contains(titles, [要求仕様]),
    expect.contains(titles, [基本設計]),
    expect.contains(titles, [試験方法]),
  )
})
```

`test-document` は文書コンテキストを提供し、検証関数からTypstの `query` などを利用できるものとする。

検証対象は以下とする。

- 章の存在
- 章の順序
- 見出し階層
- 図表の存在
- キャプション
- ラベル
- 参考文献
- 文書内メタデータ
- 独自の文書要素

文書構造テストの評価結果は、Typstのレイアウト計算が収束した後に確定する。

### 7.6 静的解析

**Requirement ID: FR-006**

**Priority: Must**

Typstソースコードを構文木として解析し、コンパイルとは独立した検証を実施する。

想定する標準ルールは以下のとおり。

| Rule ID | 内容 |
|---|---|
| `code.unused-import` | 未使用インポート |
| `code.unused-variable` | 未使用変数 |
| `code.empty-function` | 空の関数 |
| `document.unresolved-todo` | 未解決TODO |
| `document.duplicate-label` | ラベルの重複 |
| `style.hardcoded-font` | フォントの直接指定 |
| `style.hardcoded-color` | 色の直接指定 |
| `content.forbidden-term` | 禁止用語 |
| `content.inconsistent-term` | 用語の不統一 |

静的に判定できない情報については、違反と断定しない。

既存のTinymist等で実装されている一般的なコードLintの再実装は優先しない。

初期実装は文書固有のLintを中心とする。

### 7.7 文書セマンティクス検証

**Requirement ID: FR-007**

**Priority: Should**

文書内に構造化された意味情報を埋め込み、要素間の関係を検証できること。

```typst
#import "@preview/typstest:0.1.0": mark

#mark("requirement", (
  id: "REQ-001",
))[
  データを1ms周期で取得すること。
]

#mark("design", (
  id: "DES-001",
  implements: ("REQ-001",),
))[
  リアルタイムスレッドによる周期処理を実装する。
]

#mark("testcase", (
  id: "TC-001",
  verifies: ("REQ-001",),
))[
  データ取得周期を測定する。
]
```

`mark` は対象コンテンツに、検証可能な意味情報を関連付ける。

ユーザーは独自の属性や要素種別を定義できる。

以下の検証を可能とする。

- IDの一意性
- 参照先の存在
- 未参照要素
- 必須属性
- 属性の型
- 関係の整合性
- 要素間の依存関係
- 循環参照

特定の業界や文書形式に依存しない汎用的なデータモデルを採用する。

### 7.8 要求トレーサビリティ

**Requirement ID: FR-008**

**Priority: Should**

文書内または複数文書間の要求、設計、試験項目の関係を検証できること。

```typst
#test-document("requirement-coverage", () => (
  expect.covered(
    "requirement",
    by: "design",
    relation: "implements",
  ),
  expect.covered(
    "requirement",
    by: "testcase",
    relation: "verifies",
  ),
))
```

以下のようなエラーを検出する。

```text
error[semantics.unimplemented-requirement]
  REQ-003 has no design implementation.

error[semantics.unverified-requirement]
  REQ-005 has no corresponding test case.
```

将来的にトレーサビリティマトリクスを生成できること。

| Requirement | Design | Test Case | Status |
|---|---|---|---|
| REQ-001 | DES-001 | TC-001 | Covered |
| REQ-002 | DES-002 | TC-002 | Covered |
| REQ-003 | — | TC-003 | Missing Design |

本機能は、汎用的なセマンティクス検証機能を利用する標準ルールセットとして提供する。

実際の設計や試験の妥当性を自動的に保証するものではなく、宣言された関係の整合性を保証する。

### 7.9 レイアウト検証

**Requirement ID: FR-009**

**Priority: Should**

コンパイル後の文書に対するレイアウト検証を提供する。

```typst
#test-layout("page-limit", layout => (
  expect.le(layout.page-count, 30),
))
```

検証対象は以下とする。

- 総ページ数
- 用紙サイズ
- ページ方向
- 要素のページ位置
- 余白
- 空白ページ
- テキストのはみ出し
- 要素の重なり
- 表の分割
- 図表とキャプションの分離

レイアウト検証はRust側のコンパイル結果を利用する。

純粋なTypstパッケージから取得できない情報については、CLIの機能として提供する。

MVP以降ではページ数とページサイズを優先し、複雑な重なりやはみ出しの検出は技術検証後に実装する。

### 7.10 カスタム検証ルール

**Requirement ID: FR-010**

**Priority: Must**

ユーザーがTypst構文によって独自の文書検証ルールを定義できること。

```typst
#let check-heading-count() = (
  expect.le(
    query(heading.where(level: 1)).len(),
    10,
  ),
)

#test-document(
  "company.heading-count",
  check-heading-count,
)
```

カスタムルールはTypstパッケージとして配布可能とする。

企業の文書作成標準、学会の論文規定、テンプレート固有の制約などを、独立したルールセットとして管理できる。

カスタムルールにネイティブコードの実行権限を要求しない。

ASTベースのカスタムLintについては、文書コンテキストを利用するルールとは別の拡張インターフェースとして将来定義する。

### 7.11 データ検証

**Requirement ID: FR-011**

**Priority: Should**

JSON、YAML、CSV、TOMLなどの外部データおよびTypstの値を検証できること。

```typst
#let config = json("config.json")

#check("config-schema", () =>
  expect.schema(config, (
    name: (type: str),
    version: (type: str),
    channels: (type: int, min: 1),
    sampling-rate: (type: int, min: 1000),
  ))
)
```

検証対象は以下とする。

- 型
- 必須フィールド
- 値の範囲
- 配列長
- 正規表現
- 列挙値
- 一意性
- 未定義フィールド
- ネストされた構造

外部ファイルの読み込みはTypst標準機能を利用する。

### 7.12 回帰テスト

**Requirement ID: FR-012**

**Priority: Could**

過去の文書状態との比較による回帰テストを提供する。

初期の対象は以下とする。

- 文書構造の差分
- 文書メタデータの差分
- 要求トレーサビリティの差分
- ページ数の変化
- 計算結果の変化

```typst
#test-snapshot("document-structure", () =>
  query(heading).map(it => it.body)
)
```

画像ベースの回帰テストについては、TytanicやTinymistとの連携を優先する。

## 8. 品質ポリシー

### 8.1 Severity

各Lintルールには以下の重大度を設定できる。

| Severity | 動作 |
|---|---|
| `allow` | 診断を抑制 |
| `info` | 情報として報告 |
| `warn` | 警告として報告 |
| `deny` | エラーとして扱う |
| `forbid` | 下位設定による緩和を禁止 |

`forbid` は組織的な品質ポリシーの適用に使用する。

ただし、設定ファイル自体の改変防止やアクセス制御を保証するものではない。

### 8.2 設定ファイル

プロジェクト単位の設定は `typstest.toml` に記述する。

```toml
[project]
entrypoints = ["main.typ"]
test-modules = ["src/lib.typ"]
exclude = ["vendor/**", "generated/**"]

[compiler]
target = "paged"

[lint]
default = "warn"

[lint.rules]
"document.unresolved-todo" = "deny"
"document.duplicate-label" = "deny"
"style.hardcoded-font" = "warn"
"content.forbidden-term" = "deny"

[lint.options."content.forbidden-term"]
terms = ["適宜", "いい感じに", "なるべく"]

[policy]
packages = ["company-standards"]

[report]
format = "human"

[execution]
offline = true
timeout-seconds = 60
```

### 8.3 ポリシーパッケージ

組織は品質ポリシーを独立したTypstパッケージとして公開・配布できる。

```text
company-standards/
├── typst.toml
├── lib.typ
├── rules/
│   ├── headings.typ
│   ├── terminology.typ
│   ├── references.typ
│   └── traceability.typ
└── typstest-policy.toml
```

利用側のプロジェクトでは、ローカルパッケージまたは利用可能なパッケージ配布方式を通じて参照する。

ルールのバージョンを固定できること。

複数のポリシーを合成できること。

これにより、文書作成標準をPDFやWordで別途管理する必要性を減らし、実行可能な仕様として管理できる。

## 9. CLI仕様

### 9.1 コマンド体系

```bash
typstest init
typstest test
typstest lint
typstest check
typstest compile
typstest watch
typstest list
typstest explain
```

| Command | 責務 |
|---|---|
| `init` | 設定ファイルの生成 |
| `test` | 宣言されたテストおよびチェックの実行 |
| `lint` | 静的解析 |
| `check` | コンパイル、Lint、テストの統合実行 |
| `compile` | 品質検証を通過した文書の生成 |
| `watch` | ファイル変更時の再検証 |
| `list` | テスト・ルールの一覧 |
| `explain` | 診断コードの解説 |

### 9.2 使用例

```bash
typstest check main.typ

typstest test --filter "power"

typstest lint --deny-warnings

typstest list --rules

typstest explain document.unresolved-todo

typstest check --format json

typstest check --format sarif

typstest compile main.typ output.pdf
```

入力ファイルが指定されない場合は、プロジェクト設定を参照する。

### 9.3 実行結果

```text
typstest v0.1.0

Checking main.typ

Unit tests
  PASS calculate-power
  PASS zero-current

Document tests
  PASS required-sections
  PASS unique-requirement-ids
  FAIL requirement-coverage

Lint
  WARN style.hardcoded-font
  FAIL document.unresolved-todo

error[semantics.unimplemented-requirement]
  --> requirements.typ:42:1

  Requirement REQ-003 has no implementation.

error[document.unresolved-todo]
  --> design.typ:81:5

  Unresolved TODO found.

Tests: 4 passed, 1 failed
Lint: 1 warning, 1 error

Document validation failed.
```

### 9.4 Exit Code

| Code | 意味 |
|---|---|
| 0 | 検証成功 |
| 1 | テスト失敗、Lintエラー、または宣言の誤り（名前の重複など） |
| 2 | 設定・引数エラー |
| 3 | Typstコンパイルエラー |
| 4 | 内部実行エラー |

複数種類の失敗が存在する場合の優先順位を定義し、安定したCLI契約として提供する。

### 9.5 出力形式

- Human-readable
- JSON
- JSON Lines
- JUnit XML
- SARIF

JSONおよびHuman-readable形式をMVPの必須機能とする。

### 9.6 品質ゲート

`typstest compile` は必須テストおよび品質ポリシーの検証に成功した場合のみ、成果物を出力する。

通常の文書生成用コンパイルと検証用コンパイルを区別し、検証モードのコンテンツを成果物に混入させない。

検証と成果物生成は同一のソーススナップショット、依存関係、フォントおよび入力設定に基づくこと。

失敗時には既存成果物を上書きしない。

## 10. システムアーキテクチャ

### 10.1 全体構成

```text
Typst Source
    │
    ├── Document Content
    ├── Inline Tests
    ├── Compile-time Checks
    └── Semantic Metadata
    │
    ▼
typstest CLI
    │
    ├── Configuration
    ├── Policy Resolver
    └── Test Discovery
    │
    ├──────────────────────┐
    ▼                      ▼
Static Analyzer      Typst Compiler
    │                      │
    ├── Syntax Tree        ├── Evaluation
    ├── Source Rules       ├── Introspection
    └── Diagnostics        └── Layout
    │                      │
    └──────────┬───────────┘
               ▼
        Validation Core
               │
        ┌──────┼──────┐
        ▼      ▼      ▼
       CLI    CI     LSP
```

### 10.2 Typstパッケージ

Typstパッケージは以下を担当する。

- テスト宣言
- アサーション
- コンパイル時チェック
- 文書コンテキスト内での検証
- セマンティックメタデータ
- カスタムルールAPI
- 検証結果のシリアライズ

検証モードの切り替えには `sys.inputs` を利用する。

テスト結果のCLIへの転送には `metadata` と文書イントロスペクションを利用する。

通常モードではテスト本体を評価しない。

### 10.3 Rust Core

Rust側は以下を担当する。

- プロジェクト検出
- 設定ファイル解析
- テスト検出
- コンパイラ制御
- 構文木解析
- 診断集約
- テストフィルタリング
- 重大度制御
- レポート生成
- キャッシュ管理
- ファイル監視

### 10.4 Compiler Integration

公式TypstコンパイラのRustライブラリを利用する。

想定する依存関係は以下のとおり。

| Crate | 用途 |
|---|---|
| `typst` | コンパイラ |
| `typst-syntax` | 構文解析 |
| `typst-kit` | コンパイル環境の構築 |
| `clap` | CLI |
| `serde` | シリアライズ |
| `serde_json` | JSON出力 |
| `toml` | 設定ファイル |
| `miette` | 診断表示 |
| `notify` | ファイル監視 |
| `rayon` | 独立テストの並列実行 |
| `tracing` | ログ |

依存クレートおよびバージョンは実装時に確定する。

独自Typstコンパイラのフォークを必須としない。

Typst内部APIへの依存を `typstest-compiler` に集約し、バージョン変更の影響を局所化する。

### 10.5 実行フェーズ

検証は以下の順序を基本とする。

1. 設定およびポリシーの読み込み
2. ソースコード解析
3. 静的Lint実行
4. テスト対象の検出
5. Typstコンパイル
6. 関数・値の検証結果収集
7. 文書構造の検証結果収集
8. レイアウト検証
9. 品質ポリシー適用
10. 診断集約
11. レポート生成
12. 必要に応じて成果物生成

あるフェーズが失敗した場合、その結果に依存する後続フェーズは未実行として報告する。

### 10.6 テスト分離

Typstの任意の実行時エラーを、純粋なTypstパッケージから捕捉できるとは限らない。

そのためテストを以下の方式で分離する。

- 文書内のアサーションは構造化された結果を返す。
- 致命的エラーによって評価不能になったテストを成功として扱わない。
- 文書内の宣言の本体の評価がエラーで止まったときは、宣言を列挙し、宣言ごとに別々のコンパイルで実行し直す（ADR-0004）。
- モジュールテストは `test` の宣言として実行し、同じ手順で切り分ける（ADR-0005）。
- 将来的に異常系テストを提供する。

宣言の本体を評価しなくても文書のコンパイルに失敗する場合、文書コンテキストに依存するテストの継続実行は保証しない。

## 11. 共通データモデル

### 11.1 Diagnostic

すべての検証機能は共通の診断形式を使用する。

```json
{
  "schemaVersion": 1,
  "ruleId": "semantics.unimplemented-requirement",
  "severity": "error",
  "message": "REQ-003 has no implementation",
  "phase": "semantics",
  "location": {
    "file": "requirements.typ",
    "line": 42,
    "column": 1
  },
  "relatedLocations": [],
  "expected": "At least one implementation",
  "actual": 0
}
```

ソース位置を取得できない場合は `location` を省略可能とする。

存在しないソース位置を推測して報告しない。

### 11.2 Test Result

```json
{
  "id": "main.typ::calculate-power",
  "name": "calculate-power",
  "kind": "unit",
  "status": "passed",
  "durationMs": 2,
  "diagnostics": []
}
```

テスト状態は以下を定義する。

| Status | 意味 |
|---|---|
| `passed` | 成功 |
| `failed` | アサーション違反 |
| `skipped` | 実行対象外 |
| `error` | 実行中の異常 |
| `blocked` | 前提条件の失敗により実行不能 |

### 11.3 Rule

ルール定義は以下の情報を持つ。

- Rule ID
- Description
- Category
- Default Severity
- Configuration Schema
- Required Validation Phase
- Implementation Version
- Documentation URL
- Auto-fix Capability

ルールIDは安定した公開インターフェースとして管理する。

## 12. 拡張性

### 12.1 拡張モデル

| Level | 拡張方式 |
|---|---|
| Level 1 | TOMLによるルール設定 |
| Level 2 | Typst関数によるカスタムルール |
| Level 3 | Typstパッケージによるポリシー配布 |
| Level 4 | 外部ルールインターフェース |
| Level 5 | WASMベースのルール拡張 |

MVPではLevel 1からLevel 2までを対象とする。

Level 3を初期安定版の主要機能とする。

WASM拡張はファイルアクセス、メモリ、実行時間の制約を定義した後に実装する。

### 12.2 Rule Namespace

ルールIDは名前空間を持つ。

```text
code.*
document.*
content.*
style.*
layout.*
data.*
semantics.*
company.*
```

第三者が独自の名前空間を定義できる。

標準ルールとの名前衝突を検出する。

## 13. エディタ統合

将来的にLSPを通じて以下の機能を提供する。

- インライン診断
- テスト実行CodeLens
- テスト一覧
- テスト結果表示
- ルール説明
- Quick Fix
- 保存時の検証
- 問題箇所へのジャンプ

Typstの構文補完、プレビュー、通常の言語サービスを再実装しない。

Tinymistとの共存または連携を優先する。

独立したLanguage Serverの必要性は、既存LSPとの統合可能性を確認した後に判断する。

## 14. CI/CD Integration

GitHub Actions等のCI/CD環境で利用できること。

```yaml
name: Document Quality

on:
  push:
  pull_request:

jobs:
  validate:
    runs-on: ubuntu-latest

    steps:
      - uses: actions/checkout@v4

      - name: Install typstest
        run: cargo install typstest --locked

      - name: Validate documents
        run: typstest check --deny-warnings

      - name: Build document
        run: typstest compile main.typ output.pdf
```

上記は公開後の利用イメージである。

将来的に専用GitHub Actionを提供する。

CI/CDは特定のサービスへの依存を必須としない。

## 15. 非機能要求

### 15.1 Performance

- 独立したテストを並列実行できる。
- コンパイル済みデータを可能な範囲で再利用する。
- ファイル変更時に影響範囲を考慮した再検証を行う。
- 通常の文書生成時にはテスト本体を実行しない。
- 大規模文書に対して著しい性能低下を引き起こさない。

キャッシュキーにはソース、設定、依存関係、コンパイラバージョンを含める。

Phase 0のベンチマークでは、費用の傾向を確かめた。エラーがないときの費用は小さい。エラーで止まる宣言を切り分けるときの時間は、宣言の数のほぼ2乗で増える（ADR-0004）。

性能の数値目標は、初期リリース後の実測に基づき設定する（21節）。

### 15.2 Portability

以下のプラットフォームをサポートする。

- Windows x86_64
- Linux x86_64
- Linux ARM64
- macOS ARM64
- macOS x86_64

OS固有の機能への依存を最小限にする。

### 15.3 Security

- テレメトリを送信しない。
- 文書内容を外部サービスに転送しない。
- 検証処理はローカルで完結する。
- 外部ルールによる任意のシェルコマンド実行を許可しない。
- プロジェクトルート外への意図しないアクセスを防止する。
- オフラインモードではネットワークアクセスを禁止する。
- テストの実行時間とリソース消費に制限を設ける。
- 信頼できないコードの検証にはプロセス分離を利用する。

ルールパッケージを無条件に信頼する設計としない。

OSレベルの完全なサンドボックスを提供しない場合は、その制約を明示する。

### 15.4 Reproducibility

以下を固定または記録できること。

- Typstコンパイラバージョン
- typstestバージョン
- Typstパッケージバージョン
- 品質ポリシーバージョン
- フォント
- 外部入力データ
- 検証設定

同一条件下での診断結果の再現性を保証する。

### 15.5 Compatibility

既存の `.typ` ファイルを変更せずに静的Lintを実行できること。

テストを記述した文書についても、対応する公式Typstコンパイラで生成可能であること。

独自ファイル拡張子を必須としない。

## 16. リポジトリ構成

```text
typstest/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE-MIT
├── LICENSE-APACHE
│
├── crates/
│   ├── typstest-core/
│   ├── typstest-cli/
│   ├── typstest-lint/
│   ├── typstest-compiler/
│   └── typstest-rules/
│
├── packages/
│   └── typstest/
│       ├── typst.toml
│       ├── lib.typ
│       └── src/
│           ├── test.typ
│           ├── check.typ
│           ├── expect.typ
│           ├── document.typ
│           └── metadata.typ
│
├── schemas/
│   ├── diagnostic.schema.json
│   ├── report.schema.json
│   └── policy.schema.json
│
├── examples/
│   ├── unit-test/
│   ├── document-test/
│   ├── technical-specification/
│   └── company-policy/
│
├── tests/
│   ├── fixtures/
│   ├── integration/
│   └── regression/
│
└── docs/
    ├── architecture/
    ├── specifications/
    └── rules/
```

Rust Workspaceによるモノレポ構成を採用する。

初期段階ではクレート分割を過剰に行わず、責務が明確になった段階で分離する。

## 17. 開発ロードマップ

### Phase 0 — Technical Validation

目的：実現可能性の確認。

- TypstコンパイラのRust統合
- `sys.inputs` による実行モード切り替え
- 遅延評価によるテストスキップ
- `metadata` による結果取得
- モジュールテストの検出と実行
- 文書コンテキストを利用した検証
- コンパイルの収束とテスト結果の関係
- ソース位置の取得
- テスト有無によるレイアウト差分
- コンパイル時エラーの分離

Phase 0の結果によってAPIおよびコンパイラ統合方式を確定する。

### Phase 1 — MVP / v0.1

目的：最小限の実用的なDocument Testing Frameworkを提供する。

- Typstパッケージ
- インラインテスト
- モジュールテスト
- コンパイル時チェック
- 基本Assertion API
- 文書構造テスト
- Typstによるカスタム検証ルール
- 基本文書Lint
- `test` / `lint` / `check` CLI
- TOML設定
- Human-readable / JSON出力
- CI/CD対応

### Phase 2 — Document Quality / v0.2

目的：技術文書の品質保証に利用可能とする。

- セマンティックメタデータ
- データスキーマ検証
- 要求トレーサビリティ
- ポリシーパッケージ
- ルール重大度制御の拡張
- 品質ゲート付きコンパイル
- ページ数・ページサイズ検証
- JUnit XML / SARIF出力

### Phase 3 — Ecosystem / v0.3

目的：組織での継続運用を容易にする。

- Watch Mode
- エディタ統合
- Tinymist連携
- 複数文書横断検証
- スナップショットテスト
- トレーサビリティレポート
- パフォーマンス最適化
- 専用GitHub Action

### Phase 4 — Extensible Platform / v1.0

目的：Typst向け品質保証基盤として安定化する。

- 安定したルールAPI
- 高度なレイアウト検証
- 外部ルール拡張
- WASM拡張
- カスタムレポーター
- 自動修正
- プラグインエコシステム
- 公開APIの互換性保証

## 18. MVP受け入れ基準

| ID | Acceptance Criteria |
|---|---|
| AC-001 | 公式Typstコンパイラでテスト付き文書を生成できる |
| AC-002 | 通常コンパイルでテスト本体が実行されない |
| AC-003 | `check` の違反によって通常コンパイルが失敗する |
| AC-004 | 複数のユニットテストを実行できる |
| AC-005 | 複数のアサーション結果を集約できる |
| AC-006 | 必須章の欠落を検出できる |
| AC-007 | ユーザー定義の文書検証ルールを実行できる |
| AC-008 | テストがない場合と比較して可視レイアウトが変化しない |
| AC-009 | テスト失敗時に非ゼロの終了コードを返す |
| AC-010 | JSON形式で検証結果を取得できる |
| AC-011 | 依存関係取得済みの環境でオフライン実行できる |
| AC-012 | Windows、Linux、macOSで動作する |
| AC-013 | 検証不能なテストを成功として報告しない |
| AC-014 | 文書イントロスペクション未収束を検出できる |
| AC-015 | 基本的な文書Lintをテスト未記述の文書にも適用できる |
| AC-016 | モジュール内のテストを通常の文書出力と独立して実行できる |

## 19. Non-Goals

初期開発では以下を対象外とする。

- Typstの代替コンパイラ
- 独自マークアップ言語
- 独自文書ファイル形式
- Typstエディタの開発
- 一般的な文章校正ツールの全面的な再実装
- 画像回帰テストツールの全面的な再実装
- クラウドサービスへの依存
- LLMによる文書品質判定
- PDFそのものを主要な検証入力とすること
- 検証対象の業界・文書形式の固定
- 文書内容の事実性や法的適合性の完全な保証

## 20. 技術リスク

| Risk | 内容 | 対策 |
|---|---|---|
| R-001 | Typst内部APIの変更 | コンパイラアダプターへの集約 |
| R-002 | テスト実行時エラーの捕捉制約 | 構造化結果と、宣言ごとの再コンパイル |
| R-003 | queryの対象要素制限 | metadataとRust側解析の併用 |
| R-004 | レイアウト計算の未収束 | 収束後の検証結果確定 |
| R-005 | テストによるレイアウトへの副作用 | レンダリング差分テスト |
| R-006 | コンパイル時間の増加 | キャッシュと並列実行 |
| R-007 | ソース位置の取得制約 | 構文木とコンパイラ診断の活用 |
| R-008 | 既存ツールとの機能重複 | 文書品質・ポリシー検証への集中 |
| R-009 | ルールの誤検知 | ルール単位の設定と抑制 |
| R-010 | 外部ルールの信頼性 | 権限制御と依存関係の固定 |
| R-011 | テストの未検出 | 明示的な対象設定と検出結果の報告 |
| R-012 | 検証時と出力時の状態不一致 | ソーススナップショットの共有 |

## 21. 成功指標

### Technical KPI

- 全MVP受け入れ基準の達成
- 通常生成時のテスト本体実行回数：0
- テスト有無による可視レイアウト差分：0
- 同一環境での検証結果の再現性
- 標準ルールの誤検知率
- コンパイルに対する追加実行時間

### Product KPI

- 利用プロジェクト数
- Typst Universeでの採用
- CLIダウンロード数
- 外部ポリシーパッケージ数
- 外部ルール開発者数
- CI/CDへの導入件数
- 継続利用プロジェクト数

具体的な利用者数および性能の数値目標は、初期リリース後の実測に基づき設定する。

## 22. Open Questions

実装開始前またはPhase 0で以下を確定する。

- テストIDの形式
- モジュールテスト用に組み立てる文書が読み込む、typstestのバージョンの決め方
- 引数が要る `test-*` 関数と、typstestの関数から作った `test-*` 関数の扱い
- 複数のモジュールを1回のコンパイルにまとめるかどうか
- 文書がインポートしたモジュールの中のテストを、文書のテスト実行時に検出するかどうか
- 対応するTypstコンパイラのバージョン範囲
- 既存Lintエンジンの再利用可能性
- ポリシーパッケージの配布と依存関係解決
- ASTにアクセスするカスタムLint API
- Web Appで利用できる機能の範囲
- crates.ioおよびTypst Universe上での名称利用可能性

次の項目は確定した。

| 項目 | 記録 |
|---|---|
| 公開APIの名前 | ADR-0001 |
| TypstパッケージとCLI間のメタデータプロトコル、宣言のソース位置の取得 | ADR-0002 |
| アサーション結果の集約 | ADR-0003 |
| 文書内の宣言で起きた致命的エラーの分離方式 | ADR-0004 |
| モジュールテストの検出・実行・結果の受け渡し・エラーの分離 | ADR-0005 |

本文中のtypstest APIはすべて設計案であり、実装済みのAPIを意味しない。

## 23. 最終的なプロダクトの位置付け

typstestはTypst向けの単なるテストランナーではない。

文書の記述、構造、計算、意味、参照関係、レイアウト、組織的な品質基準を機械的に検証するための品質保証基盤である。

ソフトウェア開発においてテストがコードの一部であるように、文書の品質要件も文書の一部として扱う。

**Write. Test. Compile. Trust.**
