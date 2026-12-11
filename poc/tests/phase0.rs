//! PRD 17節 Phase 0 の技術検証。
//!
//! PATH 上の公式 `typst` CLI を起動し、`cases/` の文書と `packages/` の試作パッケージに
//! 対する振る舞いを確かめる。テスト1つが検証項目1つに対応する。

use std::path::PathBuf;
use std::process::Command;

use serde_json::{json, Value};

const TEST_MODE: &[&str] = &["--input", "typstest=test"];
const LIST_MODE: &[&str] = &["--input", "typstest=list"];
const RESULTS: &str = "query(<typstest-result>).map(it => it.value)";

struct Run {
    succeeded: bool,
    stdout: String,
    stderr: String,
}

impl Run {
    fn json(&self) -> Value {
        assert!(self.succeeded, "typst が失敗した:\n{}", self.stderr);
        serde_json::from_str(&self.stdout).expect("標準出力が JSON であること")
    }
}

fn poc_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn output_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// `cases/<item>` を作業ディレクトリ兼プロジェクトルートとして `typst` を実行する。
///
/// パッケージキャッシュは空のディレクトリへ向け、`@preview/typstest` が
/// リポジトリ内の `packages/` だけから解決されることを保証する。
fn typst(item: &str, args: &[&str]) -> Run {
    let empty_cache = output_path("empty-package-cache");
    std::fs::create_dir_all(&empty_cache).unwrap();
    let output = Command::new("typst")
        .args(args)
        .arg("--package-path")
        .arg(poc_dir().join("packages"))
        .arg("--package-cache-path")
        .arg(&empty_cache)
        .current_dir(poc_dir().join("cases").join(item))
        .output()
        .expect("typst が PATH にあること");
    Run {
        succeeded: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn compile(item: &str, file: &str, inputs: &[&str]) -> Run {
    let pdf = output_path(&format!("{item}-{file}-{}.pdf", inputs.len()));
    typst(item, &[&["compile", file, pdf.to_str().unwrap()], inputs].concat())
}

fn render(item: &str, file: &str, inputs: &[&str]) -> Vec<u8> {
    let png = output_path(&format!("{item}-{file}-{}.png", inputs.len()));
    let run = typst(
        item,
        &[&["compile", file, png.to_str().unwrap()], inputs].concat(),
    );
    assert!(run.succeeded, "{}", run.stderr);
    std::fs::read(png).unwrap()
}

fn results(item: &str, file: &str, inputs: &[&str]) -> Run {
    typst(item, &[&["eval", RESULTS, "--in", file], inputs].concat())
}

fn names(results: &Value) -> Vec<&str> {
    results
        .as_array()
        .unwrap()
        .iter()
        .map(|result| result["name"].as_str().unwrap())
        .collect()
}

fn passed_flags(result: &Value) -> Vec<bool> {
    result["assertions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|assertion| assertion["passed"].as_bool().unwrap())
        .collect()
}

/// `sys.inputs` による実行モード切り替え・遅延評価によるテストスキップ（AC-001, AC-002）
#[test]
fn test_body_runs_only_in_test_mode() {
    let normal = compile("lazy-skip", "case.typ", &[]);
    assert!(normal.succeeded, "{}", normal.stderr);

    let test_mode = compile("lazy-skip", "case.typ", TEST_MODE);
    assert!(!test_mode.succeeded);
    assert!(test_mode.stderr.contains("test body evaluated"));
}

/// `metadata` による結果取得（AC-004, AC-005, AC-010）
#[test]
fn results_are_transported_as_metadata() {
    let results = results("result-transport", "case.typ", TEST_MODE).json();
    assert_eq!(
        results,
        json!([
            {
                "kind": "unit",
                "name": "calculate-power",
                "assertions": [
                    {"kind": "eq", "passed": true, "expected": "48", "actual": "48"},
                    {"kind": "eq", "passed": true, "expected": "36", "actual": "36"},
                ],
                "body": "(..) => ..",
            },
            {
                "kind": "unit",
                "name": "wrong-power",
                "assertions": [
                    {"kind": "eq", "passed": false, "expected": "5", "actual": "4"},
                ],
                "body": "(..) => ..",
            },
        ])
    );
}

#[test]
fn normal_mode_emits_no_results() {
    let results = results("result-transport", "case.typ", &[]).json();
    assert_eq!(results, json!([]));
}

/// モジュールテストの検出と実行（AC-016）
#[test]
fn module_tests_are_discovered_and_run_without_a_document() {
    let discover_and_run = r#"{
        import "@preview/typstest:0.1.0": run-module
        import "lib.typ" as target
        run-module(target)
    }"#;
    let results = typst("module-test", &["eval", discover_and_run]).json();

    assert_eq!(names(&results), ["test-power", "test-wrong"]);
    assert_eq!(passed_flags(&results[0]), [true, true]);
    assert_eq!(passed_flags(&results[1]), [false]);
}

#[test]
fn importing_a_module_with_tests_does_not_run_them() {
    let run = results("module-test", "doc.typ", TEST_MODE);
    assert_eq!(run.json(), json!([]));
}

/// 文書コンテキストを利用した検証（AC-006, AC-007）
#[test]
fn document_test_sees_headings_declared_after_it() {
    let ok = results("document-test", "ok.typ", TEST_MODE).json();
    assert_eq!(passed_flags(&ok[0]), [true, true]);

    let ng = results("document-test", "ng.typ", TEST_MODE).json();
    assert_eq!(passed_flags(&ng[0]), [true, false]);
}

/// コンパイルの収束とテスト結果の関係（AC-014）
#[test]
fn non_convergence_is_reported_only_as_a_warning() {
    let converged = results("convergence", "converged.typ", TEST_MODE);
    assert_eq!(passed_flags(&converged.json()[0]), [true]);
    assert!(!converged.stderr.contains("did not converge"));

    let not_converged = results("convergence", "not-converged.typ", TEST_MODE);
    assert!(not_converged.succeeded, "未収束でも終了コードは 0 になる");
    assert_eq!(names(&not_converged.json()), ["unstable"]);
    assert!(not_converged.stderr.contains("did not converge"));
}

/// コンパイル時アサーション・ソース位置の取得（AC-003）
#[test]
fn check_violation_fails_normal_compile_at_the_call_site() {
    let ok = compile("check", "ok.typ", &[]);
    assert!(ok.succeeded, "{}", ok.stderr);

    let ng = compile("check", "ng.typ", &[]);
    assert!(!ng.succeeded);
    assert!(
        ng.stderr
            .contains("check `sampling-rate` failed: ge: expected 1000, actual 500"),
        "{}",
        ng.stderr
    );
    assert!(ng.stderr.contains("ng.typ:4:1"), "{}", ng.stderr);
}

#[test]
fn check_violations_are_aggregated_in_test_mode() {
    let results = results("check", "ng.typ", TEST_MODE).json();
    assert_eq!(names(&results), ["sampling-rate", "channels"]);
    assert_eq!(passed_flags(&results[0]), [false]);
    assert_eq!(passed_flags(&results[1]), [false]);
}

/// テスト有無によるレイアウト差分（AC-008）
#[test]
fn declarations_do_not_change_the_generated_page() {
    let without = render("layout-diff", "without-tests.typ", &[]);
    assert!(without == render("layout-diff", "with-block-tests.typ", &[]));
    assert!(without == render("layout-diff", "with-inline-check.typ", &[]));
}

/// 段落の途中に置いた宣言は、テストモードでは文字の描画単位を分割する。
/// 文字の位置は変わらないが、ラスタライズ結果はバイト単位では一致しなくなるので、
/// テストモードの一致は独立した行に置いた宣言に限って確かめる。
#[test]
fn block_level_declarations_do_not_change_the_page_in_test_mode() {
    let without = render("layout-diff", "without-tests.typ", &[]);
    assert!(without == render("layout-diff", "with-block-tests.typ", TEST_MODE));
}

/// コンパイル時エラーの分離（AC-013）
#[test]
fn fatal_error_in_one_test_loses_every_result_of_that_compile() {
    let run = results("error-isolation", "case.typ", TEST_MODE);
    assert!(!run.succeeded);
    assert!(run.stderr.contains("fatal error in test body"));
}

#[test]
fn tests_can_be_listed_without_running_and_run_one_at_a_time() {
    let listed = results("error-isolation", "case.typ", LIST_MODE).json();
    assert_eq!(names(&listed), ["good", "boom"]);

    let only_good = [TEST_MODE, &["--input", "typstest-only=good"]].concat();
    let isolated = results("error-isolation", "case.typ", &only_good).json();
    assert_eq!(names(&isolated), ["good"]);
    assert_eq!(passed_flags(&isolated[0]), [true]);
}

/// PRD の API 案を左右する Typst の言語仕様
#[test]
fn user_defined_function_cannot_have_fields() {
    let run = compile("typst-assumptions", "function-field.typ", &[]);
    assert!(!run.succeeded);
    assert!(run
        .stderr
        .contains("cannot access fields on user-defined functions"));
}

#[test]
fn keyword_cannot_name_a_function_or_be_read_as_a_module_field() {
    let definition = compile("typst-assumptions", "keyword-function-name.typ", &[]);
    assert!(!definition.succeeded);
    assert!(definition.stderr.contains("expected pattern"));

    let access = compile("typst-assumptions", "keyword-field-on-module.typ", &[]);
    assert!(!access.succeeded);
    assert!(access.stderr.contains("does not contain `none`"));
}

#[test]
fn builtin_name_can_be_reused_inside_the_expect_module() {
    let assertion = typst(
        "typst-assumptions",
        &["eval", "query(<r>).first().value", "--in", "type-named-function.typ"],
    )
    .json();
    assert_eq!(assertion[0]["passed"], json!(true));
}

/// キーワードと衝突する `true` / `false` / `none` は `is-` を付けた名前で提供する。
#[test]
fn keyword_named_assertions_are_offered_with_an_is_prefix() {
    let results = results("assertions", "keyword-named.typ", TEST_MODE).json();
    assert_eq!(
        passed_flags(&results[0]),
        [true, false, true, false, true, false]
    );
}

/// 波括弧の中に並べたアサーションは、Typst によって1つの値に連結される。
/// 連結しても1件も失われないこと。
#[test]
fn assertions_listed_in_a_code_block_are_all_kept() {
    let results = results("assertions", "block-style.typ", TEST_MODE).json();
    assert_eq!(passed_flags(&results[0]), [false, true]);
}
