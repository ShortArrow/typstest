//! Phase 0 の性能計測。宣言を書いたことで増えるコンパイル時間と、
//! エラーで止まる宣言を切り分ける手順（ADR-0004）にかかる時間を測る。
//!
//! ```text
//! cargo run --release --example bench -- [宣言の数をカンマ区切りで] [繰り返しの回数]
//! ```
//!
//! 文書は実行のたびに一時フォルダへ作る。結果は Markdown の表として標準出力に書く。
//! 表の時間は、[`typstest_poc::collect`] の呼び出し 1 回にかかる時間で、
//! フォントの読み込みなど環境の用意を含む。その分は `empty` の行に現れる。

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use typst::comemo;
use typstest_poc::{collect, collect_module, Mode};

const IMPORT: &str = "#import \"@preview/typstest:0.1.0\": expect, test, test-document\n\n";
const PASSING_BODY: &str = "() => expect.eq(calc.pow(2, 10), 1024)";

/// 切り分けの手順を、宣言の数がこれより多いときは 1 回だけ、キャッシュを捨てる形でだけ測る。
/// 手順はコンパイルを N+2 回行うので、繰り返すと計測が終わらない。
/// キャッシュを捨てない形は、コンパイルのたびにメモリが増え、宣言が多いと使い切る。
const REPEAT_ISOLATION_UP_TO: usize = 100;

fn main() {
    let mut args = std::env::args().skip(1);
    let sizes: Vec<usize> = args
        .next()
        .unwrap_or_else(|| "10,100,1000".into())
        .split(',')
        .map(|size| size.parse().expect("宣言の数は整数"))
        .collect();
    let repeat: usize = args.next().map_or(5, |n| n.parse().expect("繰り返しの回数は整数"));

    let project = std::env::temp_dir().join(format!("typstest-bench-{}", std::process::id()));
    fs::create_dir_all(&project).expect("一時フォルダを作れる");
    let bench = Bench {
        project: project.clone(),
        packages: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("packages"),
    };

    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    println!("profile: {profile}, repetitions: {repeat}, time: median in ms\n");
    println!("| N | measurement | runs | ms | vs plain |");
    println!("|---:|---|---:|---:|---:|");

    bench.write("empty.typ", "");
    let floor = bench.median(repeat, 0, || bench.document("empty.typ", Mode::Generate));
    row("-", "empty document, generate", repeat, floor, None);

    for &n in &sizes {
        bench.write_documents(n);
        let size = n.to_string();
        let plain = bench.median(repeat, 0, || bench.document("plain.typ", Mode::Generate));
        row(&size, "plain document, generate", repeat, plain, Some(plain));

        let timed = |label: &str, expected: usize, run: &dyn Fn() -> usize| {
            row(&size, label, repeat, bench.median(repeat, expected, run), Some(plain));
        };
        timed("import only, generate", 0, &|| bench.document("import.typ", Mode::Generate));
        timed("N tests, generate", 0, &|| bench.document("tests.typ", Mode::Generate));
        timed("N tests, list", n, &|| bench.document("tests.typ", Mode::List));
        timed("N tests, run all", n, &|| bench.document("tests.typ", Mode::RunAll));
        timed("N document tests, run all", n, &|| {
            bench.document("document-tests.typ", Mode::RunAll)
        });
        timed("N module tests, run all", n, &|| bench.module("module.typ", Mode::RunAll));

        let small = n <= REPEAT_ISOLATION_UP_TO;
        let runs = if small { repeat } else { 1 };
        let warm = small.then_some(("warm", false));
        for (label, cold) in [("cold", true)].into_iter().chain(warm) {
            let time = median_of(runs, || {
                comemo::evict(0);
                let start = Instant::now();
                let compiles = bench.isolate(n, cold);
                let elapsed = start.elapsed();
                assert_eq!(compiles, n + 2);
                elapsed
            });
            row(&size, &format!("isolation, N+2 compiles, {label}"), runs, time, Some(plain));
        }
    }

    fs::remove_dir_all(&project).expect("一時フォルダを消せる");
}

