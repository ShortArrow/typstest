//! PRD 17節 Phase 0 のうち、Typst コンパイラを Rust ライブラリとして使う項目の検証。

use std::path::PathBuf;

use serde_json::json;
use typstest_poc::{collect, Collected, Location, Mode};

fn collect_in(mode: Mode, item: &str, file: &str) -> Result<Collected, Vec<String>> {
    let poc = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    collect(&poc.join("cases").join(item), file, &poc.join("packages"), mode)
}

fn collect_case(item: &str, file: &str) -> Result<Collected, Vec<String>> {
    collect_in(Mode::RunAll, item, file)
}

fn in_project(file: &str, line: usize, column: usize) -> Option<Location> {
    Some(Location { package: None, file: file.into(), line, column })
}

/// Typst コンパイラの Rust 統合・`metadata` による結果取得（AC-010, AC-011）
#[test]
fn results_are_collected_without_the_cli_or_network() {
    let collected = collect_case("result-transport", "case.typ").unwrap();

    let names: Vec<_> = collected.results.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["calculate-power", "wrong-power"]);
    assert_eq!(
        collected.results[1].assertions,
        json!([{"kind": "eq", "passed": false, "expected": "5", "actual": "4"}])
    );
    assert!(collected.warnings.is_empty());
}

/// ソース位置の取得
#[test]
fn each_result_carries_the_location_of_its_body_in_the_user_file() {
    let collected = collect_case("result-transport", "case.typ").unwrap();

    let locations: Vec<_> = collected.results.iter().map(|r| r.location.clone()).collect();
    assert_eq!(locations, [in_project("case.typ", 5, 26), in_project("case.typ", 10, 22)]);
}

/// 本体が別の場所で定義された関数のとき、位置は定義された場所を指す。
/// パッケージの中の位置を、プロジェクトのファイルの位置として報告しないこと。
#[test]
fn location_of_a_named_body_points_to_where_it_is_defined() {
    let collected = collect_case("source-location", "named.typ").unwrap();

    let from_package = Some(Location {
        package: Some("@preview/policy:0.1.0".into()),
        file: "lib.typ".into(),
        line: 2,
        column: 26,
    });
    let locations: Vec<_> = collected.results.iter().map(|r| r.location.clone()).collect();
    assert_eq!(locations, [from_package, in_project("rules.typ", 3, 18)]);
}

/// エラーで止まるテストは結果を残さないので、位置は本体を実行しない列挙から得る。
#[test]
fn a_panicking_test_is_located_by_listing_and_isolated_by_running_one_at_a_time() {
    let listed = collect_in(Mode::List, "error-isolation", "case.typ").unwrap();
    let located: Vec<_> = listed
        .results
        .iter()
        .map(|r| (r.name.as_str(), r.location.clone()))
        .collect();
    assert_eq!(
        located,
        [("good", in_project("case.typ", 3, 15)), ("boom", in_project("case.typ", 4, 15))]
    );

    let good = collect_in(Mode::RunOnly("good"), "error-isolation", "case.typ").unwrap();
    assert_eq!(good.results.len(), 1);
    assert_eq!(good.results[0].assertions[0]["passed"], json!(true));

    let boom = collect_in(Mode::RunOnly("boom"), "error-isolation", "case.typ").unwrap_err();
    assert!(boom[0].contains("fatal error in test body"), "{boom:?}");
}

#[test]
fn check_and_document_test_carry_locations_too() {
    let checks = collect_case("check", "ng.typ").unwrap();
    assert_eq!(checks.results[0].location.as_ref().unwrap().line, 4);
    assert_eq!(checks.results[1].location.as_ref().unwrap().line, 5);

    let document = collect_case("document-test", "ok.typ").unwrap();
    assert_eq!(document.results[0].location.as_ref().unwrap().line, 3);
}

/// コンパイルの収束とテスト結果の関係（AC-014）
#[test]
fn non_convergence_is_available_as_a_structured_warning() {
    let collected = collect_case("convergence", "not-converged.typ").unwrap();
    assert!(collected
        .warnings
        .iter()
        .any(|warning| warning.contains("did not converge")));

    let converged = collect_case("convergence", "converged.typ").unwrap();
    assert!(converged.warnings.is_empty());
}

/// コンパイル時エラーの分離（AC-013）
#[test]
fn fatal_error_is_returned_instead_of_results() {
    let errors = collect_case("error-isolation", "case.typ").unwrap_err();
    assert!(errors[0].contains("fatal error in test body"), "{errors:?}");
}
