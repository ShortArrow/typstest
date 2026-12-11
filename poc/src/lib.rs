//! Phase 0 の技術検証。公式 Typst コンパイラをライブラリとして呼び、
//! 試作パッケージが文書に置いた検証結果を集める。

use std::any::Any;
use std::io::{self, Read};
use std::path::Path;

use serde_json::Value as Json;
use typst::diag::{FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Dict, Duration, IntoValue, Label, Selector, Value};
use typst::introspection::{Introspector, MetadataElem};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::{LazyHash, PicoStr};
use typst::{Library, LibraryExt, World, WorldExt};
use typst_kit::downloader::Downloader;
use typst_kit::files::{FileStore, FsRoot, SystemFiles};
use typst_kit::fonts::FontStore;
use typst_kit::packages::{FsPackages, SystemPackages, UniversePackages};
use typst_layout::PagedDocument;

/// 宣言が書かれているソース上の位置。行と列は 1 始まり。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    /// 位置がパッケージの中にあるとき、そのパッケージ（例: `@preview/policy:0.1.0`）。
    /// プロジェクトのファイルなら `None`。
    pub package: Option<String>,
    /// プロジェクトまたはパッケージのルートからの相対パス。
    pub file: String,
    pub line: usize,
    pub column: usize,
}

/// 宣言 1 件の検証結果。
#[derive(Debug, Clone, PartialEq)]
pub struct Declared {
    pub kind: String,
    pub name: String,
    /// アサーションの結果の配列。本体を実行しない [`Mode::List`] では `null`。
    pub assertions: Json,
    /// 宣言の本体が書かれている位置。取得できないときは `None`。
    pub location: Option<Location>,
}

/// 宣言のうち、どれの本体を実行するか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode<'a> {
    /// 通常の文書生成と同じ条件。`test` と `test-document` の本体を実行せず、結果も置かない。
    /// `check` は実行し、違反はコンパイルエラーになる。
    Generate,
    /// すべての宣言の本体を実行する。
    RunAll,
    /// 指定した名前の宣言の本体だけを実行する。
    RunOnly(&'a str),
    /// 本体を実行せず、宣言の種別・名前・位置だけを集める。
    List,
}

/// コンパイルが最後まで進んだときに得られるもの。
#[derive(Debug, Clone, PartialEq)]
pub struct Collected {
    pub results: Vec<Declared>,
    /// コンパイラが出した警告の本文。未収束はここに現れる。
    pub warnings: Vec<String>,
}

/// `root` をプロジェクトルートとして `main` を `mode` でコンパイルし、宣言とその結果を集める。
///
/// パッケージは `packages` 配下だけから解決し、ネットワークには接続しない。
/// コンパイルが致命的エラーで止まったときは、エラーの本文を返す。
pub fn collect(
    root: &Path,
    main: &str,
    packages: &Path,
    mode: Mode,
) -> Result<Collected, Vec<String>> {
    collect_from(TestModeWorld::new(root, Entry::Document(main), packages, mode))
}

/// `root` をプロジェクトルートとして、モジュール `module` のトップレベルにある `test-*` 関数を集める。
///
/// 利用者は文書を用意しなくてよい。モジュールを読み込んで宣言に変える文書を、ディスクに書かずに組み立てて渡す。
/// `module` はプロジェクトルートからの相対パスで、区切りは `/` とする。
/// 結果の形と `mode` の意味は [`collect`] と同じ。
pub fn collect_module(
    root: &Path,
    module: &str,
    packages: &Path,
    mode: Mode,
) -> Result<Collected, Vec<String>> {
    collect_from(TestModeWorld::new(root, Entry::TestsOfModule(module), packages, mode))
}

fn collect_from(world: TestModeWorld) -> Result<Collected, Vec<String>> {
    let compiled = typst::compile::<PagedDocument>(&world);
    let document = compiled.output.map_err(|errors| messages(&errors))?;

    let result_label = Label::new(PicoStr::intern("typstest-result")).expect("空でないラベル");
    let results = document
        .introspector()
        .query(&Selector::Label(result_label))
        .iter()
        .filter_map(|content| content.to_packed::<MetadataElem>())
        .filter_map(|metadata| declared(&world, &metadata.value))
        .collect();
    Ok(Collected { results, warnings: messages(&compiled.warnings) })
}

fn messages(diagnostics: &[SourceDiagnostic]) -> Vec<String> {
    diagnostics.iter().map(|diagnostic| diagnostic.message.to_string()).collect()
}