fn row(size: &str, label: &str, runs: usize, time: Duration, plain: Option<Duration>) {
    let ms = time.as_secs_f64() * 1000.0;
    let ratio = plain.map_or("-".into(), |plain| format!("{:.2}", ms / (plain.as_secs_f64() * 1000.0)));
    println!("| {size} | {label} | {runs} | {ms:.1} | {ratio} |");
}

fn median_of(runs: usize, mut once: impl FnMut() -> Duration) -> Duration {
    let mut times: Vec<Duration> = (0..runs).map(|_| once()).collect();
    times.sort();
    times[times.len() / 2]
}

struct Bench {
    project: PathBuf,
    packages: PathBuf,
}

impl Bench {
    fn write(&self, file: &str, text: &str) {
        fs::write(self.project.join(file), text).expect("一時フォルダに書ける");
    }

    /// 見出しと段落を N 組持つ文書と、そこへ宣言を足した文書を作る。
    fn write_documents(&self, n: usize) {
        let section = |i: usize| format!("= Section {i}\n\n#lorem(40)\n\n");
        let with = |declaration: &dyn Fn(usize) -> String| {
            (0..n).fold(String::from(IMPORT), |text, i| text + &section(i) + &declaration(i) + "\n\n")
        };

        self.write("plain.typ", &(0..n).map(section).collect::<String>());
        self.write("import.typ", &with(&|_| String::new()));
        self.write("tests.typ", &with(&|i| format!("#test(\"t{i}\", {PASSING_BODY})")));
        self.write(
            "failing.typ",
            &with(&|i| {
                let body = if i == n / 2 { "() => panic(\"boom\")" } else { PASSING_BODY };
                format!("#test(\"t{i}\", {body})")
            }),
        );
        self.write(
            "document-tests.typ",
            &with(&|i| {
                format!("#test-document(\"d{i}\", () => expect.eq(query(heading).len(), {n}))")
            }),
        );
        self.write(
            "module.typ",
            &(0..n).fold(String::from(IMPORT), |text, i| {
                text + &format!("#let test-f{i}() = expect.eq(calc.pow(2, 10), 1024)\n")
            }),
        );
    }

    /// 文書をコンパイルし、置かれた結果の数を返す。
    fn document(&self, file: &str, mode: Mode) -> usize {
        let collected = collect(&self.project, file, &self.packages, mode);
        collected.expect("計測用の文書はコンパイルできる").results.len()
    }

    fn module(&self, file: &str, mode: Mode) -> usize {
        let collected = collect_module(&self.project, file, &self.packages, mode);
        collected.expect("計測用のモジュールはコンパイルできる").results.len()
    }

    /// 前のコンパイルのキャッシュを捨ててから 1 回測ることを繰り返し、中央値を返す。
    /// 結果の数が `expected` と違えば、測ったものが意図と違うので止める。
    ///
    /// 測る前に 1 回だけ空実行する。フォントの解析のように、プロセスで最初の 1 回だけかかり、
    /// `comemo::evict` では捨てられない費用を、最初に測る文書だけに負わせないためである。
    fn median(&self, runs: usize, expected: usize, run: impl Fn() -> usize) -> Duration {
        run();
        median_of(runs, || {
            comemo::evict(0);
            let start = Instant::now();
            let results = run();
            let elapsed = start.elapsed();
            assert_eq!(results, expected);
            elapsed
        })
    }

    /// ADR-0004 の手順を、1 件が `panic` する文書に対して行い、コンパイルの回数を返す。
    /// `cold` のときは、コンパイルのたびにキャッシュを捨てる。
    fn isolate(&self, n: usize, cold: bool) -> usize {
        let compile = |mode: Mode| {
            if cold {
                comemo::evict(0);
            }
            collect(&self.project, "failing.typ", &self.packages, mode)
        };

        assert!(compile(Mode::RunAll).is_err());
        let listed = compile(Mode::List).expect("本体を実行しなければコンパイルできる").results;
        assert_eq!(listed.len(), n);
        let stopped = listed
            .iter()
            .filter(|declared| compile(Mode::RunOnly(&declared.name)).is_err())
            .count();
        assert_eq!(stopped, 1);
        2 + listed.len()
    }
}