fn declared(world: &TestModeWorld, value: &Value) -> Option<Declared> {
    let Value::Dict(result) = value else { return None };
    let text = |key| match result.get(key) {
        Ok(Value::Str(text)) => Some(text.to_string()),
        _ => None,
    };
    Some(Declared {
        kind: text("kind")?,
        name: text("name")?,
        assertions: match result.get("assertions") {
            Ok(assertions) => serde_json::to_value(assertions).ok()?,
            Err(_) => Json::Null,
        },
        location: result.get("body").ok().and_then(|body| location_of(world, body)),
    })
}

/// クロージャの値は、定義された場所（引数リスト）の位置を持っている。
fn location_of(world: &TestModeWorld, body: &Value) -> Option<Location> {
    let Value::Func(body) = body else { return None };
    let span = body.span();
    let file = span.id()?;
    let start = world.range(span)?.start;
    let (line, column) = world.source(file).ok()?.lines().byte_to_line_column(start)?;
    Some(Location {
        package: match file.root() {
            VirtualRoot::Project => None,
            VirtualRoot::Package(spec) => Some(spec.to_string()),
        },
        file: file.vpath().get_without_slash().to_string(),
        line: line + 1,
        column: column + 1,
    })
}

/// ネットワークに接続しないダウンローダ。パッケージがローカルに無ければ解決は失敗する。
struct NoNetwork;

impl Downloader for NoNetwork {
    fn stream(&self, _key: &dyn Any, url: &str) -> io::Result<(Option<usize>, Box<dyn Read>)> {
        Err(io::Error::other(format!("offline: {url} is not fetched")))
    }
}

/// コンパイルの入口。どちらもプロジェクトルートからの相対パスで指す。
enum Entry<'a> {
    /// ディスクにある文書。
    Document(&'a str),
    /// モジュール。その `test-*` 関数を宣言に変える文書を、入口として組み立てる。
    TestsOfModule(&'a str),
}

/// 組み立てた入口の文書に付けるパス。ディスクに同じ名前のファイルがあっても読まない。
const MODULE_TESTS_DOCUMENT: &str = "typstest-module-tests.typ";

fn module_tests_document(module: &str) -> String {
    format!(
        "#import \"@preview/typstest:0.1.0\": module-tests\n\
         #import \"/{module}\" as target\n\
         #module-tests(target)\n"
    )
}

/// `sys.inputs` で実行モードを渡した状態で 1 つの文書をコンパイルするための環境。
struct TestModeWorld {
    library: LazyHash<Library>,
    fonts: FontStore,
    files: FileStore<SystemFiles>,
    main: FileId,
    /// 入口をディスクから読まないときの、入口の文書。
    assembled_main: Option<Source>,
}

impl TestModeWorld {
    fn new(root: &Path, entry: Entry, packages: &Path, mode: Mode) -> Self {
        let mut inputs = Dict::new();
        match mode {
            Mode::Generate => {}
            Mode::List => {
                inputs.insert("typstest".into(), "list".into_value());
            }
            Mode::RunAll => {
                inputs.insert("typstest".into(), "test".into_value());
            }
            Mode::RunOnly(name) => {
                inputs.insert("typstest".into(), "test".into_value());
                inputs.insert("typstest-only".into(), name.into_value());
            }
        }

        let mut fonts = FontStore::new();
        fonts.extend(typst_kit::fonts::embedded());

        let local_only = SystemPackages::from_parts(
            Some(FsPackages::new(packages)),
            None,
            UniversePackages::new(NoNetwork),
        );
        let in_project = |path: &str| {
            let path = VirtualPath::new(path).expect("プロジェクトルートからの相対パス");
            RootedPath::new(VirtualRoot::Project, path).intern()
        };
        let (main, assembled_main) = match entry {
            Entry::Document(path) => (in_project(path), None),
            Entry::TestsOfModule(module) => {
                let main = in_project(MODULE_TESTS_DOCUMENT);
                (main, Some(Source::new(main, module_tests_document(module))))
            }
        };
        Self {
            library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
            fonts,
            files: FileStore::new(SystemFiles::new(FsRoot::new(root.to_path_buf()), local_only)),
            main,
            assembled_main,
        }
    }
}

impl World for TestModeWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        match &self.assembled_main {
            Some(main) if id == self.main => Ok(main.clone()),
            _ => self.files.source(id),
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        match &self.assembled_main {
            Some(main) if id == self.main => Ok(Bytes::from_string(main.text().to_string())),
            _ => self.files.file(id),
        }
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}
