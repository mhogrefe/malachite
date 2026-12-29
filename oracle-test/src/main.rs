// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Differential testing of Malachite against FLINT and Azurite, without FFI: each Malachite demo's
// output is captured to a text file, and an oracle recomputes every line and fails on the first
// disagreement. The FLINT oracle is a small C program (the sources in `oracle/`) built against a
// FLINT source tree located through the `MALACHITE_FLINT_DIR` environment variable, defaulting to
// `../../flint-3.7.0-dev`, and against the MPFR installation that FLINT links, located through
// `MALACHITE_MPFR_DIR`, defaulting to Homebrew's `/opt/homebrew/opt/mpfr`. The Azurite oracle is
// the `oracle` executable of the Azurite repository (formally verified Lean arithmetic), located
// through `MALACHITE_AZURITE_DIR`, defaulting to `../../../azurite`. `cargo run --release -- flint`
// or `-- azurite` runs one backend; with no argument both run. The checks of a backend are
// collected first, ordered by the paths of the files that register their demos, and run on
// `MALACHITE_ORACLE_JOBS` workers (4 by default), with a `[done/total]` count; `-- plan` prints
// them without running anything. See README.md.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::mem;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

const MODES: [&str; 3] = ["exhaustive", "random", "special_random"];
const LIMIT: usize = 10000;
// Where each worker writes its demos' output, as `test-out-<worker>.txt`.
const OUT_DIR: &str = "target/oracle-out";

fn flint_dir() -> PathBuf {
    let dir =
        env::var("MALACHITE_FLINT_DIR").unwrap_or_else(|_| "../../flint-3.7.0-dev".to_string());
    fs::canonicalize(&dir).unwrap_or_else(|_| {
        panic!(
            "no built FLINT tree at {dir}; build one (bootstrap.sh, configure, make) or set \
            MALACHITE_FLINT_DIR"
        )
    })
}

fn mpfr_dir() -> PathBuf {
    let dir =
        env::var("MALACHITE_MPFR_DIR").unwrap_or_else(|_| "/opt/homebrew/opt/mpfr".to_string());
    fs::canonicalize(&dir).unwrap_or_else(|_| {
        panic!("no MPFR installation at {dir}; set MALACHITE_MPFR_DIR to the one that FLINT links")
    })
}

// Compiles the oracle sources in `oracle/` against the FLINT tree if the binary is missing or stale
// (judged against the newest source or header), returning the binary's path.
fn build_oracle() -> PathBuf {
    let flint = flint_dir();
    let mpfr = mpfr_dir();
    let binary = Path::new("target").join("flint-oracle");
    let mut sources = Vec::new();
    let mut newest = None;
    for entry in fs::read_dir("oracle").unwrap() {
        let path = entry.unwrap().path();
        match path.extension().and_then(|e| e.to_str()) {
            Some("c") => sources.push(path.clone()),
            Some("h") => {}
            _ => continue,
        }
        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        newest = Some(newest.map_or(modified, |n: std::time::SystemTime| n.max(modified)));
    }
    sources.sort();
    // The library counts as a source, and the binary is also stale if it was built against another
    // FLINT tree, which a stamp file next to it records.
    for lib in ["libflint.dylib", "libflint.so"] {
        if let Ok(meta) = fs::metadata(flint.join(lib)) {
            let modified = meta.modified().unwrap();
            newest = Some(newest.map_or(modified, |n: std::time::SystemTime| n.max(modified)));
        }
    }
    let stamp = Path::new("target").join("flint-oracle.flint-dir");
    let flint_name = flint.display().to_string();
    let stale = match (fs::metadata(&binary), newest) {
        (Ok(bin), Some(newest)) => {
            newest >= bin.modified().unwrap()
                || fs::read_to_string(&stamp).ok().as_deref() != Some(flint_name.as_str())
        }
        _ => true,
    };
    if stale {
        fs::create_dir_all("target").unwrap();
        let status = Command::new("cc")
            .arg("-O2")
            .arg("-Wall")
            .arg("-Wextra")
            .args(&sources)
            .arg("-o")
            .arg(&binary)
            .arg(format!("-I{}", mpfr.join("include").display()))
            .arg(format!(
                "-I{}",
                flint.join("build").join("include").display()
            ))
            .arg(format!("-L{}", flint.display()))
            .arg(format!("-Wl,-rpath,{}", flint.display()))
            .arg(format!("-L{}", mpfr.join("lib").display()))
            .arg(format!("-Wl,-rpath,{}", mpfr.join("lib").display()))
            .arg("-lflint")
            .arg("-lmpfr")
            .status()
            .expect("failed to run cc");
        assert!(status.success(), "failed to build flint-oracle");
        fs::write(&stamp, &flint_name).unwrap();
    }
    binary
}

// What a check hands to an oracle mode: the rows that a crate's unit tests record with
// `oracle_row!` (see `plan_test_rows`), or the output of one demo run.
enum CheckInput {
    TestRows {
        crate_dir: String,
        tests: Vec<String>,
        rows: PathBuf,
    },
    Demo {
        crate_dir: String,
        demo: String,
        gen_mode: &'static str,
        limit: usize,
    },
}

// One oracle check. The test functions only collect checks into `PLAN`; `run_plan` orders them,
// runs them on several workers, and reports progress.
struct Check {
    backend: &'static str,
    oracle: PathBuf,
    oracle_mode: String,
    input: CheckInput,
}

static PLAN: Mutex<Vec<Check>> = Mutex::new(Vec::new());

fn plan_check(backend: &'static str, oracle: &Path, oracle_mode: &str, input: CheckInput) {
    PLAN.lock().unwrap().push(Check {
        backend,
        oracle: oracle.to_path_buf(),
        oracle_mode: oracle_mode.to_string(),
        input,
    });
}

// Plans one check per generator mode: the demo's output, at most `limit` lines, read by the oracle
// mode `oracle_mode`.
fn plan_demo(
    backend: &'static str,
    oracle: &Path,
    crate_dir: &str,
    demo_name: &str,
    oracle_mode: &str,
    modes: &[&'static str],
    limit: usize,
) {
    for &gen_mode in modes {
        plan_check(
            backend,
            oracle,
            oracle_mode,
            CheckInput::Demo {
                crate_dir: crate_dir.to_string(),
                demo: demo_name.to_string(),
                gen_mode,
                limit,
            },
        );
    }
}

// Plans a Malachite demo in every generator mode, diffing each run's output against FLINT.
fn check_demo_against_flint(oracle: &Path, crate_dir: &str, demo_name: &str, flint_mode: &str) {
    plan_demo(
        "FLINT", oracle, crate_dir, demo_name, flint_mode, &MODES, LIMIT,
    );
}

// Like `check_demo_against_flint`, but with a line limit other than `LIMIT`, for demos whose lines
// are long.
fn check_demo_against_flint_with_limit(
    oracle: &Path,
    crate_dir: &str,
    demo_name: &str,
    flint_mode: &str,
    limit: usize,
) {
    plan_demo(
        "FLINT", oracle, crate_dir, demo_name, flint_mode, &MODES, limit,
    );
}

// Like `check_demo_against_flint_with_limit`, but only in the random modes, for demos that enlarge
// their generators' random sizes, which the exhaustive mode ignores.
fn check_demo_against_flint_random_modes_with_limit(
    oracle: &Path,
    crate_dir: &str,
    demo_name: &str,
    flint_mode: &str,
    limit: usize,
) {
    plan_demo(
        "FLINT",
        oracle,
        crate_dir,
        demo_name,
        flint_mode,
        &MODES[1..],
        limit,
    );
}

// Like `check_demo_against_flint_no_special`, but with a line limit other than `LIMIT`, for demos
// whose lines are long.
fn check_demo_against_flint_no_special_with_limit(
    oracle: &Path,
    crate_dir: &str,
    demo_name: &str,
    flint_mode: &str,
    limit: usize,
) {
    plan_demo(
        "FLINT",
        oracle,
        crate_dir,
        demo_name,
        flint_mode,
        &MODES[..2],
        limit,
    );
}

// For demos whose generators do not support the special_random mode, such as those built on
// primitive-integer generators declared with new_no_special.
fn check_demo_against_flint_no_special(
    oracle: &Path,
    crate_dir: &str,
    demo_name: &str,
    flint_mode: &str,
) {
    plan_demo(
        "FLINT",
        oracle,
        crate_dir,
        demo_name,
        flint_mode,
        &MODES[..2],
        LIMIT,
    );
}

// The crates whose unit tests may record rows with `oracle_row!`.
const TEST_CRATES: [&str; 4] = [
    "../malachite-base",
    "../malachite-nz",
    "../malachite-q",
    "../malachite-float",
];

// The string literal at the start of `s` (after whitespace) and the text after it, or `None`.
fn leading_string_literal(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start().strip_prefix('"')?;
    let end = s.find('"')?;
    Some((&s[..end], &s[end + 1..]))
}

// A top-level function or `macro_rules!` macro of a test file: its name, whether it is a `#[test]`,
// and the byte range from its first line to its closing brace (a `}` at the start of a line, as
// rustfmt leaves it), and that text. A test that passes a macro to `apply_to_unsigneds!` or the
// like mentions its name, so a row recorded in the macro reaches that test.
struct TopLevelFn<'a> {
    name: &'a str,
    is_test: bool,
    start: usize,
    end: usize,
    text: &'a str,
}

fn top_level_fns(text: &str) -> Vec<TopLevelFn<'_>> {
    let mut fns = Vec::new();
    let mut offset = 0;
    let mut attributes_are_test = false;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        if line.starts_with("#[") {
            attributes_are_test |= line.trim_end() == "#[test]";
            continue;
        }
        let is_test = mem::take(&mut attributes_are_test);
        let Some(rest) = line
            .strip_prefix("fn ")
            .or_else(|| line.strip_prefix("pub fn "))
            .or_else(|| line.strip_prefix("macro_rules! "))
        else {
            continue;
        };
        let name_end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let end = text[start..]
            .find("\n}")
            .map_or(text.len(), |e| start + e + 2);
        fns.push(TopLevelFn {
            name: &rest[..name_end],
            is_test,
            start,
            end,
            text: &text[start..end],
        });
    }
    fns
}

// Whether `text` mentions the identifier `name`.
fn mentions(text: &str, name: &str) -> bool {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(name).any(|(i, _)| {
        !text[..i].ends_with(is_ident) && !text[i + name.len()..].starts_with(is_ident)
    })
}

// The test functions that reach the byte at `position`: the test function containing it, or, when
// it is in a helper, the test functions that mention the helper, directly or through other helpers
// of the same file. `None` if there are none.
fn tests_reaching<'a>(fns: &[TopLevelFn<'a>], position: usize) -> Option<BTreeSet<&'a str>> {
    let first = fns
        .iter()
        .find(|f| f.start <= position && position < f.end)?;
    let mut tests = BTreeSet::new();
    // Items are told apart by position, since a helper macro may share its test's name.
    let mut seen = BTreeSet::from([first.start]);
    let mut pending = vec![first];
    while let Some(f) = pending.pop() {
        if f.is_test {
            tests.insert(f.name);
            continue;
        }
        for caller in fns {
            if !seen.contains(&caller.start) && mentions(caller.text, f.name) {
                seen.insert(caller.start);
                pending.push(caller);
            }
        }
    }
    if tests.is_empty() { None } else { Some(tests) }
}

// Plans one check per oracle mode of `backend` (`FLINT` or `Azurite`) that a crate's unit tests
// record rows in: every `oracle_row!("<backend>", "<mode>", ...)` call in the crate's `tests`
// directory adds the test function containing it to the tests that `run_plan` runs, with
// `MALACHITE_ORACLE_DUMP` set, before the checks start. See
// `malachite_base::test_util::oracle_rows`.
fn plan_test_rows(backend: &'static str, oracle: &Path) {
    let backend_name = backend.to_lowercase();
    for crate_dir in TEST_CRATES {
        let tests_dir = Path::new(crate_dir).join("tests");
        let mut tests_of_mode: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut dirs = vec![tests_dir.clone()];
        while let Some(dir) = dirs.pop() {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                    continue;
                }
                let text = fs::read_to_string(&path).unwrap();
                let fns = top_level_fns(&text);
                // The test's path in the test binary: the file's path under `tests`, without
                // `lib.rs` or `mod.rs`, then the function's name.
                let module: Vec<String> = path
                    .strip_prefix(&tests_dir)
                    .unwrap()
                    .with_extension("")
                    .iter()
                    .map(|c| c.to_str().unwrap().to_string())
                    .filter(|c| c != "lib" && c != "mod")
                    .collect();
                for (i, _) in text.match_indices("oracle_row!(") {
                    let args = &text[i + "oracle_row!(".len()..];
                    let (row_backend, rest) = leading_string_literal(args).unwrap_or_else(|| {
                        panic!("the backend of an oracle_row! call in {path:?} is not a literal")
                    });
                    let (mode, _) = rest
                        .trim_start()
                        .strip_prefix(',')
                        .and_then(leading_string_literal)
                        .unwrap_or_else(|| {
                            panic!("the mode of an oracle_row! call in {path:?} is not a literal")
                        });
                    if row_backend != backend_name {
                        continue;
                    }
                    let tests = tests_reaching(&fns, i).unwrap_or_else(|| {
                        panic!("no test function in {path:?} reaches an oracle_row! call")
                    });
                    for function in tests {
                        let mut test = module.clone();
                        test.push(function.to_string());
                        tests_of_mode
                            .entry(mode.to_string())
                            .or_default()
                            .insert(test.join("::"));
                    }
                }
            }
        }
        let crate_name = Path::new(crate_dir).file_name().unwrap().to_str().unwrap();
        for (mode, tests) in tests_of_mode {
            let rows = Path::new(OUT_DIR)
                .join("rows")
                .join(crate_name)
                .join(format!("{mode}.txt"));
            plan_check(
                backend,
                oracle,
                &mode,
                CheckInput::TestRows {
                    crate_dir: crate_dir.to_string(),
                    tests: tests.into_iter().collect(),
                    rows,
                },
            );
        }
    }
}

// Builds a crate's unit-test binary (`tests/lib.rs`) with the `oracle` feature and runs `tests` in
// it, with `MALACHITE_ORACLE_DUMP` set so that their `oracle_row!` calls write the files `rows`,
// emptied first. Panics if a test fails or a file stays empty.
fn record_test_rows(crate_dir: &str, tests: &BTreeSet<&str>, rows: &BTreeSet<&Path>) {
    for file in rows {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        File::create(file).unwrap_or_else(|e| panic!("cannot create {file:?}: {e}"));
    }
    let output = Command::new("cargo")
        .args(["test", "--no-run", "--test", "lib", "--features", "oracle"])
        .args([
            "--release",
            "-j",
            "4",
            "-q",
            "--message-format=json-render-diagnostics",
        ])
        .current_dir(crate_dir)
        .stderr(Stdio::inherit())
        .output()
        .expect("failed to run cargo");
    assert!(
        output.status.success(),
        "failed to build the unit tests of {crate_dir}"
    );
    let messages = String::from_utf8(output.stdout).unwrap();
    let binary = messages
        .lines()
        .filter(|line| {
            line.contains("\"reason\":\"compiler-artifact\"")
                && line.contains("\"kind\":[\"test\"]")
        })
        .find_map(|line| {
            let start = line.find("\"executable\":\"")?;
            let rest = &line[start + "\"executable\":\"".len()..];
            Some(PathBuf::from(&rest[..rest.find('"')?]))
        })
        .unwrap_or_else(|| panic!("cargo built no unit-test binary in {crate_dir}"));
    let dump = fs::canonicalize(rows.first().unwrap().parent().unwrap()).unwrap();
    let output = Command::new(&binary)
        .args(tests)
        .args(["--exact", "--test-threads", "4"])
        .env("MALACHITE_ORACLE_DUMP", &dump)
        .current_dir(crate_dir)
        .output()
        .unwrap_or_else(|e| panic!("failed to run {binary:?}: {e}"));
    assert!(
        output.status.success(),
        "the unit tests of {crate_dir} failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    for file in rows {
        assert_ne!(
            fs::metadata(file).unwrap().len(),
            0,
            "the unit tests of {crate_dir} recorded no rows in {file:?}"
        );
        leave_out_slow_rows(file);
    }
}

// Recorded rows that an oracle cannot check in reasonable time, as (oracle mode, row prefix). The
// unit tests still check them; only the oracle check leaves them out, and says how many it left.
const SLOW_TEST_ROWS: &[(&str, &str)] = &[];

// Removes the `SLOW_TEST_ROWS` of a recorded rows file, whose name is its oracle mode.
fn leave_out_slow_rows(file: &Path) {
    let mode = file.file_stem().unwrap().to_str().unwrap();
    let prefixes: Vec<&str> = SLOW_TEST_ROWS
        .iter()
        .filter(|(m, _)| *m == mode)
        .map(|(_, prefix)| *prefix)
        .collect();
    if prefixes.is_empty() {
        return;
    }
    let text = fs::read_to_string(file).unwrap();
    let mut kept = String::new();
    let mut left_out = 0;
    for line in text.lines() {
        if prefixes.iter().any(|prefix| line.starts_with(prefix)) {
            left_out += 1;
        } else {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    if left_out != 0 {
        fs::write(file, kept).unwrap();
        println!("leaving out {left_out} rows of {mode} that the oracle is too slow to check");
    }
}

// The demo-and-bench file that registers each of a crate's demos. Those files mirror the layout of
// the crate's sources, so ordering the checks by them orders them by the implementations' paths. A
// demo registered through a generic macro (`register_unsigned_demos!` and the like) is named
// `<function>_<type>`, so those registrations are kept as prefixes.
struct DemoSources {
    exact: HashMap<String, String>,
    generic: Vec<(String, String)>,
}

impl DemoSources {
    fn read(crate_dir: &str) -> DemoSources {
        let mut sources = DemoSources {
            exact: HashMap::new(),
            generic: Vec::new(),
        };
        let mut dirs = vec![Path::new(crate_dir).join("src/bin_util/demo_and_bench")];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    sources.read_file(&path);
                }
            }
        }
        sources
    }

    // Records the demos that one file registers: `register_demo!(runner, name)` and
    // `register_<kind>_demos!(runner, name, ...)`.
    fn read_file(&mut self, path: &Path) {
        let file = path.to_str().unwrap().to_string();
        let text = fs::read_to_string(path).unwrap();
        let mut rest = text.as_str();
        while let Some(start) = rest.find("register_") {
            rest = &rest[start + "register_".len()..];
            let Some(bang) = rest.find("!(") else {
                break;
            };
            let kind = &rest[..bang];
            if !kind.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                continue;
            }
            let Some(close) = rest[bang..].find(')') else {
                break;
            };
            let args: Vec<&str> = rest[bang + 2..bang + close]
                .split(',')
                .map(str::trim)
                .collect();
            if args.len() >= 2 {
                if kind == "demo" {
                    self.exact.insert(args[1].to_string(), file.clone());
                } else if kind.ends_with("_demos") {
                    self.generic.push((args[1].to_string(), file.clone()));
                }
            }
            rest = &rest[bang + close..];
        }
    }

    fn file_of(&self, demo: &str) -> Option<&str> {
        if let Some(file) = self.exact.get(demo) {
            return Some(file);
        }
        self.generic
            .iter()
            .filter(|(prefix, _)| {
                demo.len() > prefix.len()
                    && demo.starts_with(prefix.as_str())
                    && demo.as_bytes()[prefix.len()] == b'_'
            })
            .max_by_key(|(prefix, _)| prefix.len())
            .map(|(_, file)| file.as_str())
    }
}

// Takes the planned checks and orders them: the unit-test rows first, by path, and then the demos,
// by the path of the file that registers each one, keeping the planned order within a file. Panics,
// before anything runs, if a planned demo is not registered, even one that the filter drops.
fn take_ordered_plan() -> Vec<Check> {
    let checks = mem::take(&mut *PLAN.lock().unwrap());
    let mut sources: HashMap<String, DemoSources> = HashMap::new();
    let mut unregistered = Vec::new();
    let mut keyed = Vec::new();
    for (index, check) in checks.into_iter().enumerate() {
        let key = match &check.input {
            CheckInput::TestRows { rows: file, .. } => (0, file.to_str().unwrap().to_string()),
            CheckInput::Demo {
                crate_dir, demo, ..
            } => {
                let crate_sources = sources
                    .entry(crate_dir.clone())
                    .or_insert_with(|| DemoSources::read(crate_dir));
                match crate_sources.file_of(demo) {
                    Some(file) => (1, file.to_string()),
                    None => {
                        unregistered.push(format!("{demo} ({crate_dir})"));
                        (2, String::new())
                    }
                }
            }
        };
        keyed.push((key, index, check));
    }
    unregistered.sort();
    unregistered.dedup();
    assert!(
        unregistered.is_empty(),
        "planned demos that no demo-and-bench file registers: {unregistered:?}"
    );
    keyed.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    // `MALACHITE_ORACLE_FILTER` keeps only the checks whose description contains it, for a quick
    // run while working on one function.
    let filter = env::var("MALACHITE_ORACLE_FILTER").unwrap_or_default();
    keyed
        .into_iter()
        .map(|(_, _, check)| check)
        .filter(|check| describe(check).contains(&filter))
        .collect()
}

fn describe(check: &Check) -> String {
    match &check.input {
        CheckInput::TestRows {
            crate_dir, tests, ..
        } => format!(
            "unit-test rows of {crate_dir} ({}) in mode {}",
            tests.join(", "),
            check.oracle_mode
        ),
        CheckInput::Demo { demo, gen_mode, .. } => format!(
            "{demo} in mode {gen_mode} against {} ({})",
            check.backend, check.oracle_mode
        ),
    }
}

// Prints the ordered checks without running anything.
fn print_plan() {
    let checks = take_ordered_plan();
    let total = checks.len();
    for (i, check) in checks.iter().enumerate() {
        println!("[{}/{total}] {}", i + 1, describe(check));
    }
}

// How a crate's demos are run: its demo binary directly, built once before the checks start, or, if
// running the binary directly failed to load a library (a binary that links a library through
// `@rpath` needs the library path that `cargo run` sets), through `cargo run`.
struct DemoRunner {
    crate_dir: String,
    binary: PathBuf,
    through_cargo: AtomicBool,
}

const CARGO_BUILD_ARGS: [&str; 6] = ["--release", "-j", "4", "--features", "bin_build", "-q"];

// Builds a crate's demo binary (a no-op when it is up to date), returning its path, which Cargo
// reports as the `executable` of the bin target's `compiler-artifact` message.
fn build_demo_binary(crate_dir: &str) -> PathBuf {
    let output = Command::new("cargo")
        .arg("build")
        .args(CARGO_BUILD_ARGS)
        .arg("--message-format=json-render-diagnostics")
        .current_dir(crate_dir)
        .stderr(Stdio::inherit())
        .output()
        .expect("failed to run cargo");
    assert!(
        output.status.success(),
        "failed to build the demo binary of {crate_dir}"
    );
    let messages = String::from_utf8(output.stdout).unwrap();
    for line in messages.lines() {
        if line.contains("\"reason\":\"compiler-artifact\"") && line.contains("\"kind\":[\"bin\"]")
        {
            if let Some(start) = line.find("\"executable\":\"") {
                let rest = &line[start + "\"executable\":\"".len()..];
                return PathBuf::from(&rest[..rest.find('"').unwrap()]);
            }
        }
    }
    panic!("cargo built no demo binary in {crate_dir}");
}

// Runs a demo, writing its output to `out` and returning what it wrote to stderr.
fn run_demo(
    runner: &DemoRunner,
    demo: &str,
    gen_mode: &str,
    limit: usize,
    out: &Path,
) -> Result<Vec<u8>, String> {
    let limit = limit.to_string();
    let args = ["-l", &limit, "-m", gen_mode, "-d", demo];
    let create = || File::create(out).unwrap_or_else(|e| panic!("cannot create {out:?}: {e}"));
    if !runner.through_cargo.load(Ordering::Relaxed) {
        let output = Command::new(&runner.binary)
            .args(args)
            .current_dir(&runner.crate_dir)
            .stdout(create())
            .output()
            .map_err(|e| format!("failed to run {:?}: {e}", runner.binary))?;
        if output.status.success() {
            return Ok(output.stderr);
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !stderr.contains("dyld") {
            return Err(format!("the demo failed ({}):\n{stderr}", output.status));
        }
        if !runner.through_cargo.swap(true, Ordering::Relaxed) {
            eprintln!(
                "the demo binary of {} did not load a library; running its demos through \
                `cargo run`:\n{stderr}",
                runner.crate_dir
            );
        }
    }
    let output = Command::new("cargo")
        .arg("run")
        .args(CARGO_BUILD_ARGS)
        .arg("--")
        .args(args)
        .current_dir(&runner.crate_dir)
        .stdout(create())
        .output()
        .map_err(|e| format!("failed to run cargo: {e}"))?;
    if output.status.success() {
        Ok(output.stderr)
    } else {
        Err(format!(
            "the demo failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

// Runs one check, using `out` for a demo's output, and returns everything the demo and the oracle
// printed besides the demo's output.
fn run_check(
    check: &Check,
    runners: &HashMap<String, DemoRunner>,
    out: &Path,
) -> Result<Vec<u8>, String> {
    let mut printed = Vec::new();
    let input = match &check.input {
        CheckInput::TestRows { rows, .. } => rows.as_path(),
        CheckInput::Demo {
            crate_dir,
            demo,
            gen_mode,
            limit,
        } => {
            printed = run_demo(&runners[crate_dir], demo, gen_mode, *limit, out)?;
            out
        }
    };
    let output = Command::new(&check.oracle)
        .arg(&check.oracle_mode)
        .arg(input)
        .output()
        .map_err(|e| format!("failed to run the {} oracle: {e}", check.backend))?;
    printed.extend_from_slice(&output.stdout);
    printed.extend_from_slice(&output.stderr);
    if output.status.success() {
        Ok(printed)
    } else {
        Err(format!(
            "the {} oracle failed in mode {} ({}) on {}:\n{}",
            check.backend,
            check.oracle_mode,
            output.status,
            input.display(),
            String::from_utf8_lossy(&printed)
        ))
    }
}

// The number of checks run at once: `MALACHITE_ORACLE_JOBS`, or 4.
fn jobs() -> usize {
    env::var("MALACHITE_ORACLE_JOBS").map_or(4, |jobs| match jobs.parse() {
        Ok(jobs) if jobs > 0 => jobs,
        _ => panic!("MALACHITE_ORACLE_JOBS must be a positive integer, not {jobs:?}"),
    })
}

// Runs the planned checks in order on `jobs()` workers, each writing its demos' output to its own
// file in `OUT_DIR`, and prints `[done/total]` with each result. After the first failure no new
// check starts; the checks already running finish, and then the run exits with an error.
fn run_plan() {
    let checks = take_ordered_plan();
    let total = checks.len();
    let mut test_rows: BTreeMap<&str, (BTreeSet<&str>, BTreeSet<&Path>)> = BTreeMap::new();
    for check in &checks {
        if let CheckInput::TestRows {
            crate_dir,
            tests,
            rows,
        } = &check.input
        {
            let entry = test_rows.entry(crate_dir).or_default();
            entry.0.extend(tests.iter().map(String::as_str));
            entry.1.insert(rows);
        }
    }
    for (crate_dir, (tests, rows)) in &test_rows {
        record_test_rows(crate_dir, tests, rows);
    }
    let mut runners = HashMap::new();
    for check in &checks {
        if let CheckInput::Demo { crate_dir, .. } = &check.input {
            if !runners.contains_key(crate_dir) {
                let runner = DemoRunner {
                    crate_dir: crate_dir.clone(),
                    binary: build_demo_binary(crate_dir),
                    through_cargo: AtomicBool::new(false),
                };
                runners.insert(crate_dir.clone(), runner);
            }
        }
    }
    fs::create_dir_all(OUT_DIR).unwrap();
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    // `MALACHITE_ORACLE_KEEP_GOING` runs every check even after failures, printing each failure as
    // it happens and all of them at the end; a failed demo's output is kept in its own file.
    let keep_going = env::var_os("MALACHITE_ORACLE_KEEP_GOING").is_some();
    let failure: Mutex<Vec<String>> = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for worker in 0..jobs() {
            let (checks, runners, next, done, failure) =
                (&checks, &runners, &next, &done, &failure);
            scope.spawn(move || {
                let out = Path::new(OUT_DIR).join(format!("test-out-{worker}.txt"));
                while keep_going || failure.lock().unwrap().is_empty() {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= total {
                        break;
                    }
                    let check = &checks[i];
                    let result = run_check(check, runners, &out);
                    let n = done.fetch_add(1, Ordering::Relaxed) + 1;
                    match result {
                        Ok(printed) => {
                            let mut stdout = io::stdout().lock();
                            writeln!(stdout, "[{n}/{total}] testing {}", describe(check)).unwrap();
                            stdout.write_all(&printed).unwrap();
                        }
                        Err(message) => {
                            let mut failure = failure.lock().unwrap();
                            if keep_going || failure.is_empty() {
                                let demo_output = match check.input {
                                    CheckInput::TestRows { ref rows, .. } => {
                                        format!(" (the recorded rows are in {})", rows.display())
                                    }
                                    CheckInput::Demo { .. } if keep_going => {
                                        let kept =
                                            Path::new(OUT_DIR).join(format!("failed-{n}.txt"));
                                        fs::copy(&out, &kept).unwrap();
                                        format!(" (the demo's output is in {})", kept.display())
                                    }
                                    CheckInput::Demo { .. } => {
                                        format!(" (the demo's output is in {})", out.display())
                                    }
                                };
                                let message = format!(
                                    "[{n}/{total}] {} failed{demo_output}: {message}",
                                    describe(check)
                                );
                                if keep_going {
                                    println!("{message}");
                                }
                                failure.push(message);
                            }
                        }
                    }
                }
            });
        }
    });
    let failures = failure.into_inner().unwrap();
    if !failures.is_empty() {
        if keep_going {
            eprintln!("{} of {total} checks failed:", failures.len());
        }
        for message in &failures {
            eprintln!("{message}");
        }
        process::exit(1);
    }
}

fn azurite_dir() -> PathBuf {
    let dir = env::var("MALACHITE_AZURITE_DIR").unwrap_or_else(|_| "../../../azurite".to_string());
    fs::canonicalize(&dir).unwrap_or_else(|_| {
        panic!("no Azurite checkout at {dir}; clone github.com/mhogrefe/azurite or set MALACHITE_AZURITE_DIR")
    })
}

// Builds Azurite's `oracle` executable with `lake` (a no-op when it is up to date), returning its
// path.
fn build_azurite_oracle() -> PathBuf {
    let azurite = azurite_dir();
    let status = Command::new("lake")
        .arg("build")
        .arg("oracle")
        .env("LEAN_NUM_THREADS", "4")
        .current_dir(&azurite)
        .status()
        .expect("failed to run lake; is the Lean toolchain (elan) installed?");
    assert!(status.success(), "failed to build the Azurite oracle");
    let binary = azurite
        .join(".lake")
        .join("build")
        .join("bin")
        .join("oracle");
    assert!(
        binary.exists(),
        "lake built the Azurite oracle but {binary:?} is missing"
    );
    binary
}

// Plans a Malachite demo in the given generator modes, checking each run's output against Azurite.
fn check_demo_against_azurite_in_modes(
    oracle: &Path,
    crate_dir: &str,
    demo_name: &str,
    azurite_mode: &str,
    modes: &[&'static str],
) {
    check_demo_against_azurite_with_limit(oracle, crate_dir, demo_name, azurite_mode, modes, LIMIT);
}

// Like `check_demo_against_azurite_in_modes`, but with a line limit other than `LIMIT`, for demos
// whose lines are slow to compute.
fn check_demo_against_azurite_with_limit(
    oracle: &Path,
    crate_dir: &str,
    demo_name: &str,
    azurite_mode: &str,
    modes: &[&'static str],
    limit: usize,
) {
    plan_demo(
        "Azurite",
        oracle,
        crate_dir,
        demo_name,
        azurite_mode,
        modes,
        limit,
    );
}

// Plans a Malachite demo in every generator mode, checking each run's output against Azurite.
fn check_demo_against_azurite(oracle: &Path, crate_dir: &str, demo_name: &str, azurite_mode: &str) {
    check_demo_against_azurite_in_modes(oracle, crate_dir, demo_name, azurite_mode, &MODES);
}

// The Natural demos checked against Azurite, with the oracle mode that reads each one. The modes
// follow the rows of the "Malachite for Azurite Users: Naturals" mapping page.
const AZURITE_NATURAL_STAGES: &[(&str, &str)] = &[
    ("demo_natural_add", "az_nat_add"),
    ("demo_natural_add_val_ref", "az_nat_add"),
    ("demo_natural_add_ref_val", "az_nat_add"),
    ("demo_natural_add_ref_ref", "az_nat_add"),
    ("demo_natural_and", "az_nat_and"),
    ("demo_natural_and_val_ref", "az_nat_and"),
    ("demo_natural_and_ref_val", "az_nat_and"),
    ("demo_natural_and_ref_ref", "az_nat_and"),
    ("demo_natural_or", "az_nat_or"),
    ("demo_natural_or_val_ref", "az_nat_or"),
    ("demo_natural_or_ref_val", "az_nat_or"),
    ("demo_natural_or_ref_ref", "az_nat_or"),
    ("demo_natural_xor", "az_nat_xor"),
    ("demo_natural_xor_val_ref", "az_nat_xor"),
    ("demo_natural_xor_ref_val", "az_nat_xor"),
    ("demo_natural_xor_ref_ref", "az_nat_xor"),
    ("demo_natural_not", "az_nat_not"),
    ("demo_natural_not_ref", "az_nat_not"),
    ("demo_natural_sub", "az_nat_sub"),
    ("demo_natural_sub_val_ref", "az_nat_sub"),
    ("demo_natural_sub_ref_val", "az_nat_sub"),
    ("demo_natural_sub_ref_ref", "az_nat_sub"),
    ("demo_natural_saturating_sub", "az_nat_saturating_sub"),
    (
        "demo_natural_saturating_sub_val_ref",
        "az_nat_saturating_sub",
    ),
    (
        "demo_natural_saturating_sub_ref_val",
        "az_nat_saturating_sub",
    ),
    (
        "demo_natural_saturating_sub_ref_ref",
        "az_nat_saturating_sub",
    ),
    ("demo_natural_mul", "az_nat_mul"),
    ("demo_natural_mul_val_ref", "az_nat_mul"),
    ("demo_natural_mul_ref_val", "az_nat_mul"),
    ("demo_natural_mul_ref_ref", "az_nat_mul"),
    ("demo_natural_square", "az_nat_square"),
    ("demo_natural_checked_sub", "az_nat_checked_sub"),
    ("demo_natural_checked_sub_val_ref", "az_nat_checked_sub"),
    ("demo_natural_checked_sub_ref_val", "az_nat_checked_sub"),
    ("demo_natural_checked_sub_ref_ref", "az_nat_checked_sub"),
    ("demo_natural_abs_squared", "az_nat_abs_squared"),
    ("demo_natural_abs_squared_ref", "az_nat_abs_squared"),
    ("demo_natural_abs_squared_assign", "az_nat_abs_squared"),
    ("demo_natural_add_mul_assign", "az_nat_add_mul"),
    ("demo_natural_add_mul_assign_val_ref", "az_nat_add_mul"),
    ("demo_natural_add_mul_assign_ref_val", "az_nat_add_mul"),
    ("demo_natural_add_mul_assign_ref_ref", "az_nat_add_mul"),
    ("demo_natural_add_mul", "az_nat_add_mul"),
    ("demo_natural_add_mul_val_val_ref", "az_nat_add_mul"),
    ("demo_natural_add_mul_val_ref_val", "az_nat_add_mul"),
    ("demo_natural_add_mul_val_ref_ref", "az_nat_add_mul"),
    ("demo_natural_add_mul_ref_ref_ref", "az_nat_add_mul"),
    ("demo_natural_add_mul_shl", "az_nat_add_mul_shl"),
    ("demo_natural_add_mul_shl_ref", "az_nat_add_mul_shl"),
    ("demo_natural_add_mul_shl_assign", "az_nat_add_mul_shl"),
    ("demo_natural_sub_mul_assign", "az_nat_sub_mul"),
    ("demo_natural_sub_mul_assign_val_ref", "az_nat_sub_mul"),
    ("demo_natural_sub_mul_assign_ref_val", "az_nat_sub_mul"),
    ("demo_natural_sub_mul_assign_ref_ref", "az_nat_sub_mul"),
    ("demo_natural_sub_mul", "az_nat_sub_mul"),
    ("demo_natural_sub_mul_val_val_ref", "az_nat_sub_mul"),
    ("demo_natural_sub_mul_val_ref_val", "az_nat_sub_mul"),
    ("demo_natural_sub_mul_val_ref_ref", "az_nat_sub_mul"),
    ("demo_natural_sub_mul_ref_ref_ref", "az_nat_sub_mul"),
    ("demo_natural_checked_sub_mul", "az_nat_checked_sub_mul"),
    (
        "demo_natural_checked_sub_mul_val_val_ref",
        "az_nat_checked_sub_mul",
    ),
    (
        "demo_natural_checked_sub_mul_val_ref_val",
        "az_nat_checked_sub_mul",
    ),
    (
        "demo_natural_checked_sub_mul_val_ref_ref",
        "az_nat_checked_sub_mul",
    ),
    (
        "demo_natural_checked_sub_mul_ref_ref_ref",
        "az_nat_checked_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul",
        "az_nat_saturating_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul_val_val_ref",
        "az_nat_saturating_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul_val_ref_val",
        "az_nat_saturating_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul_val_ref_ref",
        "az_nat_saturating_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul_ref_ref_ref",
        "az_nat_saturating_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul_assign",
        "az_nat_saturating_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul_assign_val_ref",
        "az_nat_saturating_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul_assign_ref_val",
        "az_nat_saturating_sub_mul",
    ),
    (
        "demo_natural_saturating_sub_mul_assign_ref_ref",
        "az_nat_saturating_sub_mul",
    ),
    ("demo_natural_mul_add_mul", "az_nat_mul_add_mul"),
    (
        "demo_natural_mul_add_mul_val_val_val_ref",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_val_val_ref_val",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_val_val_ref_ref",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_val_ref_val_val",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_val_ref_val_ref",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_val_ref_ref_val",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_val_ref_ref_ref",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_ref_ref_ref_ref",
        "az_nat_mul_add_mul",
    ),
    ("demo_natural_mul_add_mul_assign", "az_nat_mul_add_mul"),
    (
        "demo_natural_mul_add_mul_assign_val_val_ref",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_assign_val_ref_val",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_assign_val_ref_ref",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_assign_ref_val_val",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_assign_ref_val_ref",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_assign_ref_ref_val",
        "az_nat_mul_add_mul",
    ),
    (
        "demo_natural_mul_add_mul_assign_ref_ref_ref",
        "az_nat_mul_add_mul",
    ),
    ("demo_natural_mul_sub_mul", "az_nat_mul_sub_mul"),
    (
        "demo_natural_mul_sub_mul_val_val_val_ref",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_val_val_ref_val",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_val_val_ref_ref",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_val_ref_val_val",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_val_ref_val_ref",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_val_ref_ref_val",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_val_ref_ref_ref",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_ref_ref_ref_ref",
        "az_nat_mul_sub_mul",
    ),
    ("demo_natural_mul_sub_mul_assign", "az_nat_mul_sub_mul"),
    (
        "demo_natural_mul_sub_mul_assign_val_val_ref",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_assign_val_ref_val",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_assign_val_ref_ref",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_assign_ref_val_val",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_assign_ref_val_ref",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_assign_ref_ref_val",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_mul_sub_mul_assign_ref_ref_ref",
        "az_nat_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul",
        "az_nat_checked_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul_val_val_val_ref",
        "az_nat_checked_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul_val_val_ref_val",
        "az_nat_checked_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul_val_val_ref_ref",
        "az_nat_checked_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul_val_ref_val_val",
        "az_nat_checked_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul_val_ref_val_ref",
        "az_nat_checked_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul_val_ref_ref_val",
        "az_nat_checked_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul_val_ref_ref_ref",
        "az_nat_checked_mul_sub_mul",
    ),
    (
        "demo_natural_checked_mul_sub_mul_ref_ref_ref_ref",
        "az_nat_checked_mul_sub_mul",
    ),
    ("demo_natural_average", "az_nat_average"),
    ("demo_natural_average_assign", "az_nat_average"),
    ("demo_natural_average_round", "az_nat_average_round"),
    ("demo_natural_average_round_assign", "az_nat_average_round"),
    (
        "demo_natural_saturating_mul_sub_mul",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_val_val_val_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_val_val_ref_val",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_val_val_ref_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_val_ref_val_val",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_val_ref_val_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_val_ref_ref_val",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_val_ref_ref_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_ref_ref_ref_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_assign",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_assign_val_val_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_assign_val_ref_val",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_assign_val_ref_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_assign_ref_val_val",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_assign_ref_val_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_assign_ref_ref_val",
        "az_nat_saturating_mul_sub_mul",
    ),
    (
        "demo_natural_saturating_mul_sub_mul_assign_ref_ref_ref",
        "az_nat_saturating_mul_sub_mul",
    ),
    ("demo_natural_square_ref", "az_nat_square"),
    ("demo_natural_pow", "az_nat_pow"),
    ("demo_natural_pow_ref", "az_nat_pow"),
    ("demo_natural_div", "az_nat_div"),
    ("demo_natural_div_val_ref", "az_nat_div"),
    ("demo_natural_div_ref_val", "az_nat_div"),
    ("demo_natural_div_ref_ref", "az_nat_div"),
    ("demo_natural_mod", "az_nat_mod"),
    ("demo_natural_mod_val_ref", "az_nat_mod"),
    ("demo_natural_mod_ref_val", "az_nat_mod"),
    ("demo_natural_mod_ref_ref", "az_nat_mod"),
    ("demo_natural_rem", "az_nat_mod"),
    ("demo_natural_rem_ref_ref", "az_nat_mod"),
    ("demo_natural_div_mod", "az_nat_div_mod"),
    ("demo_natural_div_mod_val_ref", "az_nat_div_mod"),
    ("demo_natural_div_mod_ref_val", "az_nat_div_mod"),
    ("demo_natural_div_mod_ref_ref", "az_nat_div_mod"),
    ("demo_natural_div_rem", "az_nat_div_mod"),
    ("demo_natural_div_rem_ref_ref", "az_nat_div_mod"),
    ("demo_natural_div_round", "az_nat_div_round"),
    ("demo_natural_div_round_val_ref", "az_nat_div_round"),
    ("demo_natural_div_round_ref_val", "az_nat_div_round"),
    ("demo_natural_div_round_ref_ref", "az_nat_div_round"),
    ("demo_natural_shr_round_unsigned_u8", "az_nat_shr_round"),
    ("demo_natural_shr_round_unsigned_u64", "az_nat_shr_round"),
    (
        "demo_natural_shr_round_unsigned_ref_u64",
        "az_nat_shr_round",
    ),
    ("demo_natural_shr_round_signed_i8", "az_nat_shr_round"),
    ("demo_natural_shr_round_signed_i64", "az_nat_shr_round"),
    (
        "demo_natural_shr_round_with_ordering",
        "az_nat_shr_round_with_ordering",
    ),
    (
        "demo_natural_shr_round_with_ordering_ref",
        "az_nat_shr_round_with_ordering",
    ),
    (
        "demo_natural_shr_round_with_ordering_assign",
        "az_nat_shr_round_with_ordering",
    ),
    ("demo_natural_shr_round_signed_ref_i64", "az_nat_shr_round"),
    ("demo_natural_shl_round_i8", "az_nat_shl_round"),
    ("demo_natural_shl_round_i64", "az_nat_shl_round"),
    ("demo_natural_shl_round_ref_i8", "az_nat_shl_round"),
    ("demo_natural_shl_round_ref_i64", "az_nat_shl_round"),
    ("demo_natural_shl_round_assign_i8", "az_nat_shl_round"),
    ("demo_natural_shl_round_assign_i64", "az_nat_shl_round"),
    ("demo_natural_mul_shr_round", "az_nat_mul_shr_round"),
    ("demo_natural_mul_shr_round_ref_ref", "az_nat_mul_shr_round"),
    ("demo_natural_mul_shr_round_assign", "az_nat_mul_shr_round"),
    (
        "demo_natural_round_to_multiple_assign",
        "az_nat_round_to_multiple",
    ),
    (
        "demo_natural_round_to_multiple_assign_ref",
        "az_nat_round_to_multiple",
    ),
    ("demo_natural_round_to_multiple", "az_nat_round_to_multiple"),
    (
        "demo_natural_round_to_multiple_val_ref",
        "az_nat_round_to_multiple",
    ),
    (
        "demo_natural_round_to_multiple_ref_val",
        "az_nat_round_to_multiple",
    ),
    (
        "demo_natural_round_to_multiple_ref_ref",
        "az_nat_round_to_multiple",
    ),
    (
        "demo_natural_round_to_multiple_of_power_of_2_assign",
        "az_nat_round_to_multiple_of_power_of_2",
    ),
    (
        "demo_natural_round_to_multiple_of_power_of_2",
        "az_nat_round_to_multiple_of_power_of_2",
    ),
    (
        "demo_natural_round_to_multiple_of_power_of_2_ref",
        "az_nat_round_to_multiple_of_power_of_2",
    ),
    ("demo_natural_checked_div", "az_nat_checked_div"),
    ("demo_natural_checked_div_val_ref", "az_nat_checked_div"),
    ("demo_natural_checked_div_ref_val", "az_nat_checked_div"),
    ("demo_natural_checked_div_ref_ref", "az_nat_checked_div"),
    (
        "demo_natural_ceiling_div_assign_neg_mod",
        "az_nat_ceiling_div_neg_mod",
    ),
    (
        "demo_natural_ceiling_div_assign_neg_mod_ref",
        "az_nat_ceiling_div_neg_mod",
    ),
    (
        "demo_natural_ceiling_div_neg_mod",
        "az_nat_ceiling_div_neg_mod",
    ),
    (
        "demo_natural_ceiling_div_neg_mod_val_ref",
        "az_nat_ceiling_div_neg_mod",
    ),
    (
        "demo_natural_ceiling_div_neg_mod_ref_val",
        "az_nat_ceiling_div_neg_mod",
    ),
    (
        "demo_natural_ceiling_div_neg_mod_ref_ref",
        "az_nat_ceiling_div_neg_mod",
    ),
    ("demo_natural_neg_mod_assign", "az_nat_neg_mod"),
    ("demo_natural_neg_mod_assign_ref", "az_nat_neg_mod"),
    ("demo_natural_neg_mod", "az_nat_neg_mod"),
    ("demo_natural_neg_mod_val_ref", "az_nat_neg_mod"),
    ("demo_natural_neg_mod_ref_val", "az_nat_neg_mod"),
    ("demo_natural_neg_mod_ref_ref", "az_nat_neg_mod"),
    ("demo_natural_div_exact_assign", "az_nat_div_exact"),
    ("demo_natural_div_exact_assign_ref", "az_nat_div_exact"),
    ("demo_natural_div_exact", "az_nat_div_exact"),
    ("demo_natural_div_exact_val_ref", "az_nat_div_exact"),
    ("demo_natural_div_exact_ref_val", "az_nat_div_exact"),
    ("demo_natural_div_exact_ref_ref", "az_nat_div_exact"),
    ("demo_natural_sign", "az_nat_sign"),
    ("demo_natural_abs_diff", "az_nat_abs_diff"),
    ("demo_natural_abs_diff_val_ref", "az_nat_abs_diff"),
    ("demo_natural_abs_diff_ref_val", "az_nat_abs_diff"),
    ("demo_natural_abs_diff_ref_ref", "az_nat_abs_diff"),
    ("demo_natural_abs_diff_assign", "az_nat_abs_diff"),
    ("demo_natural_abs_diff_assign_ref", "az_nat_abs_diff"),
    ("demo_natural_is_unit", "az_nat_is_unit"),
    ("demo_natural_conjugate", "az_nat_conjugate"),
    ("demo_natural_conjugate_ref", "az_nat_conjugate"),
    ("demo_natural_conjugate_assign", "az_nat_conjugate"),
    ("demo_natural_canonicalize_unit", "az_nat_canonicalize_unit"),
    (
        "demo_natural_canonicalize_unit_ref",
        "az_nat_canonicalize_unit",
    ),
    (
        "demo_natural_canonicalize_unit_assign",
        "az_nat_canonicalize_unit",
    ),
    (
        "demo_natural_canonicalize_gaussian_unit",
        "az_nat_canonicalize_gaussian_unit",
    ),
    (
        "demo_natural_canonicalize_gaussian_unit_ref",
        "az_nat_canonicalize_gaussian_unit",
    ),
    (
        "demo_natural_canonicalize_gaussian_unit_assign",
        "az_nat_canonicalize_gaussian_unit",
    ),
    (
        "demo_natural_canonical_unit_i_pow",
        "az_nat_canonical_unit_i_pow",
    ),
    ("demo_natural_gcd", "az_nat_gcd"),
    ("demo_natural_gcd_val_ref", "az_nat_gcd"),
    ("demo_natural_gcd_ref_val", "az_nat_gcd"),
    ("demo_natural_gcd_ref_ref", "az_nat_gcd"),
    ("demo_natural_gcd_assign", "az_nat_gcd"),
    ("demo_natural_gcd_assign_ref", "az_nat_gcd"),
    ("demo_natural_gcd_2", "az_nat_gcd"),
    ("demo_natural_lcm", "az_nat_lcm"),
    ("demo_natural_lcm_val_ref", "az_nat_lcm"),
    ("demo_natural_lcm_ref_val", "az_nat_lcm"),
    ("demo_natural_lcm_ref_ref", "az_nat_lcm"),
    ("demo_natural_lcm_assign", "az_nat_lcm"),
    ("demo_natural_lcm_assign_ref", "az_nat_lcm"),
    ("demo_natural_coprime_with", "az_nat_coprime_with"),
    ("demo_natural_coprime_with_ref_ref", "az_nat_coprime_with"),
    ("demo_natural_coprime_with_val_ref", "az_nat_coprime_with"),
    ("demo_natural_coprime_with_ref_val", "az_nat_coprime_with"),
    ("demo_natural_mod_inverse", "az_nat_mod_inverse"),
    ("demo_natural_mod_inverse_ref_ref", "az_nat_mod_inverse"),
    ("demo_natural_jacobi_symbol", "az_nat_jacobi_symbol"),
    ("demo_natural_jacobi_symbol_ref_ref", "az_nat_jacobi_symbol"),
    ("demo_natural_jacobi_symbol_val_ref", "az_nat_jacobi_symbol"),
    ("demo_natural_jacobi_symbol_ref_val", "az_nat_jacobi_symbol"),
    ("demo_natural_legendre_symbol", "az_nat_legendre_symbol"),
    (
        "demo_natural_legendre_symbol_val_ref",
        "az_nat_legendre_symbol",
    ),
    (
        "demo_natural_legendre_symbol_ref_val",
        "az_nat_legendre_symbol",
    ),
    (
        "demo_natural_legendre_symbol_ref_ref",
        "az_nat_legendre_symbol",
    ),
    ("demo_natural_kronecker_symbol", "az_nat_kronecker_symbol"),
    (
        "demo_natural_kronecker_symbol_val_ref",
        "az_nat_kronecker_symbol",
    ),
    (
        "demo_natural_kronecker_symbol_ref_val",
        "az_nat_kronecker_symbol",
    ),
    (
        "demo_natural_kronecker_symbol_ref_ref",
        "az_nat_kronecker_symbol",
    ),
    ("demo_natural_multi_crt", "az_nat_multi_crt"),
    ("demo_natural_mod_power_of_2", "az_nat_mod_power_of_2"),
    ("demo_natural_mod_power_of_2_ref", "az_nat_mod_power_of_2"),
    (
        "demo_natural_mod_power_of_2_add",
        "az_nat_mod_power_of_2_add",
    ),
    (
        "demo_natural_mod_power_of_2_add_ref_ref",
        "az_nat_mod_power_of_2_add",
    ),
    (
        "demo_natural_mod_power_of_2_sub",
        "az_nat_mod_power_of_2_sub",
    ),
    (
        "demo_natural_mod_power_of_2_sub_ref_ref",
        "az_nat_mod_power_of_2_sub",
    ),
    (
        "demo_natural_mod_power_of_2_mul",
        "az_nat_mod_power_of_2_mul",
    ),
    (
        "demo_natural_mod_power_of_2_mul_ref_ref",
        "az_nat_mod_power_of_2_mul",
    ),
    (
        "demo_natural_mod_power_of_2_square",
        "az_nat_mod_power_of_2_square",
    ),
    (
        "demo_natural_mod_power_of_2_square_ref",
        "az_nat_mod_power_of_2_square",
    ),
    ("demo_natural_floor_sqrt", "az_nat_floor_sqrt"),
    ("demo_natural_floor_sqrt_ref", "az_nat_floor_sqrt"),
    ("demo_natural_sqrt_rem", "az_nat_sqrt_rem"),
    ("demo_natural_sqrt_rem_ref", "az_nat_sqrt_rem"),
    ("demo_natural_floor_root", "az_nat_floor_root"),
    ("demo_natural_floor_root_ref", "az_nat_floor_root"),
    ("demo_natural_floor_cbrt", "az_nat_floor_root"),
    ("demo_natural_checked_root", "az_nat_checked_root"),
    ("demo_natural_checked_root_ref", "az_nat_checked_root"),
    ("demo_natural_checked_cbrt", "az_nat_checked_root"),
    ("demo_natural_ceiling_root", "az_nat_ceiling_root"),
    ("demo_natural_ceiling_root_ref", "az_nat_ceiling_root"),
    ("demo_natural_ceiling_root_assign", "az_nat_ceiling_root"),
    ("demo_natural_ceiling_cbrt", "az_nat_ceiling_root"),
    ("demo_natural_ceiling_cbrt_ref", "az_nat_ceiling_root"),
    ("demo_natural_ceiling_cbrt_assign", "az_nat_ceiling_root"),
    ("demo_natural_root_rem", "az_nat_root_rem"),
    ("demo_natural_root_rem_ref", "az_nat_root_rem"),
    ("demo_natural_root_assign_rem", "az_nat_root_rem"),
    ("demo_natural_cbrt_rem", "az_nat_root_rem"),
    ("demo_natural_cbrt_rem_ref", "az_nat_root_rem"),
    ("demo_natural_cbrt_assign_rem", "az_nat_root_rem"),
    ("demo_natural_next_power_of_2", "az_nat_next_power_of_2"),
    ("demo_natural_next_power_of_2_ref", "az_nat_next_power_of_2"),
    (
        "demo_natural_next_power_of_2_assign",
        "az_nat_next_power_of_2",
    ),
    ("demo_natural_is_power_of_2", "az_nat_is_power_of_2"),
    ("demo_natural_even", "az_nat_parity"),
    ("demo_natural_odd", "az_nat_parity"),
    (
        "demo_natural_divisible_by_power_of_2",
        "az_nat_divisible_by_power_of_2",
    ),
    ("demo_natural_significant_bits", "az_nat_significant_bits"),
    ("demo_natural_get_bit", "az_nat_get_bit"),
    ("demo_natural_set_bit", "az_nat_set_bit"),
    ("demo_natural_flip_bit", "az_nat_flip_bit"),
    ("demo_natural_assign_bit", "az_nat_assign_bit"),
    ("demo_natural_assign_bits", "az_nat_assign_bits"),
    ("demo_natural_to_bits_asc", "az_nat_to_bits"),
    ("demo_natural_to_bits_desc", "az_nat_to_bits"),
    ("demo_natural_bits", "az_nat_bits"),
    ("demo_natural_bits_rev", "az_nat_bits"),
    ("demo_natural_bits_size_hint", "az_nat_bits"),
    ("demo_natural_from_bits_asc", "az_nat_from_bits"),
    ("demo_natural_from_bits_desc", "az_nat_from_bits"),
    ("demo_natural_index_of_next_true_bit", "az_nat_bit_scan"),
    ("demo_natural_index_of_next_false_bit", "az_nat_bit_scan"),
    ("demo_natural_count_ones", "az_nat_count_ones"),
    ("demo_natural_hamming_distance", "az_nat_hamming_distance"),
    ("demo_natural_remove_power", "az_nat_remove_power"),
    ("demo_natural_remove_power_assign", "az_nat_remove_power"),
    ("demo_natural_clear_bit", "az_nat_clear_bit"),
    ("demo_natural_get_bits", "az_nat_get_bits"),
    ("demo_natural_get_bits_owned", "az_nat_get_bits"),
    ("demo_natural_is_square", "az_nat_is_square"),
    ("demo_natural_is_power", "az_nat_is_power"),
    ("demo_natural_express_as_power", "az_nat_express_as_power"),
    ("demo_float_rounding_from_natural_f32", "az_nat_to_float"),
    ("demo_float_try_from_natural_f32", "az_nat_to_float"),
    ("demo_float_exact_from_natural_f32", "az_nat_to_float"),
    ("demo_float_convertible_from_natural_f32", "az_nat_to_float"),
    ("demo_natural_rounding_from_float_f32", "az_nat_from_f32"),
    ("demo_natural_try_from_float_f32", "az_nat_from_f32"),
    ("demo_natural_exact_from_float_f32", "az_nat_from_f32"),
    ("demo_natural_convertible_from_float_f32", "az_nat_from_f32"),
    (
        "demo_natural_sci_mantissa_and_exponent_f32",
        "az_nat_sci_f32",
    ),
    ("demo_natural_sci_mantissa_f32", "az_nat_sci_f32"),
    ("demo_natural_sci_exponent_f32", "az_nat_sci_f32"),
    (
        "demo_natural_sci_mantissa_and_exponent_round_f32",
        "az_nat_sci_f32",
    ),
    (
        "demo_natural_from_sci_mantissa_and_exponent_f32",
        "az_nat_sci_f32",
    ),
    (
        "demo_natural_from_sci_mantissa_and_exponent_targeted_f32",
        "az_nat_sci_f32",
    ),
    (
        "demo_natural_from_sci_mantissa_and_exponent_round_f32",
        "az_nat_sci_f32",
    ),
    (
        "demo_natural_from_sci_mantissa_and_exponent_round_targeted_f32",
        "az_nat_sci_f32",
    ),
    ("demo_float_rounding_from_natural_f64", "az_nat_to_float"),
    ("demo_float_try_from_natural_f64", "az_nat_to_float"),
    ("demo_float_exact_from_natural_f64", "az_nat_to_float"),
    ("demo_float_convertible_from_natural_f64", "az_nat_to_float"),
    ("demo_natural_rounding_from_float_f64", "az_nat_from_f64"),
    ("demo_natural_try_from_float_f64", "az_nat_from_f64"),
    ("demo_natural_exact_from_float_f64", "az_nat_from_f64"),
    ("demo_natural_convertible_from_float_f64", "az_nat_from_f64"),
    (
        "demo_natural_sci_mantissa_and_exponent_f64",
        "az_nat_sci_f64",
    ),
    ("demo_natural_sci_mantissa_f64", "az_nat_sci_f64"),
    ("demo_natural_sci_exponent_f64", "az_nat_sci_f64"),
    (
        "demo_natural_sci_mantissa_and_exponent_round_f64",
        "az_nat_sci_f64",
    ),
    (
        "demo_natural_from_sci_mantissa_and_exponent_f64",
        "az_nat_sci_f64",
    ),
    (
        "demo_natural_from_sci_mantissa_and_exponent_targeted_f64",
        "az_nat_sci_f64",
    ),
    (
        "demo_natural_from_sci_mantissa_and_exponent_round_f64",
        "az_nat_sci_f64",
    ),
    (
        "demo_natural_from_sci_mantissa_and_exponent_round_targeted_f64",
        "az_nat_sci_f64",
    ),
    ("demo_natural_eq", "az_nat_eq"),
    (
        "demo_natural_partial_cmp_unsigned_u8",
        "az_nat_cmp_primitive_u8",
    ),
    (
        "demo_natural_partial_cmp_unsigned_u16",
        "az_nat_cmp_primitive_u16",
    ),
    (
        "demo_natural_partial_cmp_unsigned_u32",
        "az_nat_cmp_primitive_u32",
    ),
    (
        "demo_natural_partial_cmp_unsigned_u64",
        "az_nat_cmp_primitive_u64",
    ),
    (
        "demo_natural_partial_cmp_unsigned_usize",
        "az_nat_cmp_primitive_usize",
    ),
    (
        "demo_unsigned_partial_cmp_natural_u8",
        "az_nat_cmp_primitive_u8_rev",
    ),
    (
        "demo_unsigned_partial_cmp_natural_u16",
        "az_nat_cmp_primitive_u16_rev",
    ),
    (
        "demo_unsigned_partial_cmp_natural_u32",
        "az_nat_cmp_primitive_u32_rev",
    ),
    (
        "demo_unsigned_partial_cmp_natural_u64",
        "az_nat_cmp_primitive_u64_rev",
    ),
    (
        "demo_unsigned_partial_cmp_natural_usize",
        "az_nat_cmp_primitive_usize_rev",
    ),
    (
        "demo_natural_partial_eq_unsigned_u8",
        "az_nat_eq_primitive_u8",
    ),
    (
        "demo_natural_partial_eq_unsigned_u16",
        "az_nat_eq_primitive_u16",
    ),
    (
        "demo_natural_partial_eq_unsigned_u32",
        "az_nat_eq_primitive_u32",
    ),
    (
        "demo_natural_partial_eq_unsigned_u64",
        "az_nat_eq_primitive_u64",
    ),
    (
        "demo_natural_partial_eq_unsigned_usize",
        "az_nat_eq_primitive_usize",
    ),
    (
        "demo_unsigned_partial_eq_natural_u8",
        "az_nat_eq_primitive_u8_rev",
    ),
    (
        "demo_unsigned_partial_eq_natural_u16",
        "az_nat_eq_primitive_u16_rev",
    ),
    (
        "demo_unsigned_partial_eq_natural_u32",
        "az_nat_eq_primitive_u32_rev",
    ),
    (
        "demo_unsigned_partial_eq_natural_u64",
        "az_nat_eq_primitive_u64_rev",
    ),
    (
        "demo_unsigned_partial_eq_natural_usize",
        "az_nat_eq_primitive_usize_rev",
    ),
    ("demo_natural_partial_cmp_abs_unsigned_u8", "az_nat_abs_u8"),
    (
        "demo_natural_partial_cmp_abs_unsigned_u16",
        "az_nat_abs_u16",
    ),
    (
        "demo_natural_partial_cmp_abs_unsigned_u32",
        "az_nat_abs_u32",
    ),
    (
        "demo_natural_partial_cmp_abs_unsigned_u64",
        "az_nat_abs_u64",
    ),
    (
        "demo_natural_partial_cmp_abs_unsigned_usize",
        "az_nat_abs_usize",
    ),
    (
        "demo_unsigned_partial_cmp_abs_natural_u8",
        "az_nat_abs_u8_rev",
    ),
    (
        "demo_unsigned_partial_cmp_abs_natural_u16",
        "az_nat_abs_u16_rev",
    ),
    (
        "demo_unsigned_partial_cmp_abs_natural_u32",
        "az_nat_abs_u32_rev",
    ),
    (
        "demo_unsigned_partial_cmp_abs_natural_u64",
        "az_nat_abs_u64_rev",
    ),
    (
        "demo_unsigned_partial_cmp_abs_natural_usize",
        "az_nat_abs_usize_rev",
    ),
    ("demo_natural_lt_abs_unsigned_u8", "az_nat_abs_u8"),
    ("demo_natural_lt_abs_unsigned_u16", "az_nat_abs_u16"),
    ("demo_natural_lt_abs_unsigned_u32", "az_nat_abs_u32"),
    ("demo_natural_lt_abs_unsigned_u64", "az_nat_abs_u64"),
    ("demo_natural_lt_abs_unsigned_usize", "az_nat_abs_usize"),
    ("demo_natural_gt_abs_unsigned_u8", "az_nat_abs_u8"),
    ("demo_natural_gt_abs_unsigned_u16", "az_nat_abs_u16"),
    ("demo_natural_gt_abs_unsigned_u32", "az_nat_abs_u32"),
    ("demo_natural_gt_abs_unsigned_u64", "az_nat_abs_u64"),
    ("demo_natural_gt_abs_unsigned_usize", "az_nat_abs_usize"),
    ("demo_natural_le_abs_unsigned_u8", "az_nat_abs_u8"),
    ("demo_natural_le_abs_unsigned_u16", "az_nat_abs_u16"),
    ("demo_natural_le_abs_unsigned_u32", "az_nat_abs_u32"),
    ("demo_natural_le_abs_unsigned_u64", "az_nat_abs_u64"),
    ("demo_natural_le_abs_unsigned_usize", "az_nat_abs_usize"),
    ("demo_natural_ge_abs_unsigned_u8", "az_nat_abs_u8"),
    ("demo_natural_ge_abs_unsigned_u16", "az_nat_abs_u16"),
    ("demo_natural_ge_abs_unsigned_u32", "az_nat_abs_u32"),
    ("demo_natural_ge_abs_unsigned_u64", "az_nat_abs_u64"),
    ("demo_natural_ge_abs_unsigned_usize", "az_nat_abs_usize"),
    ("demo_unsigned_lt_abs_natural_u8", "az_nat_abs_u8_rev"),
    ("demo_unsigned_lt_abs_natural_u16", "az_nat_abs_u16_rev"),
    ("demo_unsigned_lt_abs_natural_u32", "az_nat_abs_u32_rev"),
    ("demo_unsigned_lt_abs_natural_u64", "az_nat_abs_u64_rev"),
    ("demo_unsigned_lt_abs_natural_usize", "az_nat_abs_usize_rev"),
    ("demo_unsigned_gt_abs_natural_u8", "az_nat_abs_u8_rev"),
    ("demo_unsigned_gt_abs_natural_u16", "az_nat_abs_u16_rev"),
    ("demo_unsigned_gt_abs_natural_u32", "az_nat_abs_u32_rev"),
    ("demo_unsigned_gt_abs_natural_u64", "az_nat_abs_u64_rev"),
    ("demo_unsigned_gt_abs_natural_usize", "az_nat_abs_usize_rev"),
    ("demo_unsigned_le_abs_natural_u8", "az_nat_abs_u8_rev"),
    ("demo_unsigned_le_abs_natural_u16", "az_nat_abs_u16_rev"),
    ("demo_unsigned_le_abs_natural_u32", "az_nat_abs_u32_rev"),
    ("demo_unsigned_le_abs_natural_u64", "az_nat_abs_u64_rev"),
    ("demo_unsigned_le_abs_natural_usize", "az_nat_abs_usize_rev"),
    ("demo_unsigned_ge_abs_natural_u8", "az_nat_abs_u8_rev"),
    ("demo_unsigned_ge_abs_natural_u16", "az_nat_abs_u16_rev"),
    ("demo_unsigned_ge_abs_natural_u32", "az_nat_abs_u32_rev"),
    ("demo_unsigned_ge_abs_natural_u64", "az_nat_abs_u64_rev"),
    ("demo_unsigned_ge_abs_natural_usize", "az_nat_abs_usize_rev"),
    ("demo_natural_eq_abs_unsigned_u8", "az_nat_abs_u8"),
    ("demo_natural_eq_abs_unsigned_u16", "az_nat_abs_u16"),
    ("demo_natural_eq_abs_unsigned_u32", "az_nat_abs_u32"),
    ("demo_natural_eq_abs_unsigned_u64", "az_nat_abs_u64"),
    ("demo_natural_eq_abs_unsigned_usize", "az_nat_abs_usize"),
    ("demo_unsigned_eq_abs_natural_u8", "az_nat_abs_u8_rev"),
    ("demo_unsigned_eq_abs_natural_u16", "az_nat_abs_u16_rev"),
    ("demo_unsigned_eq_abs_natural_u32", "az_nat_abs_u32_rev"),
    ("demo_unsigned_eq_abs_natural_u64", "az_nat_abs_u64_rev"),
    ("demo_unsigned_eq_abs_natural_usize", "az_nat_abs_usize_rev"),
    (
        "demo_natural_partial_cmp_signed_i8",
        "az_nat_cmp_primitive_i8",
    ),
    (
        "demo_natural_partial_cmp_signed_i16",
        "az_nat_cmp_primitive_i16",
    ),
    (
        "demo_natural_partial_cmp_signed_i32",
        "az_nat_cmp_primitive_i32",
    ),
    (
        "demo_natural_partial_cmp_signed_i64",
        "az_nat_cmp_primitive_i64",
    ),
    (
        "demo_natural_partial_cmp_signed_isize",
        "az_nat_cmp_primitive_isize",
    ),
    (
        "demo_signed_partial_cmp_natural_i8",
        "az_nat_cmp_primitive_i8_rev",
    ),
    (
        "demo_signed_partial_cmp_natural_i16",
        "az_nat_cmp_primitive_i16_rev",
    ),
    (
        "demo_signed_partial_cmp_natural_i32",
        "az_nat_cmp_primitive_i32_rev",
    ),
    (
        "demo_signed_partial_cmp_natural_i64",
        "az_nat_cmp_primitive_i64_rev",
    ),
    (
        "demo_signed_partial_cmp_natural_isize",
        "az_nat_cmp_primitive_isize_rev",
    ),
    (
        "demo_natural_partial_eq_signed_i8",
        "az_nat_eq_primitive_i8",
    ),
    (
        "demo_natural_partial_eq_signed_i16",
        "az_nat_eq_primitive_i16",
    ),
    (
        "demo_natural_partial_eq_signed_i32",
        "az_nat_eq_primitive_i32",
    ),
    (
        "demo_natural_partial_eq_signed_i64",
        "az_nat_eq_primitive_i64",
    ),
    (
        "demo_natural_partial_eq_signed_isize",
        "az_nat_eq_primitive_isize",
    ),
    (
        "demo_signed_partial_eq_natural_i8",
        "az_nat_eq_primitive_i8_rev",
    ),
    (
        "demo_signed_partial_eq_natural_i16",
        "az_nat_eq_primitive_i16_rev",
    ),
    (
        "demo_signed_partial_eq_natural_i32",
        "az_nat_eq_primitive_i32_rev",
    ),
    (
        "demo_signed_partial_eq_natural_i64",
        "az_nat_eq_primitive_i64_rev",
    ),
    (
        "demo_signed_partial_eq_natural_isize",
        "az_nat_eq_primitive_isize_rev",
    ),
    ("demo_natural_partial_cmp_abs_signed_i8", "az_nat_abs_i8"),
    ("demo_natural_partial_cmp_abs_signed_i16", "az_nat_abs_i16"),
    ("demo_natural_partial_cmp_abs_signed_i32", "az_nat_abs_i32"),
    ("demo_natural_partial_cmp_abs_signed_i64", "az_nat_abs_i64"),
    (
        "demo_natural_partial_cmp_abs_signed_isize",
        "az_nat_abs_isize",
    ),
    (
        "demo_signed_partial_cmp_abs_natural_i8",
        "az_nat_abs_i8_rev",
    ),
    (
        "demo_signed_partial_cmp_abs_natural_i16",
        "az_nat_abs_i16_rev",
    ),
    (
        "demo_signed_partial_cmp_abs_natural_i32",
        "az_nat_abs_i32_rev",
    ),
    (
        "demo_signed_partial_cmp_abs_natural_i64",
        "az_nat_abs_i64_rev",
    ),
    (
        "demo_signed_partial_cmp_abs_natural_isize",
        "az_nat_abs_isize_rev",
    ),
    ("demo_natural_lt_abs_signed_i8", "az_nat_abs_i8"),
    ("demo_natural_lt_abs_signed_i16", "az_nat_abs_i16"),
    ("demo_natural_lt_abs_signed_i32", "az_nat_abs_i32"),
    ("demo_natural_lt_abs_signed_i64", "az_nat_abs_i64"),
    ("demo_natural_lt_abs_signed_isize", "az_nat_abs_isize"),
    ("demo_natural_gt_abs_signed_i8", "az_nat_abs_i8"),
    ("demo_natural_gt_abs_signed_i16", "az_nat_abs_i16"),
    ("demo_natural_gt_abs_signed_i32", "az_nat_abs_i32"),
    ("demo_natural_gt_abs_signed_i64", "az_nat_abs_i64"),
    ("demo_natural_gt_abs_signed_isize", "az_nat_abs_isize"),
    ("demo_natural_le_abs_signed_i8", "az_nat_abs_i8"),
    ("demo_natural_le_abs_signed_i16", "az_nat_abs_i16"),
    ("demo_natural_le_abs_signed_i32", "az_nat_abs_i32"),
    ("demo_natural_le_abs_signed_i64", "az_nat_abs_i64"),
    ("demo_natural_le_abs_signed_isize", "az_nat_abs_isize"),
    ("demo_natural_ge_abs_signed_i8", "az_nat_abs_i8"),
    ("demo_natural_ge_abs_signed_i16", "az_nat_abs_i16"),
    ("demo_natural_ge_abs_signed_i32", "az_nat_abs_i32"),
    ("demo_natural_ge_abs_signed_i64", "az_nat_abs_i64"),
    ("demo_natural_ge_abs_signed_isize", "az_nat_abs_isize"),
    ("demo_signed_lt_abs_natural_i8", "az_nat_abs_i8_rev"),
    ("demo_signed_lt_abs_natural_i16", "az_nat_abs_i16_rev"),
    ("demo_signed_lt_abs_natural_i32", "az_nat_abs_i32_rev"),
    ("demo_signed_lt_abs_natural_i64", "az_nat_abs_i64_rev"),
    ("demo_signed_lt_abs_natural_isize", "az_nat_abs_isize_rev"),
    ("demo_signed_gt_abs_natural_i8", "az_nat_abs_i8_rev"),
    ("demo_signed_gt_abs_natural_i16", "az_nat_abs_i16_rev"),
    ("demo_signed_gt_abs_natural_i32", "az_nat_abs_i32_rev"),
    ("demo_signed_gt_abs_natural_i64", "az_nat_abs_i64_rev"),
    ("demo_signed_gt_abs_natural_isize", "az_nat_abs_isize_rev"),
    ("demo_signed_le_abs_natural_i8", "az_nat_abs_i8_rev"),
    ("demo_signed_le_abs_natural_i16", "az_nat_abs_i16_rev"),
    ("demo_signed_le_abs_natural_i32", "az_nat_abs_i32_rev"),
    ("demo_signed_le_abs_natural_i64", "az_nat_abs_i64_rev"),
    ("demo_signed_le_abs_natural_isize", "az_nat_abs_isize_rev"),
    ("demo_signed_ge_abs_natural_i8", "az_nat_abs_i8_rev"),
    ("demo_signed_ge_abs_natural_i16", "az_nat_abs_i16_rev"),
    ("demo_signed_ge_abs_natural_i32", "az_nat_abs_i32_rev"),
    ("demo_signed_ge_abs_natural_i64", "az_nat_abs_i64_rev"),
    ("demo_signed_ge_abs_natural_isize", "az_nat_abs_isize_rev"),
    ("demo_natural_eq_abs_signed_i8", "az_nat_abs_i8"),
    ("demo_natural_eq_abs_signed_i16", "az_nat_abs_i16"),
    ("demo_natural_eq_abs_signed_i32", "az_nat_abs_i32"),
    ("demo_natural_eq_abs_signed_i64", "az_nat_abs_i64"),
    ("demo_natural_eq_abs_signed_isize", "az_nat_abs_isize"),
    ("demo_signed_eq_abs_natural_i8", "az_nat_abs_i8_rev"),
    ("demo_signed_eq_abs_natural_i16", "az_nat_abs_i16_rev"),
    ("demo_signed_eq_abs_natural_i32", "az_nat_abs_i32_rev"),
    ("demo_signed_eq_abs_natural_i64", "az_nat_abs_i64_rev"),
    ("demo_signed_eq_abs_natural_isize", "az_nat_abs_isize_rev"),
    ("demo_natural_partial_cmp_float_f32", "az_nat_cmp_float_f32"),
    (
        "demo_float_partial_cmp_natural_f32",
        "az_nat_cmp_float_f32_rev",
    ),
    ("demo_natural_partial_eq_float_f32", "az_nat_eq_float_f32"),
    (
        "demo_float_partial_eq_natural_f32",
        "az_nat_eq_float_f32_rev",
    ),
    (
        "demo_natural_partial_cmp_abs_float_f32",
        "az_nat_cmp_abs_float_f32",
    ),
    (
        "demo_float_partial_cmp_abs_natural_f32",
        "az_nat_cmp_abs_float_f32_rev",
    ),
    (
        "demo_natural_eq_abs_primitive_float_f32",
        "az_nat_eq_abs_float_f32",
    ),
    (
        "demo_primitive_float_eq_abs_natural_f32",
        "az_nat_eq_abs_float_f32_rev",
    ),
    ("demo_natural_partial_cmp_float_f64", "az_nat_cmp_float_f64"),
    (
        "demo_float_partial_cmp_natural_f64",
        "az_nat_cmp_float_f64_rev",
    ),
    ("demo_natural_partial_eq_float_f64", "az_nat_eq_float_f64"),
    (
        "demo_float_partial_eq_natural_f64",
        "az_nat_eq_float_f64_rev",
    ),
    (
        "demo_natural_partial_cmp_abs_float_f64",
        "az_nat_cmp_abs_float_f64",
    ),
    (
        "demo_float_partial_cmp_abs_natural_f64",
        "az_nat_cmp_abs_float_f64_rev",
    ),
    (
        "demo_natural_eq_abs_primitive_float_f64",
        "az_nat_eq_abs_float_f64",
    ),
    (
        "demo_primitive_float_eq_abs_natural_f64",
        "az_nat_eq_abs_float_f64_rev",
    ),
    ("demo_gmp_format_natural", "az_nat_format_natural"),
    ("demo_natural_to_string_with_width", "az_nat_format"),
    ("demo_natural_to_binary_string_with_width", "az_nat_format"),
    (
        "demo_natural_to_binary_string_with_0b_and_width",
        "az_nat_format",
    ),
    ("demo_natural_to_octal_string_with_width", "az_nat_format"),
    (
        "demo_natural_to_octal_string_with_0o_and_width",
        "az_nat_format",
    ),
    (
        "demo_natural_to_lower_hex_string_with_width",
        "az_nat_format",
    ),
    (
        "demo_natural_to_lower_hex_string_with_0x_and_width",
        "az_nat_format",
    ),
    (
        "demo_natural_to_upper_hex_string_with_width",
        "az_nat_format",
    ),
    (
        "demo_natural_to_upper_hex_string_with_0x_and_width",
        "az_nat_format",
    ),
    (
        "demo_natural_to_string_base_upper",
        "az_nat_to_string_base_upper",
    ),
    ("demo_natural_from_limbs_desc", "az_nat_from_limbs"),
    ("demo_natural_from_owned_limbs_asc", "az_nat_from_limbs"),
    ("demo_natural_from_owned_limbs_desc", "az_nat_from_limbs"),
    ("demo_natural_to_limbs_asc", "az_nat_to_limbs"),
    ("demo_natural_to_limbs_desc", "az_nat_to_limbs"),
    ("demo_natural_into_limbs_asc", "az_nat_to_limbs"),
    ("demo_natural_into_limbs_desc", "az_nat_to_limbs"),
    ("demo_natural_as_limbs_asc", "az_nat_to_limbs"),
    ("demo_natural_limbs_rev", "az_nat_to_limbs"),
    ("demo_natural_limb_count", "az_nat_to_limbs"),
    ("demo_natural_div_euclidean", "az_nat_euclidean"),
    ("demo_natural_mod_euclidean", "az_nat_euclidean"),
    ("demo_natural_div_mod_euclidean", "az_nat_euclidean"),
    ("demo_natural_divisible_by", "az_nat_divisible_by"),
    ("demo_natural_divisible_by_ref_ref", "az_nat_divisible_by"),
    ("demo_natural_rem_power_of_2", "az_nat_rem_power_of_2"),
    ("demo_natural_rem_power_of_2_ref", "az_nat_rem_power_of_2"),
    ("demo_natural_neg_mod_power_of_2", "az_nat_rem_power_of_2"),
    ("demo_natural_mod_discrete_log", "az_zmod_discrete_log"),
    (
        "demo_natural_mod_discrete_log_ref_ref_ref",
        "az_zmod_discrete_log",
    ),
    (
        "demo_natural_mod_discrete_log_precomputed",
        "az_zmod_discrete_log",
    ),
    (
        "demo_natural_mod_power_of_2_div_val_val",
        "az_zmod_pow2_div",
    ),
    (
        "demo_natural_mod_power_of_2_div_val_ref",
        "az_zmod_pow2_div",
    ),
    (
        "demo_natural_mod_power_of_2_div_ref_val",
        "az_zmod_pow2_div",
    ),
    (
        "demo_natural_mod_power_of_2_div_ref_ref",
        "az_zmod_pow2_div",
    ),
    (
        "demo_natural_balanced_mod_power_of_2",
        "az_nat_balanced_mod_power_of_2",
    ),
    (
        "demo_natural_balanced_mod_power_of_2_ref",
        "az_nat_balanced_mod_power_of_2",
    ),
    (
        "demo_natural_neg_mod_power_of_2_assign",
        "az_nat_rem_power_of_2",
    ),
    (
        "demo_natural_rem_power_of_2_assign",
        "az_nat_rem_power_of_2",
    ),
    ("demo_natural_mod_abs_squared", "az_zmod_abs_squared"),
    (
        "demo_natural_mod_abs_squared_ref_ref",
        "az_zmod_abs_squared",
    ),
    ("demo_natural_mod_abs_squared_assign", "az_zmod_abs_squared"),
    (
        "demo_natural_mod_power_of_2_abs_squared",
        "az_zmod_pow2_abs_squared",
    ),
    (
        "demo_natural_mod_power_of_2_abs_squared_ref",
        "az_zmod_pow2_abs_squared",
    ),
    (
        "demo_natural_mod_power_of_2_abs_squared_assign",
        "az_zmod_pow2_abs_squared",
    ),
    (
        "demo_natural_neg_mod_power_of_2_ref",
        "az_nat_rem_power_of_2",
    ),
    ("demo_natural_crt", "az_nat_crt"),
    ("demo_natural_crt_ref", "az_nat_crt"),
    ("demo_natural_floor_log_base_2", "az_nat_log_base_2"),
    ("demo_natural_ceiling_log_base_2", "az_nat_log_base_2"),
    ("demo_natural_checked_log_base_2", "az_nat_log_base_2"),
    (
        "demo_natural_floor_log_base_power_of_2",
        "az_nat_log_base_power_of_2",
    ),
    (
        "demo_natural_ceiling_log_base_power_of_2",
        "az_nat_log_base_power_of_2",
    ),
    (
        "demo_natural_checked_log_base_power_of_2",
        "az_nat_log_base_power_of_2",
    ),
    ("demo_natural_floor_log_base", "az_nat_log_base"),
    ("demo_natural_ceiling_log_base", "az_nat_log_base"),
    ("demo_natural_checked_log_base", "az_nat_log_base"),
    ("demo_natural_ceiling_sqrt", "az_nat_sqrt_variants"),
    ("demo_natural_ceiling_sqrt_ref", "az_nat_sqrt_variants"),
    ("demo_natural_checked_sqrt", "az_nat_sqrt_variants"),
    ("demo_natural_checked_sqrt_ref", "az_nat_sqrt_variants"),
    ("demo_natural_neg", "az_nat_neg"),
    ("demo_natural_neg_ref", "az_nat_neg"),
    ("demo_natural_from_sci_string", "az_nat_from_sci_string"),
    (
        "demo_natural_from_sci_string_with_options",
        "az_nat_from_sci_string",
    ),
    ("demo_natural_to_sci", "az_nat_to_sci"),
    (
        "demo_natural_to_sci_with_options",
        "az_nat_to_sci_with_options",
    ),
    ("demo_natural_fmt_sci_valid", "az_nat_fmt_sci_valid"),
    ("demo_exhaustive_naturals", "az_nat_exhaustive_indexed"),
    (
        "demo_exhaustive_positive_naturals",
        "az_nat_exhaustive_indexed",
    ),
    ("demo_exhaustive_natural_range", "az_nat_exhaustive_range"),
    (
        "demo_exhaustive_natural_inclusive_range",
        "az_nat_exhaustive_range",
    ),
    (
        "demo_exhaustive_natural_range_rev",
        "az_nat_exhaustive_range",
    ),
    (
        "demo_exhaustive_natural_inclusive_range_rev",
        "az_nat_exhaustive_range",
    ),
    (
        "demo_exhaustive_natural_range_to_infinity",
        "az_nat_exhaustive_range",
    ),
    ("demo_natural_shl_unsigned_u8", "az_nat_shl"),
    ("demo_natural_shl_unsigned_u64", "az_nat_shl"),
    ("demo_natural_shl_unsigned_ref_u64", "az_nat_shl"),
    ("demo_natural_shl_signed_i8", "az_nat_shl"),
    ("demo_natural_shl_signed_i64", "az_nat_shl"),
    ("demo_natural_shl_signed_ref_i64", "az_nat_shl"),
    ("demo_natural_shr_unsigned_u8", "az_nat_shr"),
    ("demo_natural_shr_unsigned_u64", "az_nat_shr"),
    ("demo_natural_shr_unsigned_ref_u64", "az_nat_shr"),
    ("demo_natural_shr_signed_i8", "az_nat_shr"),
    ("demo_natural_shr_signed_i64", "az_nat_shr"),
    ("demo_natural_shr_signed_ref_i64", "az_nat_shr"),
    ("demo_to_digits_asc_u8", "az_nat_to_digits"),
    ("demo_to_digits_asc_u64", "az_nat_to_digits"),
    ("demo_to_digits_desc_u8", "az_nat_to_digits"),
    ("demo_to_digits_desc_u64", "az_nat_to_digits"),
    ("demo_to_digits_asc_natural", "az_nat_to_digits"),
    ("demo_to_digits_desc_natural", "az_nat_to_digits"),
    ("demo_from_digits_asc_unsigned_u8", "az_nat_from_digits"),
    ("demo_from_digits_asc_unsigned_u64", "az_nat_from_digits"),
    ("demo_from_digits_desc_unsigned_u8", "az_nat_from_digits"),
    ("demo_from_digits_desc_unsigned_u64", "az_nat_from_digits"),
    ("demo_from_digits_asc", "az_nat_from_digits"),
    ("demo_from_digits_desc", "az_nat_from_digits"),
    ("demo_from_digits_asc_targeted", "az_nat_from_digits"),
    ("demo_from_digits_desc_targeted", "az_nat_from_digits"),
    (
        "demo_to_power_of_2_digits_asc_u8",
        "az_nat_to_power_of_2_digits",
    ),
    (
        "demo_to_power_of_2_digits_asc_u64",
        "az_nat_to_power_of_2_digits",
    ),
    (
        "demo_to_power_of_2_digits_desc_u8",
        "az_nat_to_power_of_2_digits",
    ),
    (
        "demo_to_power_of_2_digits_desc_u64",
        "az_nat_to_power_of_2_digits",
    ),
    (
        "demo_natural_to_power_of_2_digits_asc_natural",
        "az_nat_to_power_of_2_digits",
    ),
    (
        "demo_natural_to_power_of_2_digits_desc_natural",
        "az_nat_to_power_of_2_digits",
    ),
    (
        "demo_natural_power_of_2_digits_u8",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_u64",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_natural",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_rev_u8",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_rev_u64",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_rev_natural",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_size_hint_u8",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_size_hint_u64",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_size_hint_natural",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_get_digit_u8",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_get_digit_u64",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_natural_power_of_2_digits_get_digit_natural",
        "az_nat_power_of_2_digit_iterable",
    ),
    (
        "demo_from_power_of_2_digits_asc_u8",
        "az_nat_from_power_of_2_digits",
    ),
    (
        "demo_from_power_of_2_digits_asc_u64",
        "az_nat_from_power_of_2_digits",
    ),
    (
        "demo_from_power_of_2_digits_desc_u8",
        "az_nat_from_power_of_2_digits",
    ),
    (
        "demo_from_power_of_2_digits_desc_u64",
        "az_nat_from_power_of_2_digits",
    ),
    (
        "demo_from_power_of_2_digits_asc_targeted_u8",
        "az_nat_from_power_of_2_digits",
    ),
    (
        "demo_from_power_of_2_digits_desc_targeted_u64",
        "az_nat_from_power_of_2_digits",
    ),
    (
        "demo_natural_from_power_of_2_digits_asc_natural",
        "az_nat_from_power_of_2_digits",
    ),
    (
        "demo_natural_from_power_of_2_digits_desc_natural",
        "az_nat_from_power_of_2_digits",
    ),
    ("demo_natural_trailing_zeros", "az_nat_trailing_zeros"),
    ("demo_natural_limbs", "az_nat_limbs"),
    ("demo_natural_from_limbs_asc", "az_nat_from_limbs_asc"),
    ("demo_to_digits_asc_u8", "az_nat_to_digits_asc"),
    ("demo_to_digits_asc_u64", "az_nat_to_digits_asc"),
    ("demo_natural_from_string_base", "az_nat_from_string_base"),
    ("demo_natural_from_str", "az_nat_from_str"),
    ("demo_natural_to_string_base", "az_nat_to_string_base"),
    ("demo_natural_cmp", "az_nat_cmp"),
    ("demo_natural_cmp_normalized", "az_nat_cmp_normalized"),
    ("demo_natural_cmp_double", "az_nat_cmp_double"),
    ("demo_natural_cmp_product", "az_nat_cmp_product"),
    ("demo_natural_cmp_products", "az_nat_cmp_products"),
    ("demo_natural_vector_dot_sign", "az_nat_dot_sign"),
    ("demo_natural_vector_dot_sign_ref_ref", "az_nat_dot_sign"),
    ("demo_natural_vector_add", "az_nat_vector_add"),
    ("demo_natural_vector_add_val_ref", "az_nat_vector_add"),
    ("demo_natural_vector_add_ref_val", "az_nat_vector_add"),
    ("demo_natural_vector_add_ref_ref", "az_nat_vector_add"),
    ("demo_natural_vector_add_assign", "az_nat_vector_add"),
    ("demo_natural_vector_add_assign_ref", "az_nat_vector_add"),
    ("demo_natural_vector_mul_scalar", "az_nat_vector_mul_scalar"),
    (
        "demo_natural_vector_mul_scalar_ref",
        "az_nat_vector_mul_scalar",
    ),
    (
        "demo_natural_vector_scalar_mul_ref",
        "az_nat_vector_mul_scalar",
    ),
    (
        "demo_natural_vector_mul_scalar_assign",
        "az_nat_vector_mul_scalar",
    ),
    ("demo_natural_vector_dot", "az_nat_vector_dot"),
    ("demo_natural_vector_dot_val_ref", "az_nat_vector_dot"),
    ("demo_natural_vector_dot_ref_val", "az_nat_vector_dot"),
    ("demo_natural_vector_dot_ref_ref", "az_nat_vector_dot"),
    (
        "demo_natural_vector_abs_squared",
        "az_nat_vector_abs_squared",
    ),
    (
        "demo_natural_vector_abs_squared_ref",
        "az_nat_vector_abs_squared",
    ),
    ("demo_natural_vector_index", "az_nat_vector_index"),
    ("demo_natural_vector_to_string", "az_nat_vector_to_string"),
    (
        "demo_natural_vector_to_debug_string",
        "az_nat_vector_to_string",
    ),
    ("demo_natural_vector_from_str", "az_nat_vector_from_str"),
    (
        "demo_natural_vector_from_str_targeted",
        "az_nat_vector_from_str",
    ),
    ("demo_natural_vector_mod_add", "az_nat_vector_mod_add"),
    (
        "demo_natural_vector_mod_add_ref_ref",
        "az_nat_vector_mod_add",
    ),
    (
        "demo_natural_vector_mod_add_assign",
        "az_nat_vector_mod_add",
    ),
    ("demo_natural_vector_mod_sub", "az_nat_vector_mod_sub"),
    (
        "demo_natural_vector_mod_sub_ref_ref",
        "az_nat_vector_mod_sub",
    ),
    (
        "demo_natural_vector_mod_sub_assign",
        "az_nat_vector_mod_sub",
    ),
    ("demo_natural_vector_mod_neg", "az_nat_vector_mod_neg"),
    ("demo_natural_vector_mod_neg_ref", "az_nat_vector_mod_neg"),
    (
        "demo_natural_vector_mod_neg_assign",
        "az_nat_vector_mod_neg",
    ),
    ("demo_natural_vector_mod_mul", "az_nat_vector_mod_mul"),
    ("demo_natural_vector_mod_mul_ref", "az_nat_vector_mod_mul"),
    (
        "demo_natural_vector_mod_mul_assign",
        "az_nat_vector_mod_mul",
    ),
    ("demo_natural_vector_mod_dot", "az_nat_vector_mod_dot"),
    (
        "demo_natural_vector_mod_dot_ref_ref",
        "az_nat_vector_mod_dot",
    ),
    (
        "demo_natural_vector_mod_abs_squared",
        "az_nat_vector_mod_abs_squared",
    ),
    (
        "demo_natural_vector_mod_abs_squared_ref",
        "az_nat_vector_mod_abs_squared",
    ),
    ("demo_natural_vector_mod_cross", "az_nat_vector_mod_cross"),
    (
        "demo_natural_vector_mod_cross_ref",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_natural_vector_mod_cross_assign",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_natural_vector_mod_power_of_2_add",
        "az_nat_vector_mod_power_of_2_add",
    ),
    (
        "demo_natural_vector_mod_power_of_2_add_ref_ref",
        "az_nat_vector_mod_power_of_2_add",
    ),
    (
        "demo_natural_vector_mod_power_of_2_add_assign",
        "az_nat_vector_mod_power_of_2_add",
    ),
    (
        "demo_natural_vector_mod_power_of_2_sub",
        "az_nat_vector_mod_power_of_2_sub",
    ),
    (
        "demo_natural_vector_mod_power_of_2_sub_ref_ref",
        "az_nat_vector_mod_power_of_2_sub",
    ),
    (
        "demo_natural_vector_mod_power_of_2_sub_assign",
        "az_nat_vector_mod_power_of_2_sub",
    ),
    (
        "demo_natural_vector_mod_power_of_2_neg",
        "az_nat_vector_mod_power_of_2_neg",
    ),
    (
        "demo_natural_vector_mod_power_of_2_neg_ref",
        "az_nat_vector_mod_power_of_2_neg",
    ),
    (
        "demo_natural_vector_mod_power_of_2_neg_assign",
        "az_nat_vector_mod_power_of_2_neg",
    ),
    (
        "demo_natural_vector_mod_power_of_2_mul",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_natural_vector_mod_power_of_2_mul_ref",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_natural_vector_mod_power_of_2_mul_assign",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_natural_vector_mod_power_of_2_dot",
        "az_nat_vector_mod_power_of_2_dot",
    ),
    (
        "demo_natural_vector_mod_power_of_2_dot_ref_ref",
        "az_nat_vector_mod_power_of_2_dot",
    ),
    (
        "demo_natural_vector_mod_power_of_2_abs_squared",
        "az_nat_vector_mod_power_of_2_abs_squared",
    ),
    (
        "demo_natural_vector_mod_power_of_2_abs_squared_ref",
        "az_nat_vector_mod_power_of_2_abs_squared",
    ),
    (
        "demo_natural_vector_mod_power_of_2_cross",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_natural_vector_mod_power_of_2_cross_ref",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_natural_vector_mod_power_of_2_cross_assign",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    ("demo_natural_sum", "az_nat_sum"),
    ("demo_natural_ref_sum", "az_nat_sum"),
    ("demo_natural_product", "az_nat_product"),
    ("demo_natural_ref_product", "az_nat_product"),
    ("demo_natural_product_of_unsigneds", "az_nat_product"),
    ("demo_natural_product_of_unsigneds_ref", "az_nat_product"),
    ("demo_natural_rising_factorial", "az_nat_rising_factorial"),
    (
        "demo_natural_rising_factorial_ref",
        "az_nat_rising_factorial",
    ),
    ("demo_natural_falling_factorial", "az_nat_falling_factorial"),
    (
        "demo_natural_falling_factorial_ref",
        "az_nat_falling_factorial",
    ),
    (
        "demo_natural_binomial_coefficient",
        "az_nat_binomial_coefficient",
    ),
    (
        "demo_natural_binomial_coefficient_ref",
        "az_nat_binomial_coefficient",
    ),
    ("demo_natural_from_unsigned_u8", "az_nat_from_unsigned"),
    ("demo_natural_from_unsigned_u64", "az_nat_from_unsigned"),
    (
        "demo_natural_saturating_from_signed_i8",
        "az_nat_saturating_from_signed",
    ),
    (
        "demo_natural_saturating_from_signed_i64",
        "az_nat_saturating_from_signed",
    ),
    ("demo_natural_try_from_signed_i8", "az_nat_try_from_signed"),
    (
        "demo_natural_convertible_from_signed_i8",
        "az_nat_convertible_from_signed",
    ),
    ("demo_natural_try_from_signed_i16", "az_nat_try_from_signed"),
    (
        "demo_natural_convertible_from_signed_i16",
        "az_nat_convertible_from_signed",
    ),
    ("demo_natural_try_from_signed_i32", "az_nat_try_from_signed"),
    (
        "demo_natural_convertible_from_signed_i32",
        "az_nat_convertible_from_signed",
    ),
    ("demo_natural_try_from_signed_i64", "az_nat_try_from_signed"),
    (
        "demo_natural_convertible_from_signed_i64",
        "az_nat_convertible_from_signed",
    ),
    (
        "demo_natural_try_from_signed_isize",
        "az_nat_try_from_signed",
    ),
    (
        "demo_natural_convertible_from_signed_isize",
        "az_nat_convertible_from_signed",
    ),
    (
        "demo_primitive_int_try_from_natural_u8",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_u16",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_u32",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_u64",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_usize",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_i8",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_i16",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_i32",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_i64",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_try_from_natural_isize",
        "az_nat_try_from_natural",
    ),
    (
        "demo_primitive_int_saturating_from_natural_u8",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_u16",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_u32",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_u64",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_usize",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_i8",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_i16",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_i32",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_i64",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_saturating_from_natural_isize",
        "az_nat_saturating_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_u8",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_u16",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_u32",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_u64",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_usize",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_i8",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_i16",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_i32",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_i64",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_overflowing_from_natural_isize",
        "az_nat_overflowing_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_u8",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_u16",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_u32",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_u64",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_usize",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_i8",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_i16",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_i32",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_i64",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_primitive_int_convertible_from_natural_isize",
        "az_nat_convertible_to_machine",
    ),
    (
        "demo_natural_integer_mantissa_and_exponent",
        "az_nat_integer_mantissa_and_exponent",
    ),
    (
        "demo_natural_integer_mantissa",
        "az_nat_integer_mantissa_and_exponent",
    ),
    (
        "demo_natural_integer_exponent",
        "az_nat_integer_mantissa_and_exponent",
    ),
    ("demo_natural_is_integer", "az_nat_number_kind"),
    ("demo_natural_is_real", "az_nat_number_kind"),
    ("demo_natural_is_gaussian_integer", "az_nat_number_kind"),
    (
        "demo_natural_to_factoradic_digits_asc",
        "az_nat_factoradic_digits",
    ),
    (
        "demo_natural_to_factoradic_digits_desc",
        "az_nat_factoradic_digits",
    ),
    (
        "demo_natural_from_factoradic_digits_asc",
        "az_nat_factoradic_digits",
    ),
    (
        "demo_natural_from_factoradic_digits_desc",
        "az_nat_factoradic_digits",
    ),
    (
        "demo_natural_from_factoradic_digits_asc_valid",
        "az_nat_factoradic_digits",
    ),
    (
        "demo_natural_from_factoradic_digits_desc_valid",
        "az_nat_factoradic_digits",
    ),
    (
        "demo_primitive_int_wrapping_from_natural_u8",
        "az_nat_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_natural_u64",
        "az_nat_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_natural_usize",
        "az_nat_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_natural_i8",
        "az_nat_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_natural_i64",
        "az_nat_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_natural_isize",
        "az_nat_wrapping_from",
    ),
];

// The demos whose generators have no `special_random` mode.
const AZURITE_NATURAL_STAGES_NO_SPECIAL: &[(&str, &str)] = &[
    ("demo_natural_from_bool", "az_nat_from_bool"),
    ("demo_natural_vector_zero", "az_nat_vector_zero"),
    (
        "demo_natural_vector_standard_basis_vector",
        "az_nat_vector_standard_basis_vector",
    ),
    ("demo_natural_power_of_2", "az_nat_power_of_2"),
    ("demo_natural_low_mask", "az_nat_low_mask"),
    (
        "demo_natural_from_string_base_targeted",
        "az_nat_from_string_base",
    ),
    ("demo_natural_from_str_targeted", "az_nat_from_str"),
    ("demo_natural_primes_less_than", "az_nat_primes_less_than"),
    ("demo_natural_next_prime", "az_nat_next_prime"),
    ("demo_natural_next_prime_ref", "az_nat_next_prime"),
    ("demo_natural_next_prime_assign", "az_nat_next_prime"),
    (
        "demo_natural_next_probable_prime",
        "az_nat_next_probable_prime",
    ),
    (
        "demo_natural_next_probable_prime_ref",
        "az_nat_next_probable_prime",
    ),
    (
        "demo_natural_next_probable_prime_assign",
        "az_nat_next_probable_prime",
    ),
    ("demo_natural_primes_take", "az_nat_primes_take"),
    ("demo_factorial", "az_nat_factorial"),
    ("demo_double_factorial", "az_nat_double_factorial"),
    ("demo_multifactorial", "az_nat_multifactorial"),
    ("demo_subfactorial", "az_nat_subfactorial"),
    ("demo_fibonacci", "az_nat_fibonacci"),
    ("demo_fibonacci_pair", "az_nat_fibonacci_pair"),
    ("demo_lucas_number", "az_nat_lucas_number"),
    ("demo_lucas_number_pair", "az_nat_lucas_number_pair"),
    ("demo_primorial", "az_nat_primorial"),
    (
        "demo_product_of_first_n_primes",
        "az_nat_product_of_first_n_primes",
    ),
    ("demo_natural_bell_number", "az_nat_bell_number"),
    (
        "demo_natural_bell_numbers_prefix",
        "az_nat_bell_numbers_prefix",
    ),
    (
        "demo_natural_exhaustive_bell_numbers",
        "az_nat_exhaustive_bell_numbers",
    ),
    (
        "demo_natural_landau_function_prefix",
        "az_nat_landau_function_prefix",
    ),
    (
        "demo_natural_tangent_numbers_prefix",
        "az_nat_tangent_numbers_prefix",
    ),
    (
        "demo_natural_primes_less_than_or_equal_to",
        "az_nat_primes_less_than",
    ),
    (
        "demo_from_digits_asc_unsigned_targeted_u8",
        "az_nat_from_digits",
    ),
    (
        "demo_from_digits_desc_unsigned_targeted_u64",
        "az_nat_from_digits",
    ),
    (
        "demo_natural_from_sci_string_targeted",
        "az_nat_from_sci_string",
    ),
    (
        "demo_natural_from_sci_string_with_options_targeted",
        "az_nat_from_sci_string",
    ),
    (
        "demo_natural_bernoulli_number_denominator",
        "az_nat_bernoulli_number_denominator",
    ),
    (
        "demo_natural_unsigned_stirling_number_of_the_first_kind",
        "az_nat_unsigned_stirling_first",
    ),
    (
        "demo_natural_stirling_number_of_the_second_kind",
        "az_nat_stirling_second",
    ),
];

// The Integer demos checked against Azurite, with the oracle mode that reads each one. The modes
// follow the rows of the "Malachite for Azurite Users: Integers" mapping page; `extended_gcd` is a
// Natural demo whose Bézout coefficients are Integers.
const AZURITE_INTEGER_STAGES: &[(&str, &str)] = &[
    ("demo_integer_add", "az_int_add"),
    ("demo_integer_sum", "az_int_sum"),
    ("demo_integer_ref_sum", "az_int_sum"),
    ("demo_integer_product", "az_int_product"),
    ("demo_integer_ref_product", "az_int_product"),
    ("demo_integer_add_val_ref", "az_int_add"),
    ("demo_integer_add_ref_val", "az_int_add"),
    ("demo_integer_add_ref_ref", "az_int_add"),
    ("demo_integer_sub", "az_int_sub"),
    ("demo_integer_sub_val_ref", "az_int_sub"),
    ("demo_integer_sub_ref_val", "az_int_sub"),
    ("demo_integer_sub_ref_ref", "az_int_sub"),
    ("demo_integer_mul", "az_int_mul"),
    ("demo_integer_mul_val_ref", "az_int_mul"),
    ("demo_integer_mul_ref_val", "az_int_mul"),
    ("demo_integer_mul_ref_ref", "az_int_mul"),
    ("demo_integer_neg", "az_int_neg"),
    ("demo_integer_neg_ref", "az_int_neg"),
    ("demo_integer_div_euclidean", "az_int_div_euclidean"),
    ("demo_integer_mod_euclidean", "az_int_mod_euclidean"),
    ("demo_integer_div_mod_euclidean", "az_int_div_mod_euclidean"),
    ("demo_integer_div_mod", "az_int_div_mod"),
    ("demo_integer_div_mod_val_ref", "az_int_div_mod"),
    ("demo_integer_div_mod_ref_val", "az_int_div_mod"),
    ("demo_integer_div_mod_ref_ref", "az_int_div_mod"),
    ("demo_integer_mod", "az_int_mod"),
    ("demo_integer_mod_val_ref", "az_int_mod"),
    ("demo_integer_mod_ref_val", "az_int_mod"),
    ("demo_integer_mod_ref_ref", "az_int_mod"),
    ("demo_integer_div_exact", "az_int_div_exact"),
    ("demo_integer_div_exact_val_ref", "az_int_div_exact"),
    ("demo_integer_div_exact_ref_val", "az_int_div_exact"),
    ("demo_integer_div_exact_ref_ref", "az_int_div_exact"),
    ("demo_integer_div_round", "az_int_div_round"),
    ("demo_integer_div_round_val_ref", "az_int_div_round"),
    ("demo_integer_div_round_ref_val", "az_int_div_round"),
    ("demo_integer_div_round_ref_ref", "az_int_div_round"),
    ("demo_integer_shl_unsigned_u8", "az_int_shl"),
    ("demo_integer_shl_unsigned_u64", "az_int_shl"),
    ("demo_integer_shl_unsigned_ref_u64", "az_int_shl"),
    ("demo_integer_shl_signed_i8", "az_int_shl"),
    ("demo_integer_shl_signed_i64", "az_int_shl"),
    ("demo_integer_shl_signed_ref_i64", "az_int_shl"),
    ("demo_integer_shr_unsigned_u8", "az_int_shr"),
    ("demo_integer_shr_unsigned_u64", "az_int_shr"),
    ("demo_integer_shr_unsigned_ref_u64", "az_int_shr"),
    ("demo_integer_shr_signed_i8", "az_int_shr"),
    ("demo_integer_shr_signed_i64", "az_int_shr"),
    ("demo_integer_shr_signed_ref_i64", "az_int_shr"),
    ("demo_integer_shr_round_unsigned_u8", "az_int_shr_round"),
    ("demo_integer_shr_round_unsigned_u64", "az_int_shr_round"),
    (
        "demo_integer_shr_round_ref_unsigned_u64",
        "az_int_shr_round",
    ),
    ("demo_integer_shr_round_signed_i8", "az_int_shr_round"),
    ("demo_integer_shr_round_signed_i64", "az_int_shr_round"),
    ("demo_integer_shr_round_ref_signed_i64", "az_int_shr_round"),
    (
        "demo_integer_shr_round_with_ordering",
        "az_int_shr_round_with_ordering",
    ),
    (
        "demo_integer_shr_round_with_ordering_ref",
        "az_int_shr_round_with_ordering",
    ),
    (
        "demo_integer_shr_round_with_ordering_assign",
        "az_int_shr_round_with_ordering",
    ),
    ("demo_integer_pow", "az_int_pow"),
    ("demo_integer_pow_ref", "az_int_pow"),
    ("demo_integer_gcd", "az_int_gcd"),
    ("demo_integer_gcd_val_ref", "az_int_gcd"),
    ("demo_integer_gcd_ref_val", "az_int_gcd"),
    ("demo_integer_gcd_ref_ref", "az_int_gcd"),
    ("demo_natural_extended_gcd", "az_int_extended_gcd"),
    ("demo_natural_extended_gcd_val_ref", "az_int_extended_gcd"),
    ("demo_natural_extended_gcd_ref_val", "az_int_extended_gcd"),
    ("demo_natural_extended_gcd_ref_ref", "az_int_extended_gcd"),
    (
        "demo_integer_multi_balanced_crt",
        "az_int_multi_balanced_crt",
    ),
    ("demo_integer_is_power_of_2", "az_int_is_power_of_2"),
    ("demo_integer_is_power", "az_int_is_power"),
    ("demo_integer_express_as_power", "az_int_express_as_power"),
    ("demo_integer_even", "az_int_parity"),
    ("demo_integer_odd", "az_int_parity"),
    ("demo_integer_sign", "az_int_sign"),
    ("demo_integer_significant_bits", "az_int_significant_bits"),
    ("demo_integer_trailing_zeros", "az_int_trailing_zeros"),
    ("demo_integer_from_string_base", "az_int_from_string_base"),
    ("demo_integer_from_str", "az_int_from_str"),
    ("demo_integer_to_string", "az_int_to_string"),
    ("demo_integer_cmp", "az_int_cmp"),
    ("demo_integer_cmp_product", "az_int_cmp_product"),
    ("demo_integer_cmp_product_neg", "az_int_cmp_product"),
    ("demo_integer_cmp_products", "az_int_cmp_products"),
    ("demo_integer_cmp_products_neg", "az_int_cmp_products"),
    ("demo_integer_vector_dot_sign", "az_int_dot_sign"),
    ("demo_integer_vector_dot_sign_ref_ref", "az_int_dot_sign"),
    ("demo_integer_vector_add", "az_int_vector_add"),
    ("demo_integer_vector_add_val_ref", "az_int_vector_add"),
    ("demo_integer_vector_add_ref_val", "az_int_vector_add"),
    ("demo_integer_vector_add_ref_ref", "az_int_vector_add"),
    ("demo_integer_vector_add_assign", "az_int_vector_add"),
    ("demo_integer_vector_add_assign_ref", "az_int_vector_add"),
    ("demo_integer_vector_sub", "az_int_vector_sub"),
    ("demo_integer_vector_sub_val_ref", "az_int_vector_sub"),
    ("demo_integer_vector_sub_ref_val", "az_int_vector_sub"),
    ("demo_integer_vector_sub_ref_ref", "az_int_vector_sub"),
    ("demo_integer_vector_sub_assign", "az_int_vector_sub"),
    ("demo_integer_vector_sub_assign_ref", "az_int_vector_sub"),
    ("demo_integer_vector_neg", "az_int_vector_neg"),
    ("demo_integer_vector_neg_ref", "az_int_vector_neg"),
    ("demo_integer_vector_neg_assign", "az_int_vector_neg"),
    ("demo_integer_vector_mul_scalar", "az_int_vector_mul_scalar"),
    (
        "demo_integer_vector_mul_scalar_ref",
        "az_int_vector_mul_scalar",
    ),
    (
        "demo_integer_vector_scalar_mul_ref",
        "az_int_vector_mul_scalar",
    ),
    (
        "demo_integer_vector_mul_scalar_assign",
        "az_int_vector_mul_scalar",
    ),
    ("demo_integer_vector_dot", "az_int_vector_dot"),
    ("demo_integer_vector_dot_val_ref", "az_int_vector_dot"),
    ("demo_integer_vector_dot_ref_val", "az_int_vector_dot"),
    ("demo_integer_vector_dot_ref_ref", "az_int_vector_dot"),
    (
        "demo_integer_vector_abs_squared",
        "az_int_vector_abs_squared",
    ),
    (
        "demo_integer_vector_abs_squared_ref",
        "az_int_vector_abs_squared",
    ),
    ("demo_integer_vector_cross", "az_int_vector_cross"),
    ("demo_integer_vector_cross_val_ref", "az_int_vector_cross"),
    ("demo_integer_vector_cross_ref_val", "az_int_vector_cross"),
    ("demo_integer_vector_cross_ref_ref", "az_int_vector_cross"),
    ("demo_integer_vector_cross_assign", "az_int_vector_cross"),
    (
        "demo_integer_vector_cross_assign_ref",
        "az_int_vector_cross",
    ),
    ("demo_integer_vector_index", "az_int_vector_index"),
    ("demo_integer_vector_to_string", "az_int_vector_to_string"),
    (
        "demo_integer_vector_to_debug_string",
        "az_int_vector_to_string",
    ),
    ("demo_integer_vector_from_str", "az_int_vector_from_str"),
    (
        "demo_integer_vector_from_str_targeted",
        "az_int_vector_from_str",
    ),
    ("demo_integer_partial_cmp_natural", "az_int_cmp_natural"),
    (
        "demo_integer_partial_cmp_unsigned_u8",
        "az_int_cmp_unsigned",
    ),
    (
        "demo_integer_partial_cmp_unsigned_u64",
        "az_int_cmp_unsigned",
    ),
    ("demo_integer_partial_cmp_signed_i8", "az_int_cmp_signed"),
    ("demo_integer_partial_cmp_signed_i64", "az_int_cmp_signed"),
    ("demo_integer_eq", "az_int_eq"),
    ("demo_integer_partial_eq_natural", "az_int_eq_natural"),
    ("demo_integer_partial_eq_unsigned_u8", "az_int_eq_unsigned"),
    ("demo_integer_partial_eq_unsigned_u64", "az_int_eq_unsigned"),
    ("demo_integer_partial_eq_signed_i8", "az_int_eq_signed"),
    ("demo_integer_partial_eq_signed_i64", "az_int_eq_signed"),
    ("demo_integer_from_natural", "az_int_from_natural"),
    ("demo_integer_from_natural_ref", "az_int_from_natural"),
    ("demo_integer_from_unsigned_u8", "az_int_from_unsigned"),
    ("demo_integer_from_unsigned_u64", "az_int_from_unsigned"),
    ("demo_integer_from_signed_i8", "az_int_from_signed"),
    ("demo_integer_from_signed_i64", "az_int_from_signed"),
    ("demo_from_sign_and_abs", "az_int_from_sign_and_abs"),
    ("demo_from_sign_and_abs_ref", "az_int_from_sign_and_abs"),
    ("demo_integer_unsigned_abs", "az_int_unsigned_abs"),
    ("demo_integer_unsigned_abs_ref", "az_int_unsigned_abs"),
    (
        "demo_primitive_int_wrapping_from_integer_u8",
        "az_int_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_integer_u64",
        "az_int_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_integer_usize",
        "az_int_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_integer_i8",
        "az_int_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_integer_i64",
        "az_int_wrapping_from",
    ),
    (
        "demo_primitive_int_wrapping_from_integer_isize",
        "az_int_wrapping_from",
    ),
];

// The Integer demos whose generators have no `special_random` mode.
const AZURITE_INTEGER_STAGES_NO_SPECIAL: &[(&str, &str)] = &[
    ("demo_integer_vector_zero", "az_int_vector_zero"),
    (
        "demo_integer_vector_standard_basis_vector",
        "az_int_vector_standard_basis_vector",
    ),
    ("demo_integer_power_of_2", "az_int_power_of_2"),
    ("demo_integer_low_mask", "az_int_low_mask"),
    (
        "demo_integer_from_string_base_targeted",
        "az_int_from_string_base",
    ),
    ("demo_integer_from_str_targeted", "az_int_from_str"),
];

// The GaussianInteger demos checked against Azurite, with the oracle mode that reads each one. The
// modes follow the rows of the "Malachite for Azurite Users: Gaussian Integers" mapping page.
const AZURITE_GAUSSIAN_INTEGER_STAGES: &[(&str, &str)] = &[
    (
        "demo_gaussian_integer_from_integer",
        "az_gauss_int_from_integer",
    ),
    (
        "demo_gaussian_integer_from_natural",
        "az_gauss_int_from_natural",
    ),
    (
        "demo_gaussian_integer_imaginary_from_integer",
        "az_gauss_int_imaginary_from",
    ),
    (
        "demo_gaussian_integer_imaginary_from_natural",
        "az_gauss_int_imaginary_from",
    ),
    (
        "demo_integer_try_from_gaussian_integer",
        "az_gauss_int_integer_try_from",
    ),
    (
        "demo_integer_try_from_gaussian_integer_ref",
        "az_gauss_int_integer_try_from",
    ),
    (
        "demo_natural_try_from_gaussian_integer",
        "az_gauss_int_natural_try_from",
    ),
    (
        "demo_natural_try_from_gaussian_integer_ref",
        "az_gauss_int_natural_try_from",
    ),
    (
        "demo_integer_convertible_from_gaussian_integer",
        "az_gauss_int_integer_convertible_from",
    ),
    (
        "demo_natural_convertible_from_gaussian_integer",
        "az_gauss_int_natural_convertible_from",
    ),
    (
        "demo_gaussian_integer_is_integer",
        "az_gauss_int_is_integer",
    ),
    ("demo_gaussian_integer_is_real", "az_gauss_int_is_real"),
    ("demo_gaussian_integer_to_string", "az_gauss_int_to_string"),
    (
        "demo_real_gaussian_integer_to_string",
        "az_gauss_int_to_string",
    ),
    (
        "demo_imaginary_gaussian_integer_to_string",
        "az_gauss_int_to_string",
    ),
    ("demo_gaussian_integer_from_str", "az_gauss_int_from_str"),
    (
        "demo_gaussian_integer_from_str_targeted",
        "az_gauss_int_from_str",
    ),
    ("demo_comparable_gaussian_integer_cmp", "az_gauss_int_cmp"),
    (
        "demo_polar_comparable_gaussian_integer_cmp",
        "az_gauss_int_polar_cmp",
    ),
    (
        "demo_polar_comparable_gaussian_integer_cmp_equal_norms",
        "az_gauss_int_polar_cmp",
    ),
    ("demo_gaussian_integer_cmp_abs", "az_gauss_int_cmp_abs"),
    ("demo_gaussian_integer_eq_abs", "az_gauss_int_eq_abs"),
    (
        "demo_gaussian_integer_partial_eq_integer",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_integer_partial_eq_gaussian_integer",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_integer",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_integer_eq_abs_gaussian_integer",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_integer",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_integer_partial_cmp_abs_gaussian_integer",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_natural",
        "az_gauss_int_eq_natural",
    ),
    (
        "demo_natural_partial_eq_gaussian_integer",
        "az_gauss_int_eq_natural_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_natural",
        "az_gauss_int_eq_abs_natural",
    ),
    (
        "demo_natural_eq_abs_gaussian_integer",
        "az_gauss_int_eq_abs_natural_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_natural",
        "az_gauss_int_cmp_abs_natural",
    ),
    (
        "demo_natural_partial_cmp_abs_gaussian_integer",
        "az_gauss_int_cmp_abs_natural_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_unsigned_u8",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_integer_u8",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_unsigned_u8",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_integer_u8",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_unsigned_u8",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_integer_u8",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_unsigned_u16",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_integer_u16",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_unsigned_u16",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_integer_u16",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_unsigned_u16",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_integer_u16",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_unsigned_u32",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_integer_u32",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_unsigned_u32",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_integer_u32",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_unsigned_u32",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_integer_u32",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_unsigned_u64",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_integer_u64",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_unsigned_u64",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_integer_u64",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_unsigned_u64",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_integer_u64",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_unsigned_u128",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_integer_u128",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_unsigned_u128",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_integer_u128",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_unsigned_u128",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_integer_u128",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_unsigned_usize",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_integer_usize",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_unsigned_usize",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_integer_usize",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_unsigned_usize",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_integer_usize",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_signed_i8",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_integer_i8",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_signed_i8",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_integer_i8",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_signed_i8",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_integer_i8",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_signed_i16",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_integer_i16",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_signed_i16",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_integer_i16",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_signed_i16",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_integer_i16",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_signed_i32",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_integer_i32",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_signed_i32",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_integer_i32",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_signed_i32",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_integer_i32",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_signed_i64",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_integer_i64",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_signed_i64",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_integer_i64",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_signed_i64",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_integer_i64",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_signed_i128",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_integer_i128",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_signed_i128",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_integer_i128",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_signed_i128",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_integer_i128",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_signed_isize",
        "az_gauss_int_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_integer_isize",
        "az_gauss_int_eq_integer_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_signed_isize",
        "az_gauss_int_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_integer_isize",
        "az_gauss_int_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_signed_isize",
        "az_gauss_int_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_integer_isize",
        "az_gauss_int_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_float_f32",
        "az_gauss_int_eq_float_f32",
    ),
    (
        "demo_float_partial_eq_gaussian_integer_f32",
        "az_gauss_int_eq_float_f32_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_float_f32",
        "az_gauss_int_eq_abs_float_f32",
    ),
    (
        "demo_float_eq_abs_gaussian_integer_f32",
        "az_gauss_int_eq_abs_float_f32_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_float_f32",
        "az_gauss_int_cmp_abs_float_f32",
    ),
    (
        "demo_float_partial_cmp_abs_gaussian_integer_f32",
        "az_gauss_int_cmp_abs_float_f32_rev",
    ),
    (
        "demo_gaussian_integer_partial_eq_float_f64",
        "az_gauss_int_eq_float_f64",
    ),
    (
        "demo_float_partial_eq_gaussian_integer_f64",
        "az_gauss_int_eq_float_f64_rev",
    ),
    (
        "demo_gaussian_integer_eq_abs_float_f64",
        "az_gauss_int_eq_abs_float_f64",
    ),
    (
        "demo_float_eq_abs_gaussian_integer_f64",
        "az_gauss_int_eq_abs_float_f64_rev",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_float_f64",
        "az_gauss_int_cmp_abs_float_f64",
    ),
    (
        "demo_float_partial_cmp_abs_gaussian_integer_f64",
        "az_gauss_int_cmp_abs_float_f64_rev",
    ),
    (
        "demo_exhaustive_gaussian_integers",
        "az_gauss_int_exhaustive_indexed",
    ),
    (
        "demo_exhaustive_real_gaussian_integers",
        "az_gauss_int_exhaustive_indexed",
    ),
    (
        "demo_exhaustive_imaginary_gaussian_integers",
        "az_gauss_int_exhaustive_indexed",
    ),
    (
        "demo_gaussian_integer_significant_bits",
        "az_gauss_int_significant_bits",
    ),
    (
        "demo_gaussian_integer_max_significant_bits",
        "az_gauss_int_max_significant_bits",
    ),
    (
        "demo_gaussian_integer_remove_one_plus_i",
        "az_gauss_int_remove_one_plus_i",
    ),
    (
        "demo_gaussian_integer_remove_one_plus_i_assign",
        "az_gauss_int_remove_one_plus_i",
    ),
    (
        "demo_gaussian_integer_abs_squared",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_abs_squared_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_abs_squared_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_add", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_add_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_add_assign_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_add_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_add_ref_val",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_add_val_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_canonical_primitive_part",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_canonical_primitive_part_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_canonical_unit_i_pow",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_canonicalize_gaussian_unit",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_canonicalize_gaussian_unit_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_canonicalize_unit",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_canonicalize_unit_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_canonicalize_unit_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_checked_div",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_checked_div_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_checked_div_ref_val",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_checked_div_val_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_checked_sqrt",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_checked_sqrt_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_checked_sqrts",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_conjugate", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_conjugate_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_conjugate_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_content", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_content_and_primitive_part",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_content_and_primitive_part_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_content_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_div", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_div_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_assign_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_assign_rem",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_assign_rem_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_div_exact", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_div_exact_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_exact_assign_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_exact_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_exact_ref_val",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_exact_val_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_div_i", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_div_i_assign",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_div_i_ref", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_div_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_ref_val",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_div_rem", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_div_rem_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_rem_ref_val",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_rem_val_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_div_val_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_gcd", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_gcd_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_gcd_assign_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_gcd_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_gcd_ref_val",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_gcd_val_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_height_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_height_significant_bits",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_into_height",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_is_power_of_2",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_is_unit", "az_gauss_int_arithmetic"),
    ("demo_gaussian_integer_mul", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_mul_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_mul_assign_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_mul_i", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_mul_i_assign",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_mul_i_pow", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_mul_i_pow_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_mul_i_pow_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_mul_i_ref", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_mul_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_mul_ref_val",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_mul_val_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_neg", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_neg_assign",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_neg_ref", "az_gauss_int_arithmetic"),
    ("demo_gaussian_integer_pow", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_pow_assign",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_pow_ref", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_primitive_part",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_primitive_part_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_primitive_part_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_product", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_ref_product",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_ref_sum", "az_gauss_int_arithmetic"),
    ("demo_gaussian_integer_rem", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_rem_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_rem_assign_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_rem_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_rem_ref_val",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_rem_val_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_square", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_square_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_square_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_sub", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_sub_assign",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_sub_assign_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_sub_ref_ref",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_sub_ref_val",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_sub_val_ref",
        "az_gauss_int_arithmetic",
    ),
    ("demo_gaussian_integer_sum", "az_gauss_int_arithmetic"),
    ("demo_gaussian_integer_to_height", "az_gauss_int_arithmetic"),
    (
        "demo_gaussian_integer_shl_assign_unsigned_u8",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_assign_unsigned_u16",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_assign_unsigned_u32",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_assign_unsigned_u64",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_assign_unsigned_u128",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_assign_unsigned_usize",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_u8",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_u16",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_u32",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_u64",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_u128",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_usize",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_ref_u8",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_ref_u16",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_ref_u32",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_ref_u64",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_ref_u128",
        "az_gauss_int_arithmetic",
    ),
    (
        "demo_gaussian_integer_shl_unsigned_ref_usize",
        "az_gauss_int_arithmetic",
    ),
];

// The GaussianInteger demos whose generators have no `special_random` mode.
const AZURITE_GAUSSIAN_INTEGER_STAGES_NO_SPECIAL: &[(&str, &str)] = &[(
    "demo_gaussian_integer_power_of_2",
    "az_gauss_int_arithmetic",
)];

// The GaussianRational demos checked against Azurite, with the oracle mode that reads each one. The
// modes follow the rows of the "Malachite for Azurite Users: Gaussian Rationals" mapping page.
const AZURITE_GAUSSIAN_RATIONAL_STAGES: &[(&str, &str)] = &[
    ("demo_gaussian_rational_numerator_ref", "az_gauss_rat_parts"),
    (
        "demo_gaussian_rational_denominator_ref",
        "az_gauss_rat_parts",
    ),
    (
        "demo_gaussian_rational_into_numerator_and_denominator",
        "az_gauss_rat_parts",
    ),
    (
        "demo_gaussian_rational_from_numerator_and_denominator",
        "az_gauss_rat_parts",
    ),
    ("demo_gaussian_rational_real", "az_gauss_rat_parts"),
    ("demo_gaussian_rational_imaginary", "az_gauss_rat_parts"),
    (
        "demo_gaussian_rational_into_real_and_imaginary",
        "az_gauss_rat_parts",
    ),
    (
        "demo_gaussian_rational_from_real_and_imaginary",
        "az_gauss_rat_parts",
    ),
    (
        "demo_gaussian_rational_mutate_numerator",
        "az_gauss_rat_parts",
    ),
    (
        "demo_gaussian_rational_mutate_denominator",
        "az_gauss_rat_parts",
    ),
    (
        "demo_gaussian_rational_mutate_numerator_and_denominator",
        "az_gauss_rat_parts",
    ),
    (
        "demo_gaussian_rational_from_gaussian_integer",
        "az_gauss_rat_from_gaussian_integer",
    ),
    (
        "demo_gaussian_rational_from_integer",
        "az_gauss_rat_from_integer",
    ),
    (
        "demo_gaussian_rational_from_rational",
        "az_gauss_rat_from_rational",
    ),
    (
        "demo_gaussian_rational_imaginary_from_integer",
        "az_gauss_rat_from_integer",
    ),
    (
        "demo_gaussian_rational_imaginary_from_rational",
        "az_gauss_rat_from_rational",
    ),
    (
        "demo_gaussian_integer_try_from_gaussian_rational",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_gaussian_integer_try_from_gaussian_rational_ref",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_gaussian_integer_convertible_from_gaussian_rational",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_integer_try_from_gaussian_rational",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_integer_try_from_gaussian_rational_ref",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_integer_convertible_from_gaussian_rational",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_natural_try_from_gaussian_rational",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_natural_try_from_gaussian_rational_ref",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_natural_convertible_from_gaussian_rational",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_rational_try_from_gaussian_rational",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_rational_try_from_gaussian_rational_ref",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_rational_convertible_from_gaussian_rational",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_gaussian_rational_is_gaussian_integer",
        "az_gauss_rat_conversion",
    ),
    (
        "demo_gaussian_rational_is_integer",
        "az_gauss_rat_conversion",
    ),
    ("demo_gaussian_rational_is_real", "az_gauss_rat_conversion"),
    ("demo_gaussian_rational_to_string", "az_gauss_rat_to_string"),
    (
        "demo_real_gaussian_rational_to_string",
        "az_gauss_rat_to_string",
    ),
    (
        "demo_imaginary_gaussian_rational_to_string",
        "az_gauss_rat_to_string",
    ),
    ("demo_gaussian_rational_from_str", "az_gauss_rat_from_str"),
    (
        "demo_gaussian_rational_from_str_targeted",
        "az_gauss_rat_from_str",
    ),
    ("demo_comparable_gaussian_rational_cmp", "az_gauss_rat_cmp"),
    ("demo_gaussian_rational_cmp_abs", "az_gauss_rat_abs"),
    ("demo_gaussian_rational_eq_abs", "az_gauss_rat_abs"),
    (
        "demo_gaussian_rational_partial_eq_gaussian_integer",
        "az_gauss_rat_eq_gaussian_integer",
    ),
    (
        "demo_gaussian_integer_partial_eq_gaussian_rational",
        "az_gauss_rat_eq_gaussian_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_gaussian_integer",
        "az_gauss_rat_eq_abs_gaussian_integer",
    ),
    (
        "demo_gaussian_integer_eq_abs_gaussian_rational",
        "az_gauss_rat_eq_abs_gaussian_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_gaussian_integer",
        "az_gauss_rat_cmp_abs_gaussian_integer",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_gaussian_rational",
        "az_gauss_rat_cmp_abs_gaussian_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_integer",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_integer_partial_eq_gaussian_rational",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_integer",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_integer_eq_abs_gaussian_rational",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_integer",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_integer_partial_cmp_abs_gaussian_rational",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_natural",
        "az_gauss_rat_eq_natural",
    ),
    (
        "demo_natural_partial_eq_gaussian_rational",
        "az_gauss_rat_eq_natural_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_natural",
        "az_gauss_rat_eq_abs_natural",
    ),
    (
        "demo_natural_eq_abs_gaussian_rational",
        "az_gauss_rat_eq_abs_natural_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_natural",
        "az_gauss_rat_cmp_abs_natural",
    ),
    (
        "demo_natural_partial_cmp_abs_gaussian_rational",
        "az_gauss_rat_cmp_abs_natural_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_rational",
        "az_gauss_rat_eq_rational",
    ),
    (
        "demo_rational_partial_eq_gaussian_rational",
        "az_gauss_rat_eq_rational_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_rational",
        "az_gauss_rat_eq_abs_rational",
    ),
    (
        "demo_rational_eq_abs_gaussian_rational",
        "az_gauss_rat_eq_abs_rational_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_rational",
        "az_gauss_rat_cmp_abs_rational",
    ),
    (
        "demo_rational_partial_cmp_abs_gaussian_rational",
        "az_gauss_rat_cmp_abs_rational_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_unsigned_u8",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_rational_u8",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_unsigned_u8",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_rational_u8",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_unsigned_u8",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_rational_u8",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_unsigned_u16",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_rational_u16",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_unsigned_u16",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_rational_u16",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_unsigned_u16",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_rational_u16",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_unsigned_u32",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_rational_u32",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_unsigned_u32",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_rational_u32",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_unsigned_u32",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_rational_u32",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_unsigned_u64",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_rational_u64",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_unsigned_u64",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_rational_u64",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_unsigned_u64",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_rational_u64",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_unsigned_u128",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_rational_u128",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_unsigned_u128",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_rational_u128",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_unsigned_u128",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_rational_u128",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_unsigned_usize",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_unsigned_partial_eq_gaussian_rational_usize",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_unsigned_usize",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_unsigned_eq_abs_gaussian_rational_usize",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_unsigned_usize",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_unsigned_partial_cmp_abs_gaussian_rational_usize",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_signed_i8",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_rational_i8",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_signed_i8",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_rational_i8",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_signed_i8",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_rational_i8",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_signed_i16",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_rational_i16",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_signed_i16",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_rational_i16",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_signed_i16",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_rational_i16",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_signed_i32",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_rational_i32",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_signed_i32",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_rational_i32",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_signed_i32",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_rational_i32",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_signed_i64",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_rational_i64",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_signed_i64",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_rational_i64",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_signed_i64",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_rational_i64",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_signed_i128",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_rational_i128",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_signed_i128",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_rational_i128",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_signed_i128",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_rational_i128",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_signed_isize",
        "az_gauss_rat_eq_integer",
    ),
    (
        "demo_signed_partial_eq_gaussian_rational_isize",
        "az_gauss_rat_eq_integer_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_signed_isize",
        "az_gauss_rat_eq_abs_integer",
    ),
    (
        "demo_signed_eq_abs_gaussian_rational_isize",
        "az_gauss_rat_eq_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_signed_isize",
        "az_gauss_rat_cmp_abs_integer",
    ),
    (
        "demo_signed_partial_cmp_abs_gaussian_rational_isize",
        "az_gauss_rat_cmp_abs_integer_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_float_f32",
        "az_gauss_rat_eq_float_f32",
    ),
    (
        "demo_float_partial_eq_gaussian_rational_f32",
        "az_gauss_rat_eq_float_f32_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_float_f32",
        "az_gauss_rat_eq_abs_float_f32",
    ),
    (
        "demo_float_eq_abs_gaussian_rational_f32",
        "az_gauss_rat_eq_abs_float_f32_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_float_f32",
        "az_gauss_rat_cmp_abs_float_f32",
    ),
    (
        "demo_float_partial_cmp_abs_gaussian_rational_f32",
        "az_gauss_rat_cmp_abs_float_f32_rev",
    ),
    (
        "demo_gaussian_rational_partial_eq_float_f64",
        "az_gauss_rat_eq_float_f64",
    ),
    (
        "demo_float_partial_eq_gaussian_rational_f64",
        "az_gauss_rat_eq_float_f64_rev",
    ),
    (
        "demo_gaussian_rational_eq_abs_float_f64",
        "az_gauss_rat_eq_abs_float_f64",
    ),
    (
        "demo_float_eq_abs_gaussian_rational_f64",
        "az_gauss_rat_eq_abs_float_f64_rev",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_float_f64",
        "az_gauss_rat_cmp_abs_float_f64",
    ),
    (
        "demo_float_partial_cmp_abs_gaussian_rational_f64",
        "az_gauss_rat_cmp_abs_float_f64_rev",
    ),
    (
        "demo_exhaustive_gaussian_rationals",
        "az_gauss_rat_exhaustive_indexed",
    ),
    (
        "demo_exhaustive_real_gaussian_rationals",
        "az_gauss_rat_exhaustive_indexed",
    ),
    (
        "demo_exhaustive_imaginary_gaussian_rationals",
        "az_gauss_rat_exhaustive_indexed",
    ),
    (
        "demo_gaussian_rational_significant_bits",
        "az_gauss_rat_significant_bits",
    ),
    (
        "demo_gaussian_rational_abs_squared",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_abs_squared_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_abs_squared_assign",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_add", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_add_val_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_add_ref_val",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_add_ref_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_add_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_add_assign_ref",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_sum", "az_gauss_rat_arithmetic"),
    ("demo_gaussian_rational_ref_sum", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_content_and_canonical_primitive_part",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_content_and_canonical_primitive_part_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonical_primitive_part",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonical_primitive_part_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonical_unit_i_pow",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonicalize_gaussian_unit",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonicalize_gaussian_unit_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonicalize_gaussian_unit_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonicalize_unit",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonicalize_unit_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_canonicalize_unit_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_conjugate",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_conjugate_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_conjugate_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_content_and_primitive_part",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_content_and_primitive_part_ref",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_content", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_content_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_primitive_part",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_primitive_part_ref",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_div", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_div_val_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_div_ref_val",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_div_ref_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_div_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_div_assign_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_checked_div",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_checked_div_val_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_checked_div_ref_val",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_checked_div_ref_ref",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_div_i", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_div_i_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_div_i_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_to_height",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_into_height",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_height_significant_bits",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_is_power_of_2",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_is_unit", "az_gauss_rat_arithmetic"),
    ("demo_gaussian_rational_mul", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_mul_val_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_mul_ref_val",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_mul_ref_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_mul_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_mul_assign_ref",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_product", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_ref_product",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_mul_i", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_mul_i_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_mul_i_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_mul_i_pow_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_mul_i_pow",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_mul_i_pow_ref",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_neg", "az_gauss_rat_arithmetic"),
    ("demo_gaussian_rational_neg_ref", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_neg_assign",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_pow_u64", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_pow_u64_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_pow_assign_u64",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_pow_i64", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_pow_i64_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_pow_assign_i64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_reciprocal",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_reciprocal_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_reciprocal_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_unsigned_u8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_unsigned_u16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_unsigned_u32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_unsigned_u64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_unsigned_u128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_unsigned_usize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_signed_i8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_signed_i16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_signed_i32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_signed_i64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_signed_i128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_assign_signed_isize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_u8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_u16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_u32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_u64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_u128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_usize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_i8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_i16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_i32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_i64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_i128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_isize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_ref_u8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_ref_u16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_ref_u32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_ref_u64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_ref_u128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_unsigned_ref_usize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_ref_i8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_ref_i16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_ref_i32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_ref_i64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_ref_i128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shl_signed_ref_isize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_unsigned_u8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_unsigned_u16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_unsigned_u32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_unsigned_u64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_unsigned_u128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_unsigned_usize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_signed_i8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_signed_i16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_signed_i32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_signed_i64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_signed_i128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_assign_signed_isize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_u8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_u16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_u32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_u64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_u128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_usize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_i8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_i16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_i32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_i64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_i128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_isize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_ref_u8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_ref_u16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_ref_u32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_ref_u64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_ref_u128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_unsigned_ref_usize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_ref_i8",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_ref_i16",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_ref_i32",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_ref_i64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_ref_i128",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_shr_signed_ref_isize",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_checked_sqrt",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_checked_sqrt_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_checked_sqrts",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_square", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_square_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_square_assign",
        "az_gauss_rat_arithmetic",
    ),
    ("demo_gaussian_rational_sub", "az_gauss_rat_arithmetic"),
    (
        "demo_gaussian_rational_sub_val_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_sub_ref_val",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_sub_ref_ref",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_sub_assign",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_sub_assign_ref",
        "az_gauss_rat_arithmetic",
    ),
];

// The GaussianRational demos whose generators have no `special_random` mode.
const AZURITE_GAUSSIAN_RATIONAL_STAGES_NO_SPECIAL: &[(&str, &str)] = &[
    (
        "demo_gaussian_rational_power_of_2_u64",
        "az_gauss_rat_arithmetic",
    ),
    (
        "demo_gaussian_rational_power_of_2_i64",
        "az_gauss_rat_arithmetic",
    ),
];

// The UnsignedVector demos checked against Azurite: the modular ones, read by the same modes as the
// NaturalVector ones, and those of UnsignedVector<u64>'s interface and strings, read as vectors of
// AzZModPow2 64.
const AZURITE_UNSIGNED_VECTOR_STAGES: &[(&str, &str)] = &[
    ("demo_unsigned_vector_mod_add", "az_nat_vector_mod_add"),
    (
        "demo_unsigned_vector_mod_add_ref_ref",
        "az_nat_vector_mod_add",
    ),
    (
        "demo_unsigned_vector_mod_add_assign",
        "az_nat_vector_mod_add",
    ),
    ("demo_unsigned_vector_mod_sub", "az_nat_vector_mod_sub"),
    (
        "demo_unsigned_vector_mod_sub_ref_ref",
        "az_nat_vector_mod_sub",
    ),
    (
        "demo_unsigned_vector_mod_sub_assign",
        "az_nat_vector_mod_sub",
    ),
    ("demo_unsigned_vector_mod_neg", "az_nat_vector_mod_neg"),
    ("demo_unsigned_vector_mod_neg_ref", "az_nat_vector_mod_neg"),
    (
        "demo_unsigned_vector_mod_neg_assign",
        "az_nat_vector_mod_neg",
    ),
    ("demo_unsigned_vector_mod_mul_u8", "az_nat_vector_mod_mul"),
    ("demo_unsigned_vector_mod_mul_u16", "az_nat_vector_mod_mul"),
    ("demo_unsigned_vector_mod_mul_u32", "az_nat_vector_mod_mul"),
    ("demo_unsigned_vector_mod_mul_u64", "az_nat_vector_mod_mul"),
    ("demo_unsigned_vector_mod_mul_u128", "az_nat_vector_mod_mul"),
    (
        "demo_unsigned_vector_mod_mul_usize",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_ref_u8",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_ref_u16",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_ref_u32",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_ref_u64",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_ref_u128",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_ref_usize",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_assign_u8",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_assign_u16",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_assign_u32",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_assign_u64",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_assign_u128",
        "az_nat_vector_mod_mul",
    ),
    (
        "demo_unsigned_vector_mod_mul_assign_usize",
        "az_nat_vector_mod_mul",
    ),
    ("demo_unsigned_vector_mod_dot", "az_nat_vector_mod_dot"),
    (
        "demo_unsigned_vector_mod_dot_ref_ref",
        "az_nat_vector_mod_dot",
    ),
    (
        "demo_unsigned_vector_mod_abs_squared",
        "az_nat_vector_mod_abs_squared",
    ),
    (
        "demo_unsigned_vector_mod_abs_squared_ref",
        "az_nat_vector_mod_abs_squared",
    ),
    (
        "demo_unsigned_vector_mod_cross_u8",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_u16",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_u32",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_u64",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_u128",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_usize",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_ref_u8",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_ref_u16",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_ref_u32",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_ref_u64",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_ref_u128",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_ref_usize",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_assign_u8",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_assign_u16",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_assign_u32",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_assign_u64",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_assign_u128",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_cross_assign_usize",
        "az_nat_vector_mod_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_add",
        "az_nat_vector_mod_power_of_2_add",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_add_ref_ref",
        "az_nat_vector_mod_power_of_2_add",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_add_assign",
        "az_nat_vector_mod_power_of_2_add",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_sub",
        "az_nat_vector_mod_power_of_2_sub",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_sub_ref_ref",
        "az_nat_vector_mod_power_of_2_sub",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_sub_assign",
        "az_nat_vector_mod_power_of_2_sub",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_neg",
        "az_nat_vector_mod_power_of_2_neg",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_neg_ref",
        "az_nat_vector_mod_power_of_2_neg",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_neg_assign",
        "az_nat_vector_mod_power_of_2_neg",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_u8",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_u16",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_u32",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_u64",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_u128",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_usize",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_ref_u8",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_ref_u16",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_ref_u32",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_ref_u64",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_ref_u128",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_ref_usize",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_assign_u8",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_assign_u16",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_assign_u32",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_assign_u64",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_assign_u128",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_mul_assign_usize",
        "az_nat_vector_mod_power_of_2_mul",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_dot",
        "az_nat_vector_mod_power_of_2_dot",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_dot_ref_ref",
        "az_nat_vector_mod_power_of_2_dot",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_abs_squared",
        "az_nat_vector_mod_power_of_2_abs_squared",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_abs_squared_ref",
        "az_nat_vector_mod_power_of_2_abs_squared",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_u8",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_u16",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_u32",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_u64",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_u128",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_usize",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_ref_u8",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_ref_u16",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_ref_u32",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_ref_u64",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_ref_u128",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_ref_usize",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_assign_u8",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_assign_u16",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_assign_u32",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_assign_u64",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_assign_u128",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    (
        "demo_unsigned_vector_mod_power_of_2_cross_assign_usize",
        "az_nat_vector_mod_power_of_2_cross",
    ),
    ("demo_unsigned_vector_index", "az_u64_vector_index"),
    ("demo_unsigned_vector_index_mut", "az_u64_vector_index_mut"),
    ("demo_unsigned_vector_to_string", "az_u64_vector_to_string"),
    (
        "demo_unsigned_vector_to_debug_string",
        "az_u64_vector_to_string",
    ),
    ("demo_unsigned_vector_from_str", "az_u64_vector_from_str"),
    (
        "demo_unsigned_vector_from_str_targeted",
        "az_u64_vector_from_str",
    ),
];

// The UnsignedVector demos with no special_random mode.
const AZURITE_UNSIGNED_VECTOR_STAGES_NO_SPECIAL: &[(&str, &str)] = &[
    ("demo_unsigned_vector_zero", "az_u64_vector_zero"),
    (
        "demo_unsigned_vector_standard_basis_vector",
        "az_u64_vector_standard_basis_vector",
    ),
];

// The `mod_power_of_2_*` demos checked against Azurite's `AzZModPow2` type, with the oracle mode
// that reads each one. The modes follow the rows of the "Malachite for Azurite Users: Integers
// Modulo a Power of 2" mapping page.
const AZURITE_MOD_POWER_OF_2_STAGES: &[(&str, &str)] = &[
    ("demo_natural_mod_power_of_2_add", "az_zmod_pow2_add"),
    (
        "demo_natural_mod_power_of_2_add_val_ref",
        "az_zmod_pow2_add",
    ),
    (
        "demo_natural_mod_power_of_2_add_ref_val",
        "az_zmod_pow2_add",
    ),
    (
        "demo_natural_mod_power_of_2_add_ref_ref",
        "az_zmod_pow2_add",
    ),
    ("demo_natural_mod_power_of_2_sub", "az_zmod_pow2_sub"),
    (
        "demo_natural_mod_power_of_2_sub_val_ref",
        "az_zmod_pow2_sub",
    ),
    (
        "demo_natural_mod_power_of_2_sub_ref_val",
        "az_zmod_pow2_sub",
    ),
    (
        "demo_natural_mod_power_of_2_sub_ref_ref",
        "az_zmod_pow2_sub",
    ),
    ("demo_natural_mod_power_of_2_mul", "az_zmod_pow2_mul"),
    (
        "demo_natural_mod_power_of_2_mul_val_ref",
        "az_zmod_pow2_mul",
    ),
    (
        "demo_natural_mod_power_of_2_mul_ref_val",
        "az_zmod_pow2_mul",
    ),
    (
        "demo_natural_mod_power_of_2_mul_ref_ref",
        "az_zmod_pow2_mul",
    ),
    ("demo_natural_mod_power_of_2_square", "az_zmod_pow2_square"),
    (
        "demo_natural_mod_power_of_2_square_ref",
        "az_zmod_pow2_square",
    ),
    ("demo_natural_mod_power_of_2_neg", "az_zmod_pow2_neg"),
    ("demo_natural_mod_power_of_2_neg_ref", "az_zmod_pow2_neg"),
    ("demo_natural_mod_power_of_2_pow", "az_zmod_pow2_pow"),
    (
        "demo_natural_mod_power_of_2_pow_val_ref",
        "az_zmod_pow2_pow",
    ),
    (
        "demo_natural_mod_power_of_2_pow_ref_val",
        "az_zmod_pow2_pow",
    ),
    (
        "demo_natural_mod_power_of_2_pow_ref_ref",
        "az_zmod_pow2_pow",
    ),
    (
        "demo_natural_mod_power_of_2_inverse",
        "az_zmod_pow2_inverse",
    ),
    (
        "demo_natural_mod_power_of_2_inverse_ref",
        "az_zmod_pow2_inverse",
    ),
    ("demo_natural_mod_power_of_2_sqrt", "az_zmod_pow2_sqrt"),
    ("demo_natural_mod_power_of_2_sqrt_ref", "az_zmod_pow2_sqrt"),
    (
        "demo_natural_mod_power_of_2_shl_unsigned_u8",
        "az_zmod_pow2_shl",
    ),
    (
        "demo_natural_mod_power_of_2_shl_unsigned_u64",
        "az_zmod_pow2_shl",
    ),
    (
        "demo_natural_mod_power_of_2_shl_unsigned_ref_u64",
        "az_zmod_pow2_shl",
    ),
    (
        "demo_natural_mod_power_of_2_shl_signed_i8",
        "az_zmod_pow2_shl",
    ),
    (
        "demo_natural_mod_power_of_2_shl_signed_i64",
        "az_zmod_pow2_shl",
    ),
    (
        "demo_natural_mod_power_of_2_shl_signed_ref_i64",
        "az_zmod_pow2_shl",
    ),
    ("demo_natural_mod_power_of_2_shr_i8", "az_zmod_pow2_shr"),
    ("demo_natural_mod_power_of_2_shr_i64", "az_zmod_pow2_shr"),
    (
        "demo_natural_mod_power_of_2_shr_ref_i64",
        "az_zmod_pow2_shr",
    ),
    (
        "demo_natural_mod_power_of_2_is_reduced",
        "az_zmod_pow2_is_reduced",
    ),
    ("demo_natural_eq_mod_power_of_2", "az_zmod_pow2_eq"),
    ("demo_integer_mod_power_of_2", "az_zmod_pow2_of_int"),
    ("demo_integer_mod_power_of_2_ref", "az_zmod_pow2_of_int"),
];

// The `mod_*` demos checked against Azurite's `AzZMod` type, with the oracle mode that reads each
// one. The modes follow the rows of the "Malachite for Azurite Users: Integers Modulo a Natural"
// mapping page.
const AZURITE_MOD_STAGES: &[(&str, &str)] = &[
    ("demo_natural_mod_add_mul", "az_zmod_add_mul"),
    ("demo_natural_mod_add_mul_ref", "az_zmod_add_mul"),
    ("demo_natural_mod_add_mul_assign", "az_zmod_add_mul"),
    ("demo_natural_mod_sub_mul", "az_zmod_sub_mul"),
    ("demo_natural_mod_sub_mul_ref", "az_zmod_sub_mul"),
    ("demo_natural_mod_sub_mul_assign", "az_zmod_sub_mul"),
    ("demo_natural_mod_add_mul_shl", "az_zmod_add_mul_shl"),
    ("demo_natural_mod_add_mul_shl_ref", "az_zmod_add_mul_shl"),
    ("demo_natural_mod_add_mul_shl_assign", "az_zmod_add_mul_shl"),
    ("demo_natural_mod_sub_mul_shl", "az_zmod_sub_mul_shl"),
    ("demo_natural_mod_sub_mul_shl_ref", "az_zmod_sub_mul_shl"),
    ("demo_natural_mod_sub_mul_shl_assign", "az_zmod_sub_mul_shl"),
    ("demo_natural_mod_sum", "az_zmod_sum"),
    ("demo_natural_mod_sum_ref", "az_zmod_sum"),
    ("demo_natural_mod_product", "az_zmod_product"),
    ("demo_natural_mod_product_ref", "az_zmod_product"),
    (
        "demo_natural_mod_power_of_2_add_mul",
        "az_zmod_pow2_add_mul",
    ),
    (
        "demo_natural_mod_power_of_2_add_mul_ref",
        "az_zmod_pow2_add_mul",
    ),
    (
        "demo_natural_mod_power_of_2_add_mul_assign",
        "az_zmod_pow2_add_mul",
    ),
    (
        "demo_natural_mod_power_of_2_sub_mul",
        "az_zmod_pow2_sub_mul",
    ),
    (
        "demo_natural_mod_power_of_2_sub_mul_ref",
        "az_zmod_pow2_sub_mul",
    ),
    (
        "demo_natural_mod_power_of_2_sub_mul_assign",
        "az_zmod_pow2_sub_mul",
    ),
    (
        "demo_natural_mod_power_of_2_add_mul_shl",
        "az_zmod_pow2_add_mul_shl",
    ),
    (
        "demo_natural_mod_power_of_2_add_mul_shl_ref",
        "az_zmod_pow2_add_mul_shl",
    ),
    (
        "demo_natural_mod_power_of_2_add_mul_shl_assign",
        "az_zmod_pow2_add_mul_shl",
    ),
    (
        "demo_natural_mod_power_of_2_sub_mul_shl",
        "az_zmod_pow2_sub_mul_shl",
    ),
    (
        "demo_natural_mod_power_of_2_sub_mul_shl_ref",
        "az_zmod_pow2_sub_mul_shl",
    ),
    (
        "demo_natural_mod_power_of_2_sub_mul_shl_assign",
        "az_zmod_pow2_sub_mul_shl",
    ),
    ("demo_natural_mod_power_of_2_sum", "az_zmod_pow2_sum"),
    ("demo_natural_mod_power_of_2_sum_ref", "az_zmod_pow2_sum"),
    (
        "demo_natural_mod_power_of_2_product",
        "az_zmod_pow2_product",
    ),
    (
        "demo_natural_mod_power_of_2_product_ref",
        "az_zmod_pow2_product",
    ),
    ("demo_natural_mod_div_list", "az_zmod_div_list"),
    ("demo_natural_mod_div_list_val_val_ref", "az_zmod_div_list"),
    ("demo_natural_mod_div_list_val_ref_val", "az_zmod_div_list"),
    ("demo_natural_mod_div_list_val_ref_ref", "az_zmod_div_list"),
    ("demo_natural_mod_div_list_ref_val_val", "az_zmod_div_list"),
    ("demo_natural_mod_div_list_ref_val_ref", "az_zmod_div_list"),
    ("demo_natural_mod_div_list_ref_ref_val", "az_zmod_div_list"),
    ("demo_natural_mod_div_list_ref_ref_ref", "az_zmod_div_list"),
    ("demo_natural_mod_add", "az_zmod_add"),
    ("demo_natural_mod_add_val_val_ref", "az_zmod_add"),
    ("demo_natural_mod_add_val_ref_val", "az_zmod_add"),
    ("demo_natural_mod_add_val_ref_ref", "az_zmod_add"),
    ("demo_natural_mod_add_ref_val_val", "az_zmod_add"),
    ("demo_natural_mod_add_ref_val_ref", "az_zmod_add"),
    ("demo_natural_mod_add_ref_ref_val", "az_zmod_add"),
    ("demo_natural_mod_add_ref_ref_ref", "az_zmod_add"),
    ("demo_natural_mod_sub", "az_zmod_sub"),
    ("demo_natural_mod_sub_val_val_ref", "az_zmod_sub"),
    ("demo_natural_mod_sub_val_ref_val", "az_zmod_sub"),
    ("demo_natural_mod_sub_val_ref_ref", "az_zmod_sub"),
    ("demo_natural_mod_sub_ref_val_val", "az_zmod_sub"),
    ("demo_natural_mod_sub_ref_val_ref", "az_zmod_sub"),
    ("demo_natural_mod_sub_ref_ref_val", "az_zmod_sub"),
    ("demo_natural_mod_sub_ref_ref_ref", "az_zmod_sub"),
    ("demo_natural_mod_mul", "az_zmod_mul"),
    ("demo_natural_mod_mul_val_val_ref", "az_zmod_mul"),
    ("demo_natural_mod_mul_val_ref_val", "az_zmod_mul"),
    ("demo_natural_mod_mul_val_ref_ref", "az_zmod_mul"),
    ("demo_natural_mod_mul_ref_val_val", "az_zmod_mul"),
    ("demo_natural_mod_mul_ref_val_ref", "az_zmod_mul"),
    ("demo_natural_mod_mul_ref_ref_val", "az_zmod_mul"),
    ("demo_natural_mod_mul_ref_ref_ref", "az_zmod_mul"),
    (
        "demo_natural_mod_mul_precomputed",
        "az_zmod_mul_precomputed",
    ),
    (
        "demo_natural_mod_mul_precomputed_val_val_ref",
        "az_zmod_mul_precomputed",
    ),
    (
        "demo_natural_mod_mul_precomputed_val_ref_val",
        "az_zmod_mul_precomputed",
    ),
    (
        "demo_natural_mod_mul_precomputed_val_ref_ref",
        "az_zmod_mul_precomputed",
    ),
    (
        "demo_natural_mod_mul_precomputed_ref_val_val",
        "az_zmod_mul_precomputed",
    ),
    (
        "demo_natural_mod_mul_precomputed_ref_val_ref",
        "az_zmod_mul_precomputed",
    ),
    (
        "demo_natural_mod_mul_precomputed_ref_ref_val",
        "az_zmod_mul_precomputed",
    ),
    (
        "demo_natural_mod_mul_precomputed_ref_ref_ref",
        "az_zmod_mul_precomputed",
    ),
    ("demo_natural_mod_square", "az_zmod_square"),
    ("demo_natural_mod_square_val_ref", "az_zmod_square"),
    ("demo_natural_mod_square_ref_val", "az_zmod_square"),
    ("demo_natural_mod_square_ref_ref", "az_zmod_square"),
    (
        "demo_natural_mod_square_precomputed",
        "az_zmod_square_precomputed",
    ),
    (
        "demo_natural_mod_square_precomputed_val_ref",
        "az_zmod_square_precomputed",
    ),
    (
        "demo_natural_mod_square_precomputed_ref_val",
        "az_zmod_square_precomputed",
    ),
    (
        "demo_natural_mod_square_precomputed_ref_ref",
        "az_zmod_square_precomputed",
    ),
    ("demo_natural_mod_neg", "az_zmod_neg"),
    ("demo_natural_mod_neg_val_ref", "az_zmod_neg"),
    ("demo_natural_mod_neg_ref_val", "az_zmod_neg"),
    ("demo_natural_mod_neg_ref_ref", "az_zmod_neg"),
    ("demo_natural_mod_pow", "az_zmod_pow"),
    ("demo_natural_mod_pow_val_val_ref", "az_zmod_pow"),
    ("demo_natural_mod_pow_val_ref_val", "az_zmod_pow"),
    ("demo_natural_mod_pow_val_ref_ref", "az_zmod_pow"),
    ("demo_natural_mod_pow_ref_val_val", "az_zmod_pow"),
    ("demo_natural_mod_pow_ref_val_ref", "az_zmod_pow"),
    ("demo_natural_mod_pow_ref_ref_val", "az_zmod_pow"),
    ("demo_natural_mod_pow_ref_ref_ref", "az_zmod_pow"),
    (
        "demo_natural_mod_pow_precomputed",
        "az_zmod_pow_precomputed",
    ),
    (
        "demo_natural_mod_pow_precomputed_val_val_ref",
        "az_zmod_pow_precomputed",
    ),
    (
        "demo_natural_mod_pow_precomputed_val_ref_val",
        "az_zmod_pow_precomputed",
    ),
    (
        "demo_natural_mod_pow_precomputed_val_ref_ref",
        "az_zmod_pow_precomputed",
    ),
    (
        "demo_natural_mod_pow_precomputed_ref_val_val",
        "az_zmod_pow_precomputed",
    ),
    (
        "demo_natural_mod_pow_precomputed_ref_val_ref",
        "az_zmod_pow_precomputed",
    ),
    (
        "demo_natural_mod_pow_precomputed_ref_ref_val",
        "az_zmod_pow_precomputed",
    ),
    (
        "demo_natural_mod_pow_precomputed_ref_ref_ref",
        "az_zmod_pow_precomputed",
    ),
    ("demo_natural_mod_inverse", "az_zmod_inverse"),
    ("demo_natural_mod_inverse_val_ref", "az_zmod_inverse"),
    ("demo_natural_mod_inverse_ref_val", "az_zmod_inverse"),
    ("demo_natural_mod_inverse_ref_ref", "az_zmod_inverse"),
    ("demo_natural_mod_shl_unsigned_u8", "az_zmod_shl"),
    ("demo_natural_mod_shl_unsigned_u64", "az_zmod_shl"),
    ("demo_natural_mod_shl_unsigned_val_ref_u64", "az_zmod_shl"),
    ("demo_natural_mod_shl_unsigned_ref_val_u64", "az_zmod_shl"),
    ("demo_natural_mod_shl_unsigned_ref_ref_u64", "az_zmod_shl"),
    ("demo_natural_mod_shl_signed_i8", "az_zmod_shl"),
    ("demo_natural_mod_shl_signed_i64", "az_zmod_shl"),
    ("demo_natural_mod_shl_signed_val_ref_i64", "az_zmod_shl"),
    ("demo_natural_mod_shl_signed_ref_val_i64", "az_zmod_shl"),
    ("demo_natural_mod_shl_signed_ref_ref_i64", "az_zmod_shl"),
    ("demo_natural_mod_shr_i8", "az_zmod_shr"),
    ("demo_natural_mod_shr_i64", "az_zmod_shr"),
    ("demo_natural_mod_shr_val_ref_i64", "az_zmod_shr"),
    ("demo_natural_mod_shr_ref_val_i64", "az_zmod_shr"),
    ("demo_natural_mod_shr_ref_ref_i64", "az_zmod_shr"),
    ("demo_natural_mod_div", "az_zmod_div"),
    ("demo_natural_mod_div_val_val_ref", "az_zmod_div"),
    ("demo_natural_mod_div_val_ref_val", "az_zmod_div"),
    ("demo_natural_mod_div_val_ref_ref", "az_zmod_div"),
    ("demo_natural_mod_div_ref_val_val", "az_zmod_div"),
    ("demo_natural_mod_div_ref_val_ref", "az_zmod_div"),
    ("demo_natural_mod_div_ref_ref_val", "az_zmod_div"),
    ("demo_natural_mod_sqrt", "az_zmod_sqrt"),
    ("demo_natural_mod_sqrt_ref_ref", "az_zmod_sqrt"),
    ("demo_natural_mod_div_ref_ref_ref", "az_zmod_div"),
    ("demo_natural_mod_is_reduced", "az_zmod_is_reduced"),
    ("demo_natural_eq_mod", "az_zmod_eq"),
    ("demo_natural_eq_mod_val_val_ref", "az_zmod_eq"),
    ("demo_natural_eq_mod_val_ref_val", "az_zmod_eq"),
    ("demo_natural_eq_mod_val_ref_ref", "az_zmod_eq"),
    ("demo_natural_eq_mod_ref_val_val", "az_zmod_eq"),
    ("demo_natural_eq_mod_ref_val_ref", "az_zmod_eq"),
    ("demo_natural_eq_mod_ref_ref_val", "az_zmod_eq"),
    ("demo_natural_eq_mod_ref_ref_ref", "az_zmod_eq"),
];

// The Rational demos (in malachite-q) checked against Azurite's `AzRat`, with the oracle mode that
// reads each one. The modes follow the rows of the "Malachite for Azurite Users: Rationals" mapping
// page; `rounding_from` is an Integer demo whose input is a Rational.
const AZURITE_RATIONAL_STAGES: &[(&str, &str)] = &[
    ("demo_rational_sum", "az_rat_sum"),
    ("demo_rational_ref_sum", "az_rat_sum"),
    ("demo_rational_product", "az_rat_product"),
    ("demo_rational_ref_product", "az_rat_product"),
    ("demo_rational_add", "az_rat_add"),
    ("demo_rational_add_val_ref", "az_rat_add"),
    ("demo_rational_add_ref_val", "az_rat_add"),
    ("demo_rational_add_ref_ref", "az_rat_add"),
    ("demo_rational_sub", "az_rat_sub"),
    ("demo_rational_sub_val_ref", "az_rat_sub"),
    ("demo_rational_sub_ref_val", "az_rat_sub"),
    ("demo_rational_sub_ref_ref", "az_rat_sub"),
    ("demo_rational_mul", "az_rat_mul"),
    ("demo_rational_mul_val_ref", "az_rat_mul"),
    ("demo_rational_mul_ref_val", "az_rat_mul"),
    ("demo_rational_mul_ref_ref", "az_rat_mul"),
    ("demo_rational_div", "az_rat_div"),
    ("demo_rational_div_val_ref", "az_rat_div"),
    ("demo_rational_div_ref_val", "az_rat_div"),
    ("demo_rational_div_ref_ref", "az_rat_div"),
    ("demo_rational_neg", "az_rat_neg"),
    ("demo_rational_neg_ref", "az_rat_neg"),
    ("demo_rational_abs", "az_rat_abs"),
    ("demo_rational_abs_ref", "az_rat_abs"),
    ("demo_rational_reciprocal", "az_rat_reciprocal"),
    ("demo_rational_reciprocal_ref", "az_rat_reciprocal"),
    ("demo_rational_pow_u64", "az_rat_pow"),
    ("demo_rational_pow_u64_ref", "az_rat_pow"),
    ("demo_rational_pow_i64", "az_rat_pow"),
    ("demo_rational_pow_i64_ref", "az_rat_pow"),
    ("demo_rational_shl_unsigned_u8", "az_rat_shl"),
    ("demo_rational_shl_unsigned_u64", "az_rat_shl"),
    ("demo_rational_shl_unsigned_ref_u64", "az_rat_shl"),
    ("demo_rational_shl_signed_i8", "az_rat_shl"),
    ("demo_rational_shl_signed_i64", "az_rat_shl"),
    ("demo_rational_shl_signed_ref_i64", "az_rat_shl"),
    ("demo_rational_shr_unsigned_u8", "az_rat_shr"),
    ("demo_rational_shr_unsigned_u64", "az_rat_shr"),
    ("demo_rational_shr_unsigned_ref_u64", "az_rat_shr"),
    ("demo_rational_shr_signed_i8", "az_rat_shr"),
    ("demo_rational_shr_signed_i64", "az_rat_shr"),
    ("demo_rational_shr_signed_ref_i64", "az_rat_shr"),
    ("demo_rational_floor", "az_rat_floor"),
    ("demo_rational_floor_ref", "az_rat_floor"),
    ("demo_rational_ceiling", "az_rat_ceiling"),
    ("demo_rational_ceiling_ref", "az_rat_ceiling"),
    (
        "demo_integer_rounding_from_rational",
        "az_rat_rounding_from",
    ),
    (
        "demo_integer_rounding_from_rational_ref",
        "az_rat_rounding_from",
    ),
    ("demo_rational_floor_log_base_2", "az_rat_floor_log_base_2"),
    (
        "demo_rational_floor_log_base_2_abs",
        "az_rat_floor_log_base_2",
    ),
    (
        "demo_rational_ceiling_log_base_2",
        "az_rat_ceiling_log_base_2",
    ),
    (
        "demo_rational_ceiling_log_base_2_abs",
        "az_rat_ceiling_log_base_2",
    ),
    (
        "demo_rational_checked_log_base_2",
        "az_rat_checked_log_base_2",
    ),
    ("demo_rational_floor_log_base_u64", "az_rat_floor_log_base"),
    (
        "demo_rational_ceiling_log_base_u64",
        "az_rat_ceiling_log_base",
    ),
    (
        "demo_rational_checked_log_base_u64",
        "az_rat_checked_log_base",
    ),
    ("demo_rational_floor_log_base", "az_rat_floor_log_base_rat"),
    (
        "demo_rational_ceiling_log_base",
        "az_rat_ceiling_log_base_rat",
    ),
    (
        "demo_rational_checked_log_base",
        "az_rat_checked_log_base_rat",
    ),
    (
        "demo_rational_floor_log_base_power_of_2",
        "az_rat_floor_log_base_power_of_2",
    ),
    (
        "demo_rational_ceiling_log_base_power_of_2",
        "az_rat_ceiling_log_base_power_of_2",
    ),
    (
        "demo_rational_checked_log_base_power_of_2",
        "az_rat_checked_log_base_power_of_2",
    ),
    ("demo_rational_cmp", "az_rat_cmp"),
    ("demo_rational_cmp_product", "az_rat_cmp_product"),
    ("demo_rational_cmp_product_neg", "az_rat_cmp_product"),
    ("demo_rational_cmp_products", "az_rat_cmp_products"),
    ("demo_rational_cmp_products_neg", "az_rat_cmp_products"),
    ("demo_rational_vector_dot_sign", "az_rat_dot_sign"),
    ("demo_rational_vector_dot_sign_ref_ref", "az_rat_dot_sign"),
    ("demo_rational_vector_add", "az_rat_vector_add"),
    ("demo_rational_vector_add_val_ref", "az_rat_vector_add"),
    ("demo_rational_vector_add_ref_val", "az_rat_vector_add"),
    ("demo_rational_vector_add_ref_ref", "az_rat_vector_add"),
    ("demo_rational_vector_add_assign", "az_rat_vector_add"),
    ("demo_rational_vector_add_assign_ref", "az_rat_vector_add"),
    ("demo_rational_vector_sub", "az_rat_vector_sub"),
    ("demo_rational_vector_sub_val_ref", "az_rat_vector_sub"),
    ("demo_rational_vector_sub_ref_val", "az_rat_vector_sub"),
    ("demo_rational_vector_sub_ref_ref", "az_rat_vector_sub"),
    ("demo_rational_vector_sub_assign", "az_rat_vector_sub"),
    ("demo_rational_vector_sub_assign_ref", "az_rat_vector_sub"),
    ("demo_rational_vector_neg", "az_rat_vector_neg"),
    ("demo_rational_vector_neg_ref", "az_rat_vector_neg"),
    ("demo_rational_vector_neg_assign", "az_rat_vector_neg"),
    (
        "demo_rational_vector_mul_scalar",
        "az_rat_vector_mul_scalar",
    ),
    (
        "demo_rational_vector_mul_scalar_ref",
        "az_rat_vector_mul_scalar",
    ),
    (
        "demo_rational_vector_scalar_mul_ref",
        "az_rat_vector_mul_scalar",
    ),
    (
        "demo_rational_vector_mul_scalar_assign",
        "az_rat_vector_mul_scalar",
    ),
    ("demo_rational_vector_dot", "az_rat_vector_dot"),
    ("demo_rational_vector_dot_val_ref", "az_rat_vector_dot"),
    ("demo_rational_vector_dot_ref_val", "az_rat_vector_dot"),
    ("demo_rational_vector_dot_ref_ref", "az_rat_vector_dot"),
    (
        "demo_rational_vector_abs_squared",
        "az_rat_vector_abs_squared",
    ),
    (
        "demo_rational_vector_abs_squared_ref",
        "az_rat_vector_abs_squared",
    ),
    ("demo_rational_vector_cross", "az_rat_vector_cross"),
    ("demo_rational_vector_cross_val_ref", "az_rat_vector_cross"),
    ("demo_rational_vector_cross_ref_val", "az_rat_vector_cross"),
    ("demo_rational_vector_cross_ref_ref", "az_rat_vector_cross"),
    ("demo_rational_vector_cross_assign", "az_rat_vector_cross"),
    (
        "demo_rational_vector_cross_assign_ref",
        "az_rat_vector_cross",
    ),
    ("demo_rational_vector_from_str", "az_rat_vector_from_str"),
    (
        "demo_rational_vector_from_str_targeted",
        "az_rat_vector_from_str",
    ),
    ("demo_rational_vector_index", "az_rat_vector_index"),
    ("demo_rational_vector_index_mut", "az_rat_vector_index_mut"),
    ("demo_rational_vector_to_string", "az_rat_vector_to_string"),
    (
        "demo_rational_vector_to_debug_string",
        "az_rat_vector_to_string",
    ),
    ("demo_rational_partial_cmp_natural", "az_rat_cmp_integer"),
    ("demo_rational_partial_cmp_integer", "az_rat_cmp_integer"),
    (
        "demo_rational_partial_cmp_unsigned_u8",
        "az_rat_cmp_unsigned",
    ),
    (
        "demo_rational_partial_cmp_unsigned_u64",
        "az_rat_cmp_unsigned",
    ),
    ("demo_rational_partial_cmp_signed_i8", "az_rat_cmp_signed"),
    ("demo_rational_partial_cmp_signed_i64", "az_rat_cmp_signed"),
    ("demo_rational_eq", "az_rat_eq"),
    ("demo_rational_partial_eq_natural", "az_rat_eq_integer"),
    ("demo_rational_partial_eq_integer", "az_rat_eq_integer"),
    ("demo_rational_sign", "az_rat_sign"),
    ("demo_rational_is_power_of_2", "az_rat_is_power_of_2"),
    ("demo_from_naturals", "az_rat_from_naturals"),
    ("demo_from_naturals_ref", "az_rat_from_naturals"),
    ("demo_from_integers", "az_rat_from_integers"),
    ("demo_from_integers_ref", "az_rat_from_integers"),
    (
        "demo_from_sign_and_naturals",
        "az_rat_from_sign_and_naturals",
    ),
    (
        "demo_from_sign_and_naturals_ref",
        "az_rat_from_sign_and_naturals",
    ),
    ("demo_rational_from_natural", "az_rat_from_integer"),
    ("demo_rational_from_natural_ref", "az_rat_from_integer"),
    ("demo_rational_from_integer", "az_rat_from_integer"),
    ("demo_rational_from_integer_ref", "az_rat_from_integer"),
    ("demo_rational_from_unsigned_u8", "az_rat_from_integer"),
    ("demo_rational_from_unsigned_u64", "az_rat_from_integer"),
    ("demo_rational_from_signed_i8", "az_rat_from_integer"),
    ("demo_rational_from_signed_i64", "az_rat_from_integer"),
    ("demo_rational_to_string", "az_rat_to_string"),
    ("demo_rational_to_debug_string", "az_rat_to_string"),
    ("demo_rational_from_str", "az_rat_from_str"),
    ("demo_rational_from_sci_string", "az_rat_from_sci_string"),
    (
        "demo_rational_from_sci_string_with_options",
        "az_rat_from_sci_string",
    ),
    ("demo_rational_to_sci", "az_rat_to_sci"),
    (
        "demo_rational_to_sci_with_options",
        "az_rat_to_sci_with_options",
    ),
    ("demo_rational_fmt_sci_valid", "az_rat_fmt_sci_valid"),
    (
        "demo_length_after_point_in_small_base",
        "az_rat_length_after_point",
    ),
    ("demo_exhaustive_rationals", "az_rat_exhaustive_indexed"),
    (
        "demo_exhaustive_positive_rationals",
        "az_rat_exhaustive_indexed",
    ),
    (
        "demo_exhaustive_negative_rationals",
        "az_rat_exhaustive_indexed",
    ),
    (
        "demo_exhaustive_non_negative_rationals",
        "az_rat_exhaustive_indexed",
    ),
    (
        "demo_exhaustive_nonzero_rationals",
        "az_rat_exhaustive_indexed",
    ),
];

// The Rational demos whose generators have no `special_random` mode.
const AZURITE_RATIONAL_STAGES_NO_SPECIAL: &[(&str, &str)] = &[
    (
        "demo_rational_vector_standard_basis_vector",
        "az_rat_vector_standard_basis_vector",
    ),
    ("demo_rational_vector_zero", "az_rat_vector_zero"),
    ("demo_rational_from_str_targeted", "az_rat_from_str"),
    (
        "demo_rational_from_sci_string_targeted",
        "az_rat_from_sci_string",
    ),
    (
        "demo_rational_from_sci_string_with_options_targeted",
        "az_rat_from_sci_string",
    ),
    ("demo_rational_bernoulli_number", "az_rat_bernoulli_number"),
    (
        "demo_bernoulli_numbers_prefix",
        "az_rat_bernoulli_numbers_prefix",
    ),
    (
        "demo_even_bernoulli_numbers_prefix",
        "az_rat_even_bernoulli_numbers_prefix",
    ),
];

// The Float demos (in malachite-float) checked against Azurite's `AzFloat`, with the oracle mode
// that reads each one. Only the `_debug` demos are listed, which print every value in the exact
// hexadecimal format with its precision; the `_extreme` ones exercise the exponent-range emulation
// in Azurite's `MalachiteFloat` module. The modes follow the rows of the "Malachite for Azurite
// Users: Floats" mapping page.
const AZURITE_FLOAT_STAGES: &[(&str, &str)] = &[
    ("demo_float_sum_debug", "az_float_sum"),
    ("demo_float_sum_extreme_debug", "az_float_sum"),
    ("demo_float_ref_sum_debug", "az_float_sum"),
    ("demo_float_sum_prec_debug", "az_float_sum"),
    ("demo_float_sum_round_debug", "az_float_sum"),
    ("demo_float_sum_round_extreme_debug", "az_float_sum"),
    ("demo_float_sum_prec_round_debug", "az_float_sum"),
    ("demo_float_sum_prec_round_extreme_debug", "az_float_sum"),
    ("demo_float_product_debug", "az_float_product"),
    ("demo_float_product_extreme_debug", "az_float_product"),
    ("demo_float_ref_product_debug", "az_float_product"),
    ("demo_float_product_prec_debug", "az_float_product"),
    ("demo_float_product_round_debug", "az_float_product"),
    ("demo_float_product_round_extreme_debug", "az_float_product"),
    ("demo_float_product_prec_round_debug", "az_float_product"),
    (
        "demo_float_product_prec_round_extreme_debug",
        "az_float_product",
    ),
    ("demo_float_add_debug", "az_float_add"),
    ("demo_float_add_assign_debug", "az_float_add"),
    ("demo_float_add_assign_ref_debug", "az_float_add"),
    ("demo_float_add_ref_ref_debug", "az_float_add"),
    ("demo_float_add_ref_val_debug", "az_float_add"),
    ("demo_float_add_val_ref_debug", "az_float_add"),
    ("demo_float_add_extreme_debug", "az_float_add"),
    ("demo_float_add_prec_debug", "az_float_add"),
    ("demo_float_add_prec_assign_debug", "az_float_add"),
    ("demo_float_add_prec_assign_ref_debug", "az_float_add"),
    ("demo_float_add_prec_ref_ref_debug", "az_float_add"),
    ("demo_float_add_prec_ref_val_debug", "az_float_add"),
    ("demo_float_add_prec_val_ref_debug", "az_float_add"),
    ("demo_float_add_prec_extreme_debug", "az_float_add"),
    ("demo_float_add_round_debug", "az_float_add"),
    ("demo_float_add_round_assign_debug", "az_float_add"),
    ("demo_float_add_round_assign_ref_debug", "az_float_add"),
    ("demo_float_add_round_ref_ref_debug", "az_float_add"),
    ("demo_float_add_round_ref_val_debug", "az_float_add"),
    ("demo_float_add_round_val_ref_debug", "az_float_add"),
    ("demo_float_add_round_extreme_debug", "az_float_add"),
    ("demo_float_add_prec_round_debug", "az_float_add"),
    ("demo_float_add_prec_round_assign_debug", "az_float_add"),
    ("demo_float_add_prec_round_assign_ref_debug", "az_float_add"),
    ("demo_float_add_prec_round_ref_ref_debug", "az_float_add"),
    ("demo_float_add_prec_round_ref_val_debug", "az_float_add"),
    ("demo_float_add_prec_round_val_ref_debug", "az_float_add"),
    ("demo_float_add_prec_round_extreme_debug", "az_float_add"),
    ("demo_float_sub_debug", "az_float_sub"),
    ("demo_float_sub_assign_debug", "az_float_sub"),
    ("demo_float_sub_assign_ref_debug", "az_float_sub"),
    ("demo_float_sub_ref_ref_debug", "az_float_sub"),
    ("demo_float_sub_ref_val_debug", "az_float_sub"),
    ("demo_float_sub_val_ref_debug", "az_float_sub"),
    ("demo_float_sub_extreme_debug", "az_float_sub"),
    ("demo_float_sub_prec_debug", "az_float_sub"),
    ("demo_float_sub_prec_assign_debug", "az_float_sub"),
    ("demo_float_sub_prec_assign_ref_debug", "az_float_sub"),
    ("demo_float_sub_prec_ref_ref_debug", "az_float_sub"),
    ("demo_float_sub_prec_ref_val_debug", "az_float_sub"),
    ("demo_float_sub_prec_val_ref_debug", "az_float_sub"),
    ("demo_float_sub_prec_extreme_debug", "az_float_sub"),
    ("demo_float_sub_round_debug", "az_float_sub"),
    ("demo_float_sub_round_assign_debug", "az_float_sub"),
    ("demo_float_sub_round_assign_ref_debug", "az_float_sub"),
    ("demo_float_sub_round_ref_ref_debug", "az_float_sub"),
    ("demo_float_sub_round_ref_val_debug", "az_float_sub"),
    ("demo_float_sub_round_val_ref_debug", "az_float_sub"),
    ("demo_float_sub_round_extreme_debug", "az_float_sub"),
    ("demo_float_sub_prec_round_debug", "az_float_sub"),
    ("demo_float_sub_prec_round_assign_debug", "az_float_sub"),
    ("demo_float_sub_prec_round_assign_ref_debug", "az_float_sub"),
    ("demo_float_sub_prec_round_ref_ref_debug", "az_float_sub"),
    ("demo_float_sub_prec_round_ref_val_debug", "az_float_sub"),
    ("demo_float_sub_prec_round_val_ref_debug", "az_float_sub"),
    ("demo_float_sub_prec_round_extreme_debug", "az_float_sub"),
    ("demo_float_add_rational_debug", "az_float_add_rational"),
    (
        "demo_float_add_rational_assign_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_assign_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_ref_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_ref_val_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_val_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_assign_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_assign_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_ref_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_ref_val_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_val_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_round_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_round_assign_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_round_assign_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_round_ref_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_round_ref_val_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_round_val_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_round_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_round_assign_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_round_assign_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_round_ref_ref_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_round_ref_val_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_round_val_ref_debug",
        "az_float_add_rational",
    ),
    ("demo_rational_add_float_debug", "az_float_add_rational"),
    ("demo_float_sub_rational_debug", "az_float_sub_rational"),
    (
        "demo_float_sub_rational_assign_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_assign_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_ref_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_ref_val_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_val_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_assign_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_assign_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_ref_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_ref_val_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_val_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_round_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_round_assign_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_round_assign_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_round_ref_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_round_ref_val_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_round_val_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_round_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_round_assign_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_round_assign_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_round_ref_ref_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_round_ref_val_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_round_val_ref_debug",
        "az_float_sub_rational",
    ),
    ("demo_rational_sub_float_debug", "az_float_sub_rational"),
    ("demo_float_mul_rational_debug", "az_float_mul_rational"),
    (
        "demo_float_mul_rational_assign_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_assign_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_ref_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_ref_val_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_val_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_extreme_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_assign_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_assign_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_ref_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_ref_val_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_val_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_extreme_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_round_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_round_assign_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_round_assign_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_round_ref_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_round_ref_val_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_round_val_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_round_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_round_assign_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_round_assign_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_round_ref_ref_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_round_ref_val_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_round_val_ref_debug",
        "az_float_mul_rational",
    ),
    ("demo_rational_mul_float_debug", "az_float_mul_rational"),
    (
        "demo_rational_mul_float_extreme_debug",
        "az_float_mul_rational",
    ),
    ("demo_float_div_rational_debug", "az_float_div_rational"),
    (
        "demo_float_div_rational_assign_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_assign_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_ref_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_ref_val_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_val_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_extreme_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_assign_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_assign_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_ref_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_ref_val_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_val_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_extreme_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_round_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_round_assign_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_round_assign_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_round_ref_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_round_ref_val_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_round_val_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_round_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_round_assign_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_round_assign_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_round_ref_ref_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_round_ref_val_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_round_val_ref_debug",
        "az_float_div_rational",
    ),
    ("demo_rational_div_float_debug", "az_float_div_rational"),
    (
        "demo_rational_div_float_extreme_debug",
        "az_float_div_rational",
    ),
    (
        "demo_rational_div_float_prec_debug",
        "az_float_div_rational",
    ),
    (
        "demo_rational_div_float_prec_extreme_debug",
        "az_float_div_rational",
    ),
    (
        "demo_rational_div_float_round_debug",
        "az_float_div_rational",
    ),
    (
        "demo_rational_div_float_prec_round_debug",
        "az_float_div_rational",
    ),
    ("demo_float_mul_debug", "az_float_mul"),
    ("demo_float_mul_assign_debug", "az_float_mul"),
    ("demo_float_mul_assign_ref_debug", "az_float_mul"),
    ("demo_float_mul_ref_ref_debug", "az_float_mul"),
    ("demo_float_mul_ref_val_debug", "az_float_mul"),
    ("demo_float_mul_val_ref_debug", "az_float_mul"),
    ("demo_float_mul_extreme_debug", "az_float_mul"),
    ("demo_float_mul_prec_debug", "az_float_mul"),
    ("demo_float_mul_prec_assign_debug", "az_float_mul"),
    ("demo_float_mul_prec_assign_ref_debug", "az_float_mul"),
    ("demo_float_mul_prec_ref_ref_debug", "az_float_mul"),
    ("demo_float_mul_prec_ref_val_debug", "az_float_mul"),
    ("demo_float_mul_prec_val_ref_debug", "az_float_mul"),
    ("demo_float_mul_prec_extreme_debug", "az_float_mul"),
    ("demo_float_mul_round_debug", "az_float_mul"),
    ("demo_float_mul_round_assign_debug", "az_float_mul"),
    ("demo_float_mul_round_assign_ref_debug", "az_float_mul"),
    ("demo_float_mul_round_ref_ref_debug", "az_float_mul"),
    ("demo_float_mul_round_ref_val_debug", "az_float_mul"),
    ("demo_float_mul_round_val_ref_debug", "az_float_mul"),
    ("demo_float_mul_round_extreme_debug", "az_float_mul"),
    ("demo_float_mul_prec_round_debug", "az_float_mul"),
    ("demo_float_mul_prec_round_assign_debug", "az_float_mul"),
    ("demo_float_mul_prec_round_assign_ref_debug", "az_float_mul"),
    ("demo_float_mul_prec_round_ref_ref_debug", "az_float_mul"),
    ("demo_float_mul_prec_round_ref_val_debug", "az_float_mul"),
    ("demo_float_mul_prec_round_val_ref_debug", "az_float_mul"),
    ("demo_float_mul_prec_round_extreme_debug", "az_float_mul"),
    ("demo_float_div_debug", "az_float_div"),
    ("demo_float_div_assign_debug", "az_float_div"),
    ("demo_float_div_assign_ref_debug", "az_float_div"),
    ("demo_float_div_ref_ref_debug", "az_float_div"),
    ("demo_float_div_ref_val_debug", "az_float_div"),
    ("demo_float_div_val_ref_debug", "az_float_div"),
    ("demo_float_div_extreme_debug", "az_float_div"),
    ("demo_float_div_prec_debug", "az_float_div"),
    ("demo_float_div_prec_assign_debug", "az_float_div"),
    ("demo_float_div_prec_assign_ref_debug", "az_float_div"),
    ("demo_float_div_prec_ref_ref_debug", "az_float_div"),
    ("demo_float_div_prec_ref_val_debug", "az_float_div"),
    ("demo_float_div_prec_val_ref_debug", "az_float_div"),
    ("demo_float_div_prec_extreme_debug", "az_float_div"),
    ("demo_float_div_round_debug", "az_float_div"),
    ("demo_float_div_round_assign_debug", "az_float_div"),
    ("demo_float_div_round_assign_ref_debug", "az_float_div"),
    ("demo_float_div_round_ref_ref_debug", "az_float_div"),
    ("demo_float_div_round_ref_val_debug", "az_float_div"),
    ("demo_float_div_round_val_ref_debug", "az_float_div"),
    ("demo_float_div_round_extreme_debug", "az_float_div"),
    ("demo_float_div_prec_round_debug", "az_float_div"),
    ("demo_float_div_prec_round_assign_debug", "az_float_div"),
    ("demo_float_div_prec_round_assign_ref_debug", "az_float_div"),
    ("demo_float_div_prec_round_ref_ref_debug", "az_float_div"),
    ("demo_float_div_prec_round_ref_val_debug", "az_float_div"),
    ("demo_float_div_prec_round_val_ref_debug", "az_float_div"),
    ("demo_float_div_prec_round_extreme_debug", "az_float_div"),
    ("demo_float_square_debug", "az_float_square"),
    ("demo_float_square_assign_debug", "az_float_square"),
    ("demo_float_square_ref_debug", "az_float_square"),
    ("demo_float_square_extreme_debug", "az_float_square"),
    ("demo_float_square_prec_debug", "az_float_square"),
    ("demo_float_square_prec_assign_debug", "az_float_square"),
    ("demo_float_square_prec_ref_debug", "az_float_square"),
    ("demo_float_square_prec_extreme_debug", "az_float_square"),
    ("demo_float_square_round_debug", "az_float_square"),
    ("demo_float_square_round_assign_debug", "az_float_square"),
    ("demo_float_square_round_ref_debug", "az_float_square"),
    ("demo_float_square_round_extreme_debug", "az_float_square"),
    ("demo_float_square_prec_round_debug", "az_float_square"),
    (
        "demo_float_square_prec_round_assign_debug",
        "az_float_square",
    ),
    ("demo_float_square_prec_round_ref_debug", "az_float_square"),
    (
        "demo_float_square_prec_round_extreme_debug",
        "az_float_square",
    ),
    ("demo_float_sqrt_debug", "az_float_sqrt"),
    ("demo_float_sqrt_extreme_debug", "az_float_sqrt"),
    ("demo_float_sqrt_prec_debug", "az_float_sqrt"),
    ("demo_float_sqrt_prec_extreme_debug", "az_float_sqrt"),
    ("demo_float_sqrt_round_debug", "az_float_sqrt"),
    ("demo_float_sqrt_round_extreme_debug", "az_float_sqrt"),
    ("demo_float_sqrt_prec_round_debug", "az_float_sqrt"),
    ("demo_float_sqrt_prec_round_extreme_debug", "az_float_sqrt"),
    (
        "demo_float_sqrt_prec_round_assign_debug",
        "az_float_sqrt_all",
    ),
    ("demo_float_sqrt_prec_round_ref_debug", "az_float_sqrt_all"),
    ("demo_float_sqrt_round_assign_debug", "az_float_sqrt_all"),
    ("demo_float_sqrt_round_ref_debug", "az_float_sqrt_all"),
    ("demo_float_sqrt_prec_assign_debug", "az_float_sqrt_all"),
    ("demo_float_sqrt_prec_ref_debug", "az_float_sqrt_all"),
    ("demo_float_sqrt_assign_debug", "az_float_sqrt_all"),
    ("demo_float_sqrt_ref_debug", "az_float_sqrt_all"),
    (
        "demo_float_reciprocal_sqrt_debug",
        "az_float_reciprocal_sqrt",
    ),
    (
        "demo_float_reciprocal_sqrt_extreme_debug",
        "az_float_reciprocal_sqrt",
    ),
    (
        "demo_float_reciprocal_sqrt_prec_debug",
        "az_float_reciprocal_sqrt",
    ),
    (
        "demo_float_reciprocal_sqrt_prec_extreme_debug",
        "az_float_reciprocal_sqrt",
    ),
    (
        "demo_float_reciprocal_sqrt_round_debug",
        "az_float_reciprocal_sqrt",
    ),
    (
        "demo_float_reciprocal_sqrt_round_extreme_debug",
        "az_float_reciprocal_sqrt",
    ),
    (
        "demo_float_reciprocal_sqrt_prec_round_debug",
        "az_float_reciprocal_sqrt",
    ),
    (
        "demo_float_reciprocal_sqrt_prec_round_extreme_debug",
        "az_float_reciprocal_sqrt",
    ),
    (
        "demo_float_reciprocal_sqrt_prec_round_assign_debug",
        "az_float_reciprocal_sqrt_all",
    ),
    (
        "demo_float_reciprocal_sqrt_prec_round_ref_debug",
        "az_float_reciprocal_sqrt_all",
    ),
    (
        "demo_float_reciprocal_sqrt_round_assign_debug",
        "az_float_reciprocal_sqrt_all",
    ),
    (
        "demo_float_reciprocal_sqrt_round_ref_debug",
        "az_float_reciprocal_sqrt_all",
    ),
    (
        "demo_float_reciprocal_sqrt_prec_assign_debug",
        "az_float_reciprocal_sqrt_all",
    ),
    (
        "demo_float_reciprocal_sqrt_prec_ref_debug",
        "az_float_reciprocal_sqrt_all",
    ),
    (
        "demo_float_reciprocal_sqrt_assign_debug",
        "az_float_reciprocal_sqrt_all",
    ),
    (
        "demo_float_reciprocal_sqrt_ref_debug",
        "az_float_reciprocal_sqrt_all",
    ),
    (
        "demo_float_sqrt_rational_prec_debug",
        "az_float_sqrt_rational",
    ),
    (
        "demo_float_sqrt_rational_prec_ref_debug",
        "az_float_sqrt_rational",
    ),
    (
        "demo_float_sqrt_rational_prec_round_debug",
        "az_float_sqrt_rational",
    ),
    (
        "demo_float_sqrt_rational_prec_round_ref_debug",
        "az_float_sqrt_rational",
    ),
    (
        "demo_float_sqrt_unsigned_prec_debug",
        "az_float_sqrt_unsigned",
    ),
    (
        "demo_float_sqrt_unsigned_prec_round_debug",
        "az_float_sqrt_unsigned",
    ),
    (
        "demo_float_reciprocal_sqrt_rational_prec_debug",
        "az_float_reciprocal_sqrt_rational",
    ),
    (
        "demo_float_reciprocal_sqrt_rational_prec_ref_debug",
        "az_float_reciprocal_sqrt_rational",
    ),
    (
        "demo_float_reciprocal_sqrt_rational_prec_round_debug",
        "az_float_reciprocal_sqrt_rational",
    ),
    (
        "demo_float_reciprocal_sqrt_rational_prec_round_ref_debug",
        "az_float_reciprocal_sqrt_rational",
    ),
    ("demo_float_agm_debug", "az_float_agm"),
    ("demo_float_agm_extreme_debug", "az_float_agm"),
    ("demo_float_agm_val_ref_debug", "az_float_agm"),
    ("demo_float_agm_ref_val_debug", "az_float_agm"),
    ("demo_float_agm_ref_ref_debug", "az_float_agm"),
    ("demo_float_agm_assign_debug", "az_float_agm"),
    ("demo_float_agm_assign_ref_debug", "az_float_agm"),
    ("demo_float_agm_prec_debug", "az_float_agm"),
    ("demo_float_agm_prec_extreme_debug", "az_float_agm"),
    ("demo_float_agm_prec_val_ref_debug", "az_float_agm"),
    ("demo_float_agm_prec_ref_val_debug", "az_float_agm"),
    ("demo_float_agm_prec_ref_ref_debug", "az_float_agm"),
    ("demo_float_agm_prec_assign_debug", "az_float_agm"),
    ("demo_float_agm_prec_assign_ref_debug", "az_float_agm"),
    ("demo_float_agm_round_debug", "az_float_agm"),
    ("demo_float_agm_round_extreme_debug", "az_float_agm"),
    ("demo_float_agm_round_val_ref_debug", "az_float_agm"),
    ("demo_float_agm_round_ref_val_debug", "az_float_agm"),
    ("demo_float_agm_round_ref_ref_debug", "az_float_agm"),
    ("demo_float_agm_round_assign_debug", "az_float_agm"),
    ("demo_float_agm_round_assign_ref_debug", "az_float_agm"),
    ("demo_float_agm_prec_round_debug", "az_float_agm"),
    ("demo_float_agm_prec_round_extreme_debug", "az_float_agm"),
    ("demo_float_agm_prec_round_val_ref_debug", "az_float_agm"),
    ("demo_float_agm_prec_round_ref_val_debug", "az_float_agm"),
    ("demo_float_agm_prec_round_ref_ref_debug", "az_float_agm"),
    ("demo_float_agm_prec_round_assign_debug", "az_float_agm"),
    ("demo_float_agm_prec_round_assign_ref_debug", "az_float_agm"),
    ("demo_agm_rational_prec_debug", "az_float_agm_rational"),
    (
        "demo_agm_rational_prec_val_ref_debug",
        "az_float_agm_rational",
    ),
    (
        "demo_agm_rational_prec_ref_val_debug",
        "az_float_agm_rational",
    ),
    (
        "demo_agm_rational_prec_ref_ref_debug",
        "az_float_agm_rational",
    ),
    (
        "demo_agm_rational_prec_round_debug",
        "az_float_agm_rational",
    ),
    (
        "demo_agm_rational_prec_round_val_ref_debug",
        "az_float_agm_rational",
    ),
    (
        "demo_agm_rational_prec_round_ref_val_debug",
        "az_float_agm_rational",
    ),
    (
        "demo_agm_rational_prec_round_ref_ref_debug",
        "az_float_agm_rational",
    ),
    (
        "demo_float_agm_float_rational_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_extreme_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_val_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_ref_val_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_ref_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_assign_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_assign_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_extreme_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_val_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_ref_val_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_ref_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_assign_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_assign_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_round_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_round_val_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_round_ref_val_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_round_ref_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_round_assign_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_round_assign_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_round_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_round_extreme_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_round_val_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_round_ref_val_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_round_ref_ref_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_round_assign_debug",
        "az_float_agm_float_rational",
    ),
    (
        "demo_float_agm_float_rational_prec_round_assign_ref_debug",
        "az_float_agm_float_rational",
    ),
    ("demo_float_hypot_debug", "az_float_hypot"),
    ("demo_float_hypot_val_ref_debug", "az_float_hypot"),
    ("demo_float_hypot_ref_val_debug", "az_float_hypot"),
    ("demo_float_hypot_extreme_debug", "az_float_hypot"),
    ("demo_float_hypot_ref_ref_debug", "az_float_hypot"),
    ("demo_float_hypot_assign_debug", "az_float_hypot"),
    ("demo_float_hypot_assign_ref_debug", "az_float_hypot"),
    ("demo_float_hypot_prec_debug", "az_float_hypot"),
    ("demo_float_hypot_prec_extreme_debug", "az_float_hypot"),
    ("demo_float_hypot_prec_val_ref_debug", "az_float_hypot"),
    ("demo_float_hypot_prec_ref_val_debug", "az_float_hypot"),
    ("demo_float_hypot_prec_assign_debug", "az_float_hypot"),
    ("demo_float_hypot_prec_assign_ref_debug", "az_float_hypot"),
    ("demo_float_hypot_prec_ref_ref_debug", "az_float_hypot"),
    ("demo_float_hypot_round_debug", "az_float_hypot"),
    ("demo_float_hypot_round_val_ref_debug", "az_float_hypot"),
    ("demo_float_hypot_round_ref_val_debug", "az_float_hypot"),
    ("demo_float_hypot_round_assign_debug", "az_float_hypot"),
    ("demo_float_hypot_round_assign_ref_debug", "az_float_hypot"),
    ("demo_float_hypot_round_extreme_debug", "az_float_hypot"),
    ("demo_float_hypot_prec_round_debug", "az_float_hypot"),
    (
        "demo_float_hypot_prec_round_extreme_debug",
        "az_float_hypot",
    ),
    (
        "demo_float_hypot_prec_round_val_ref_debug",
        "az_float_hypot",
    ),
    (
        "demo_float_hypot_prec_round_ref_val_debug",
        "az_float_hypot",
    ),
    ("demo_float_hypot_prec_round_assign_debug", "az_float_hypot"),
    (
        "demo_float_hypot_prec_round_assign_ref_debug",
        "az_float_hypot",
    ),
    (
        "demo_float_hypot_prec_round_ref_ref_debug",
        "az_float_hypot",
    ),
    (
        "demo_float_hypot_rational_prec_round_debug",
        "az_float_hypot_rational",
    ),
    (
        "demo_float_hypot_rational_prec_round_val_ref_debug",
        "az_float_hypot_rational",
    ),
    (
        "demo_float_hypot_rational_prec_round_ref_val_debug",
        "az_float_hypot_rational",
    ),
    (
        "demo_float_hypot_rational_prec_round_ref_ref_debug",
        "az_float_hypot_rational",
    ),
    (
        "demo_float_hypot_rational_prec_debug",
        "az_float_hypot_rational",
    ),
    (
        "demo_float_hypot_rational_prec_val_ref_debug",
        "az_float_hypot_rational",
    ),
    (
        "demo_float_hypot_rational_prec_ref_val_debug",
        "az_float_hypot_rational",
    ),
    (
        "demo_float_hypot_rational_prec_ref_ref_debug",
        "az_float_hypot_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_round_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_round_extreme_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_round_val_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_round_ref_val_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_round_ref_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_round_assign_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_round_assign_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_extreme_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_val_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_ref_val_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_ref_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_assign_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_prec_assign_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_round_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_round_val_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_round_ref_val_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_round_ref_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_round_assign_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_round_assign_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_extreme_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_val_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_ref_val_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_ref_ref_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_assign_debug",
        "az_float_hypot_float_rational",
    ),
    (
        "demo_float_hypot_float_rational_assign_ref_debug",
        "az_float_hypot_float_rational",
    ),
    ("demo_float_compound_prec_round_debug", "az_float_compound"),
    ("demo_float_compound_prec_debug", "az_float_compound"),
    ("demo_float_compound_round_debug", "az_float_compound"),
    ("demo_float_compound_debug", "az_float_compound"),
    (
        "demo_float_compound_rational_prec_round_debug",
        "az_float_compound_rational",
    ),
    (
        "demo_float_compound_rational_prec_round_ref_debug",
        "az_float_compound_rational",
    ),
    (
        "demo_float_compound_rational_prec_debug",
        "az_float_compound_rational",
    ),
    (
        "demo_float_compound_rational_prec_ref_debug",
        "az_float_compound_rational",
    ),
    ("demo_float_ln_debug", "az_float_ln"),
    ("demo_float_ln_extreme_debug", "az_float_ln"),
    ("demo_float_ln_ref_debug", "az_float_ln"),
    ("demo_float_ln_assign_debug", "az_float_ln"),
    ("demo_float_ln_prec_debug", "az_float_ln"),
    ("demo_float_ln_prec_extreme_debug", "az_float_ln"),
    ("demo_float_ln_prec_ref_debug", "az_float_ln"),
    ("demo_float_ln_prec_assign_debug", "az_float_ln"),
    ("demo_float_ln_round_debug", "az_float_ln"),
    ("demo_float_ln_round_extreme_debug", "az_float_ln"),
    ("demo_float_ln_round_ref_debug", "az_float_ln"),
    ("demo_float_ln_round_assign_debug", "az_float_ln"),
    ("demo_float_ln_prec_round_debug", "az_float_ln"),
    ("demo_float_ln_prec_round_extreme_debug", "az_float_ln"),
    ("demo_float_ln_prec_round_ref_debug", "az_float_ln"),
    ("demo_float_ln_prec_round_assign_debug", "az_float_ln"),
    ("demo_float_ln_rational_prec_debug", "az_float_ln_rational"),
    (
        "demo_float_ln_rational_prec_ref_debug",
        "az_float_ln_rational",
    ),
    (
        "demo_float_ln_rational_prec_round_debug",
        "az_float_ln_rational",
    ),
    (
        "demo_float_ln_rational_prec_round_ref_debug",
        "az_float_ln_rational",
    ),
    (
        "demo_float_ln_unsigned_prec_round_debug",
        "az_float_ln_rational",
    ),
    ("demo_float_ln_unsigned_prec_debug", "az_float_ln_rational"),
    (
        "demo_float_gudermannian_assign_debug",
        "az_float_gudermannian",
    ),
    ("demo_float_gudermannian_debug", "az_float_gudermannian"),
    (
        "demo_float_gudermannian_extreme_debug",
        "az_float_gudermannian",
    ),
    (
        "demo_float_gudermannian_prec_debug",
        "az_float_gudermannian",
    ),
    (
        "demo_float_gudermannian_prec_round_debug",
        "az_float_gudermannian",
    ),
    (
        "demo_float_gudermannian_rational_prec_debug",
        "az_float_gudermannian_rational",
    ),
    (
        "demo_float_gudermannian_rational_prec_ref_debug",
        "az_float_gudermannian_rational",
    ),
    (
        "demo_float_gudermannian_rational_prec_round_debug",
        "az_float_gudermannian_rational",
    ),
    (
        "demo_float_gudermannian_rational_prec_round_ref_debug",
        "az_float_gudermannian_rational",
    ),
    ("demo_float_gudermannian_ref_debug", "az_float_gudermannian"),
    (
        "demo_float_gudermannian_round_debug",
        "az_float_gudermannian",
    ),
    (
        "demo_float_inverse_gudermannian_assign_debug",
        "az_float_inverse_gudermannian",
    ),
    (
        "demo_float_inverse_gudermannian_debug",
        "az_float_inverse_gudermannian",
    ),
    (
        "demo_float_inverse_gudermannian_extreme_debug",
        "az_float_inverse_gudermannian",
    ),
    (
        "demo_float_inverse_gudermannian_prec_debug",
        "az_float_inverse_gudermannian",
    ),
    (
        "demo_float_inverse_gudermannian_prec_round_debug",
        "az_float_inverse_gudermannian",
    ),
    (
        "demo_float_inverse_gudermannian_rational_prec_debug",
        "az_float_inverse_gudermannian_rational",
    ),
    (
        "demo_float_inverse_gudermannian_rational_prec_ref_debug",
        "az_float_inverse_gudermannian_rational",
    ),
    (
        "demo_float_inverse_gudermannian_rational_prec_round_debug",
        "az_float_inverse_gudermannian_rational",
    ),
    (
        "demo_float_inverse_gudermannian_rational_prec_round_ref_debug",
        "az_float_inverse_gudermannian_rational",
    ),
    (
        "demo_float_inverse_gudermannian_ref_debug",
        "az_float_inverse_gudermannian",
    ),
    (
        "demo_float_inverse_gudermannian_round_debug",
        "az_float_inverse_gudermannian",
    ),
    ("demo_float_gamma_assign_debug", "az_float_gamma"),
    ("demo_float_gamma_debug", "az_float_gamma"),
    ("demo_float_gamma_prec_debug", "az_float_gamma"),
    ("demo_float_gamma_prec_round_debug", "az_float_gamma"),
    (
        "demo_float_gamma_rational_prec_debug",
        "az_float_gamma_rational",
    ),
    (
        "demo_float_gamma_rational_prec_ref_debug",
        "az_float_gamma_rational",
    ),
    (
        "demo_float_gamma_rational_prec_round_debug",
        "az_float_gamma_rational",
    ),
    (
        "demo_float_gamma_rational_prec_round_ref_debug",
        "az_float_gamma_rational",
    ),
    ("demo_float_gamma_ref_debug", "az_float_gamma"),
    ("demo_float_gamma_round_debug", "az_float_gamma"),
    (
        "demo_float_reciprocal_gamma_assign_debug",
        "az_float_reciprocal_gamma",
    ),
    (
        "demo_float_reciprocal_gamma_debug",
        "az_float_reciprocal_gamma",
    ),
    (
        "demo_float_reciprocal_gamma_prec_debug",
        "az_float_reciprocal_gamma",
    ),
    (
        "demo_float_reciprocal_gamma_prec_round_debug",
        "az_float_reciprocal_gamma",
    ),
    (
        "demo_float_reciprocal_gamma_rational_prec_debug",
        "az_float_reciprocal_gamma_rational",
    ),
    (
        "demo_float_reciprocal_gamma_rational_prec_ref_debug",
        "az_float_reciprocal_gamma_rational",
    ),
    (
        "demo_float_reciprocal_gamma_rational_prec_round_debug",
        "az_float_reciprocal_gamma_rational",
    ),
    (
        "demo_float_reciprocal_gamma_rational_prec_round_ref_debug",
        "az_float_reciprocal_gamma_rational",
    ),
    (
        "demo_float_reciprocal_gamma_ref_debug",
        "az_float_reciprocal_gamma",
    ),
    (
        "demo_float_reciprocal_gamma_round_debug",
        "az_float_reciprocal_gamma",
    ),
    (
        "demo_float_ln_abs_gamma_assign_debug",
        "az_float_ln_abs_gamma",
    ),
    ("demo_float_ln_abs_gamma_debug", "az_float_ln_abs_gamma"),
    (
        "demo_float_ln_abs_gamma_extreme_debug",
        "az_float_ln_abs_gamma",
    ),
    (
        "demo_float_ln_abs_gamma_prec_debug",
        "az_float_ln_abs_gamma",
    ),
    (
        "demo_float_ln_abs_gamma_prec_round_debug",
        "az_float_ln_abs_gamma",
    ),
    (
        "demo_float_ln_abs_gamma_rational_prec_debug",
        "az_float_ln_abs_gamma_rational",
    ),
    (
        "demo_float_ln_abs_gamma_rational_prec_ref_debug",
        "az_float_ln_abs_gamma_rational",
    ),
    (
        "demo_float_ln_abs_gamma_rational_prec_round_debug",
        "az_float_ln_abs_gamma_rational",
    ),
    (
        "demo_float_ln_abs_gamma_rational_prec_round_ref_debug",
        "az_float_ln_abs_gamma_rational",
    ),
    ("demo_float_ln_abs_gamma_ref_debug", "az_float_ln_abs_gamma"),
    (
        "demo_float_ln_abs_gamma_round_debug",
        "az_float_ln_abs_gamma",
    ),
    ("demo_float_ln_gamma_assign_debug", "az_float_ln_gamma"),
    ("demo_float_ln_gamma_debug", "az_float_ln_gamma"),
    ("demo_float_ln_gamma_extreme_debug", "az_float_ln_gamma"),
    ("demo_float_ln_gamma_prec_debug", "az_float_ln_gamma"),
    ("demo_float_ln_gamma_prec_round_debug", "az_float_ln_gamma"),
    (
        "demo_float_ln_gamma_rational_prec_debug",
        "az_float_ln_gamma_rational",
    ),
    (
        "demo_float_ln_gamma_rational_prec_ref_debug",
        "az_float_ln_gamma_rational",
    ),
    (
        "demo_float_ln_gamma_rational_prec_round_debug",
        "az_float_ln_gamma_rational",
    ),
    (
        "demo_float_ln_gamma_rational_prec_round_ref_debug",
        "az_float_ln_gamma_rational",
    ),
    ("demo_float_ln_gamma_ref_debug", "az_float_ln_gamma"),
    ("demo_float_ln_gamma_round_debug", "az_float_ln_gamma"),
    ("demo_float_lambert_w0_assign_debug", "az_float_lambert_w0"),
    ("demo_float_lambert_w0_debug", "az_float_lambert_w0"),
    ("demo_float_lambert_w0_extreme_debug", "az_float_lambert_w0"),
    ("demo_float_lambert_w0_prec_debug", "az_float_lambert_w0"),
    (
        "demo_float_lambert_w0_prec_round_debug",
        "az_float_lambert_w0",
    ),
    (
        "demo_float_lambert_w0_rational_prec_debug",
        "az_float_lambert_w0_rational",
    ),
    (
        "demo_float_lambert_w0_rational_prec_ref_debug",
        "az_float_lambert_w0_rational",
    ),
    (
        "demo_float_lambert_w0_rational_prec_round_debug",
        "az_float_lambert_w0_rational",
    ),
    (
        "demo_float_lambert_w0_rational_prec_round_ref_debug",
        "az_float_lambert_w0_rational",
    ),
    ("demo_float_lambert_w0_ref_debug", "az_float_lambert_w0"),
    ("demo_float_lambert_w0_round_debug", "az_float_lambert_w0"),
    (
        "demo_float_lambert_w_minus_1_assign_debug",
        "az_float_lambert_w_minus_1",
    ),
    (
        "demo_float_lambert_w_minus_1_debug",
        "az_float_lambert_w_minus_1",
    ),
    (
        "demo_float_lambert_w_minus_1_extreme_debug",
        "az_float_lambert_w_minus_1",
    ),
    (
        "demo_float_lambert_w_minus_1_prec_debug",
        "az_float_lambert_w_minus_1",
    ),
    (
        "demo_float_lambert_w_minus_1_prec_round_debug",
        "az_float_lambert_w_minus_1",
    ),
    (
        "demo_float_lambert_w_minus_1_rational_prec_debug",
        "az_float_lambert_w_minus_1_rational",
    ),
    (
        "demo_float_lambert_w_minus_1_rational_prec_ref_debug",
        "az_float_lambert_w_minus_1_rational",
    ),
    (
        "demo_float_lambert_w_minus_1_rational_prec_round_debug",
        "az_float_lambert_w_minus_1_rational",
    ),
    (
        "demo_float_lambert_w_minus_1_rational_prec_round_ref_debug",
        "az_float_lambert_w_minus_1_rational",
    ),
    (
        "demo_float_lambert_w_minus_1_ref_debug",
        "az_float_lambert_w_minus_1",
    ),
    (
        "demo_float_lambert_w_minus_1_round_debug",
        "az_float_lambert_w_minus_1",
    ),
    ("demo_float_ln_1_plus_x_debug", "az_float_ln_1_plus_x"),
    ("demo_float_ln_1_plus_x_ref_debug", "az_float_ln_1_plus_x"),
    (
        "demo_float_ln_1_plus_x_assign_debug",
        "az_float_ln_1_plus_x",
    ),
    ("demo_float_ln_1_plus_x_prec_debug", "az_float_ln_1_plus_x"),
    (
        "demo_float_ln_1_plus_x_prec_ref_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_prec_assign_debug",
        "az_float_ln_1_plus_x",
    ),
    ("demo_float_ln_1_plus_x_round_debug", "az_float_ln_1_plus_x"),
    (
        "demo_float_ln_1_plus_x_round_ref_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_round_assign_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_prec_round_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_prec_round_ref_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_prec_round_assign_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_extreme_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_prec_extreme_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_round_extreme_debug",
        "az_float_ln_1_plus_x",
    ),
    (
        "demo_float_ln_1_plus_x_prec_round_extreme_debug",
        "az_float_ln_1_plus_x",
    ),
    ("demo_float_log_base_2_debug", "az_float_log_base_2"),
    ("demo_float_log_base_2_extreme_debug", "az_float_log_base_2"),
    ("demo_float_log_base_2_ref_debug", "az_float_log_base_2"),
    ("demo_float_log_base_2_assign_debug", "az_float_log_base_2"),
    ("demo_float_log_base_2_prec_debug", "az_float_log_base_2"),
    (
        "demo_float_log_base_2_prec_extreme_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_prec_ref_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_prec_assign_debug",
        "az_float_log_base_2",
    ),
    ("demo_float_log_base_2_round_debug", "az_float_log_base_2"),
    (
        "demo_float_log_base_2_round_extreme_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_round_ref_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_round_assign_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_prec_round_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_prec_round_extreme_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_prec_round_ref_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_prec_round_assign_debug",
        "az_float_log_base_2",
    ),
    (
        "demo_float_log_base_2_rational_prec_debug",
        "az_float_log_base_2_rational",
    ),
    (
        "demo_float_log_base_2_rational_prec_ref_debug",
        "az_float_log_base_2_rational",
    ),
    (
        "demo_float_log_base_2_rational_prec_round_debug",
        "az_float_log_base_2_rational",
    ),
    (
        "demo_float_log_base_2_rational_prec_round_ref_debug",
        "az_float_log_base_2_rational",
    ),
    (
        "demo_float_log_base_2_1_plus_x_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_ref_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_assign_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_prec_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_prec_ref_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_prec_assign_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_round_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_round_ref_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_round_assign_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_prec_round_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_prec_round_ref_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_prec_round_assign_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_extreme_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_ref_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_assign_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_prec_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_prec_ref_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_prec_assign_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_round_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_round_extreme_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_round_ref_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_round_assign_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_prec_round_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_prec_round_extreme_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_prec_round_ref_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_prec_round_assign_debug",
        "az_float_log_base_power_of_2",
    ),
    (
        "demo_float_log_base_power_of_2_rational_prec_debug",
        "az_float_log_base_power_of_2_rational",
    ),
    (
        "demo_float_log_base_power_of_2_rational_prec_ref_debug",
        "az_float_log_base_power_of_2_rational",
    ),
    (
        "demo_float_log_base_power_of_2_rational_prec_round_debug",
        "az_float_log_base_power_of_2_rational",
    ),
    (
        "demo_float_log_base_power_of_2_rational_prec_round_ref_debug",
        "az_float_log_base_power_of_2_rational",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_extreme_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_ref_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_assign_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_prec_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_prec_ref_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_prec_assign_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_round_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_round_extreme_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_round_ref_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_round_assign_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_prec_round_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_prec_round_extreme_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_prec_round_ref_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_float_log_base_power_of_2_1_plus_x_prec_round_assign_debug",
        "az_float_log_base_power_of_2_1_plus_x",
    ),
    ("demo_float_log_base_debug", "az_float_log_base"),
    ("demo_float_log_base_extreme_debug", "az_float_log_base"),
    ("demo_float_log_base_ref_debug", "az_float_log_base"),
    ("demo_float_log_base_assign_debug", "az_float_log_base"),
    ("demo_float_log_base_prec_debug", "az_float_log_base"),
    ("demo_float_log_base_prec_ref_debug", "az_float_log_base"),
    ("demo_float_log_base_prec_assign_debug", "az_float_log_base"),
    ("demo_float_log_base_round_debug", "az_float_log_base"),
    (
        "demo_float_log_base_round_extreme_debug",
        "az_float_log_base",
    ),
    ("demo_float_log_base_round_ref_debug", "az_float_log_base"),
    (
        "demo_float_log_base_round_assign_debug",
        "az_float_log_base",
    ),
    ("demo_float_log_base_prec_round_debug", "az_float_log_base"),
    (
        "demo_float_log_base_prec_round_extreme_debug",
        "az_float_log_base",
    ),
    (
        "demo_float_log_base_prec_round_ref_debug",
        "az_float_log_base",
    ),
    (
        "demo_float_log_base_prec_round_assign_debug",
        "az_float_log_base",
    ),
    (
        "demo_float_log_base_rational_prec_debug",
        "az_float_log_base_rational",
    ),
    (
        "demo_float_log_base_rational_prec_ref_debug",
        "az_float_log_base_rational",
    ),
    (
        "demo_float_log_base_rational_prec_round_debug",
        "az_float_log_base_rational",
    ),
    (
        "demo_float_log_base_rational_prec_round_ref_debug",
        "az_float_log_base_rational",
    ),
    (
        "demo_float_log_base_1_plus_x_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_extreme_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_ref_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_assign_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_prec_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_prec_ref_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_prec_assign_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_round_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_round_extreme_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_round_ref_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_round_assign_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_prec_round_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_prec_round_extreme_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_prec_round_ref_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_1_plus_x_prec_round_assign_debug",
        "az_float_log_base_1_plus_x",
    ),
    (
        "demo_float_log_base_float_base_debug",
        "az_float_log_base_float_base",
    ),
    (
        "demo_float_log_base_float_base_prec_debug",
        "az_float_log_base_float_base",
    ),
    (
        "demo_float_log_base_float_base_round_debug",
        "az_float_log_base_float_base",
    ),
    (
        "demo_float_log_base_float_base_prec_round_debug",
        "az_float_log_base_float_base",
    ),
    (
        "demo_float_log_base_float_base_1_plus_x_debug",
        "az_float_log_base_float_base_1_plus_x",
    ),
    (
        "demo_float_log_base_float_base_1_plus_x_prec_debug",
        "az_float_log_base_float_base_1_plus_x",
    ),
    (
        "demo_float_log_base_float_base_1_plus_x_round_debug",
        "az_float_log_base_float_base_1_plus_x",
    ),
    (
        "demo_float_log_base_float_base_1_plus_x_prec_round_debug",
        "az_float_log_base_float_base_1_plus_x",
    ),
    (
        "demo_float_log_base_rational_float_base_prec_debug",
        "az_float_log_base_rational_float_base",
    ),
    (
        "demo_float_log_base_rational_float_base_prec_round_debug",
        "az_float_log_base_rational_float_base",
    ),
    (
        "demo_float_log_base_rational_base_debug",
        "az_float_log_base_rational_base",
    ),
    (
        "demo_float_log_base_rational_base_prec_debug",
        "az_float_log_base_rational_base",
    ),
    (
        "demo_float_log_base_rational_base_round_debug",
        "az_float_log_base_rational_base",
    ),
    (
        "demo_float_log_base_rational_base_prec_round_debug",
        "az_float_log_base_rational_base",
    ),
    (
        "demo_float_log_base_rational_base_1_plus_x_debug",
        "az_float_log_base_rational_base_1_plus_x",
    ),
    (
        "demo_float_log_base_rational_base_1_plus_x_prec_debug",
        "az_float_log_base_rational_base_1_plus_x",
    ),
    (
        "demo_float_log_base_rational_base_1_plus_x_round_debug",
        "az_float_log_base_rational_base_1_plus_x",
    ),
    (
        "demo_float_log_base_rational_base_1_plus_x_prec_round_debug",
        "az_float_log_base_rational_base_1_plus_x",
    ),
    (
        "demo_float_log_base_rational_rational_base_prec_debug",
        "az_float_log_base_rational_rational_base",
    ),
    (
        "demo_float_log_base_rational_rational_base_prec_round_debug",
        "az_float_log_base_rational_rational_base",
    ),
    ("demo_float_exp_debug", "az_float_exp"),
    ("demo_float_exp_extreme_debug", "az_float_exp"),
    ("demo_float_exp_ref_debug", "az_float_exp"),
    ("demo_float_exp_assign_debug", "az_float_exp"),
    ("demo_float_exp_prec_debug", "az_float_exp"),
    ("demo_float_exp_round_debug", "az_float_exp"),
    ("demo_float_exp_prec_round_debug", "az_float_exp"),
    (
        "demo_float_exp_rational_prec_debug",
        "az_float_exp_rational",
    ),
    (
        "demo_float_exp_rational_prec_ref_debug",
        "az_float_exp_rational",
    ),
    (
        "demo_float_exp_rational_prec_round_debug",
        "az_float_exp_rational",
    ),
    (
        "demo_float_exp_rational_prec_round_ref_debug",
        "az_float_exp_rational",
    ),
    ("demo_float_exp_x_minus_1_debug", "az_float_exp_x_minus_1"),
    (
        "demo_float_exp_x_minus_1_extreme_debug",
        "az_float_exp_x_minus_1",
    ),
    (
        "demo_float_exp_x_minus_1_ref_debug",
        "az_float_exp_x_minus_1",
    ),
    (
        "demo_float_exp_x_minus_1_assign_debug",
        "az_float_exp_x_minus_1",
    ),
    (
        "demo_float_exp_x_minus_1_prec_debug",
        "az_float_exp_x_minus_1",
    ),
    (
        "demo_float_exp_x_minus_1_round_debug",
        "az_float_exp_x_minus_1",
    ),
    (
        "demo_float_exp_x_minus_1_prec_round_debug",
        "az_float_exp_x_minus_1",
    ),
    (
        "demo_float_exp_x_minus_1_rational_prec_debug",
        "az_float_exp_x_minus_1_rational",
    ),
    (
        "demo_float_exp_x_minus_1_rational_prec_ref_debug",
        "az_float_exp_x_minus_1_rational",
    ),
    (
        "demo_float_exp_x_minus_1_rational_prec_round_debug",
        "az_float_exp_x_minus_1_rational",
    ),
    (
        "demo_float_exp_x_minus_1_rational_prec_round_ref_debug",
        "az_float_exp_x_minus_1_rational",
    ),
    (
        "demo_float_power_of_2_of_float_prec_round_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_prec_round_ref_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_prec_round_assign_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_prec_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_prec_ref_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_prec_assign_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_round_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_round_ref_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_round_assign_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_ref_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_of_float_assign_debug",
        "az_float_power_of_2_of_float",
    ),
    (
        "demo_float_power_of_2_rational_prec_debug",
        "az_float_power_of_2_rational",
    ),
    (
        "demo_float_power_of_2_rational_prec_ref_debug",
        "az_float_power_of_2_rational",
    ),
    (
        "demo_float_power_of_2_rational_prec_round_debug",
        "az_float_power_of_2_rational",
    ),
    (
        "demo_float_power_of_2_rational_prec_round_ref_debug",
        "az_float_power_of_2_rational",
    ),
    (
        "demo_float_power_of_2_x_minus_1_debug",
        "az_float_power_of_2_x_minus_1",
    ),
    (
        "demo_float_power_of_2_x_minus_1_ref_debug",
        "az_float_power_of_2_x_minus_1",
    ),
    (
        "demo_float_power_of_2_x_minus_1_assign_debug",
        "az_float_power_of_2_x_minus_1",
    ),
    (
        "demo_float_power_of_2_x_minus_1_prec_debug",
        "az_float_power_of_2_x_minus_1",
    ),
    (
        "demo_float_power_of_2_x_minus_1_round_debug",
        "az_float_power_of_2_x_minus_1",
    ),
    (
        "demo_float_power_of_2_x_minus_1_prec_round_debug",
        "az_float_power_of_2_x_minus_1",
    ),
    (
        "demo_float_power_of_2_x_minus_1_rational_prec_debug",
        "az_float_power_of_2_x_minus_1_rational",
    ),
    (
        "demo_float_power_of_2_x_minus_1_rational_prec_ref_debug",
        "az_float_power_of_2_x_minus_1_rational",
    ),
    (
        "demo_float_power_of_2_x_minus_1_rational_prec_round_debug",
        "az_float_power_of_2_x_minus_1_rational",
    ),
    (
        "demo_float_power_of_2_x_minus_1_rational_prec_round_ref_debug",
        "az_float_power_of_2_x_minus_1_rational",
    ),
    ("demo_float_tree_t0_assign_debug", "az_float_tree_t0"),
    ("demo_float_tree_t0_debug", "az_float_tree_t0"),
    ("demo_float_tree_t0_extreme_debug", "az_float_tree_t0"),
    ("demo_float_tree_t0_prec_debug", "az_float_tree_t0"),
    ("demo_float_tree_t0_prec_round_debug", "az_float_tree_t0"),
    (
        "demo_float_tree_t0_rational_prec_debug",
        "az_float_tree_t0_rational",
    ),
    (
        "demo_float_tree_t0_rational_prec_ref_debug",
        "az_float_tree_t0_rational",
    ),
    (
        "demo_float_tree_t0_rational_prec_round_debug",
        "az_float_tree_t0_rational",
    ),
    (
        "demo_float_tree_t0_rational_prec_round_ref_debug",
        "az_float_tree_t0_rational",
    ),
    ("demo_float_tree_t0_ref_debug", "az_float_tree_t0"),
    ("demo_float_tree_t0_round_debug", "az_float_tree_t0"),
    (
        "demo_float_tree_t_minus_1_assign_debug",
        "az_float_tree_t_minus_1",
    ),
    ("demo_float_tree_t_minus_1_debug", "az_float_tree_t_minus_1"),
    (
        "demo_float_tree_t_minus_1_extreme_debug",
        "az_float_tree_t_minus_1",
    ),
    (
        "demo_float_tree_t_minus_1_prec_debug",
        "az_float_tree_t_minus_1",
    ),
    (
        "demo_float_tree_t_minus_1_prec_round_debug",
        "az_float_tree_t_minus_1",
    ),
    (
        "demo_float_tree_t_minus_1_rational_prec_debug",
        "az_float_tree_t_minus_1_rational",
    ),
    (
        "demo_float_tree_t_minus_1_rational_prec_ref_debug",
        "az_float_tree_t_minus_1_rational",
    ),
    (
        "demo_float_tree_t_minus_1_rational_prec_round_debug",
        "az_float_tree_t_minus_1_rational",
    ),
    (
        "demo_float_tree_t_minus_1_rational_prec_round_ref_debug",
        "az_float_tree_t_minus_1_rational",
    ),
    (
        "demo_float_tree_t_minus_1_ref_debug",
        "az_float_tree_t_minus_1",
    ),
    (
        "demo_float_tree_t_minus_1_round_debug",
        "az_float_tree_t_minus_1",
    ),
    (
        "demo_float_wright_omega_assign_debug",
        "az_float_wright_omega",
    ),
    ("demo_float_wright_omega_debug", "az_float_wright_omega"),
    (
        "demo_float_wright_omega_prec_debug",
        "az_float_wright_omega",
    ),
    (
        "demo_float_wright_omega_prec_round_debug",
        "az_float_wright_omega",
    ),
    (
        "demo_float_wright_omega_rational_prec_debug",
        "az_float_wright_omega_rational",
    ),
    (
        "demo_float_wright_omega_rational_prec_ref_debug",
        "az_float_wright_omega_rational",
    ),
    (
        "demo_float_wright_omega_rational_prec_round_debug",
        "az_float_wright_omega_rational",
    ),
    (
        "demo_float_wright_omega_rational_prec_round_ref_debug",
        "az_float_wright_omega_rational",
    ),
    ("demo_float_wright_omega_ref_debug", "az_float_wright_omega"),
    (
        "demo_float_wright_omega_round_debug",
        "az_float_wright_omega",
    ),
    (
        "demo_float_unsigned_pow_rational_prec_round_debug",
        "az_float_unsigned_pow_rational",
    ),
    (
        "demo_float_unsigned_pow_rational_prec_debug",
        "az_float_unsigned_pow_rational",
    ),
    (
        "demo_float_unsigned_pow_prec_round_debug",
        "az_float_unsigned_pow",
    ),
    (
        "demo_float_unsigned_pow_prec_debug",
        "az_float_unsigned_pow",
    ),
    (
        "demo_float_unsigned_pow_unsigned_prec_round_debug",
        "az_float_unsigned_pow_unsigned",
    ),
    (
        "demo_float_unsigned_pow_unsigned_prec_debug",
        "az_float_unsigned_pow_unsigned",
    ),
    (
        "demo_float_power_of_10_of_float_prec_round_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_prec_round_ref_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_prec_round_assign_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_prec_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_prec_ref_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_prec_assign_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_round_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_round_ref_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_round_assign_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_ref_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_of_float_assign_debug",
        "az_float_power_of_10_of_float",
    ),
    (
        "demo_float_power_of_10_rational_prec_debug",
        "az_float_power_of_10_rational",
    ),
    (
        "demo_float_power_of_10_rational_prec_ref_debug",
        "az_float_power_of_10_rational",
    ),
    (
        "demo_float_power_of_10_rational_prec_round_debug",
        "az_float_power_of_10_rational",
    ),
    (
        "demo_float_power_of_10_rational_prec_round_ref_debug",
        "az_float_power_of_10_rational",
    ),
    (
        "demo_float_power_of_10_x_minus_1_debug",
        "az_float_power_of_10_x_minus_1",
    ),
    (
        "demo_float_power_of_10_x_minus_1_ref_debug",
        "az_float_power_of_10_x_minus_1",
    ),
    (
        "demo_float_power_of_10_x_minus_1_assign_debug",
        "az_float_power_of_10_x_minus_1",
    ),
    (
        "demo_float_power_of_10_x_minus_1_prec_debug",
        "az_float_power_of_10_x_minus_1",
    ),
    (
        "demo_float_power_of_10_x_minus_1_round_debug",
        "az_float_power_of_10_x_minus_1",
    ),
    (
        "demo_float_power_of_10_x_minus_1_prec_round_debug",
        "az_float_power_of_10_x_minus_1",
    ),
    (
        "demo_float_power_of_10_x_minus_1_rational_prec_debug",
        "az_float_power_of_10_x_minus_1_rational",
    ),
    (
        "demo_float_power_of_10_x_minus_1_rational_prec_ref_debug",
        "az_float_power_of_10_x_minus_1_rational",
    ),
    (
        "demo_float_power_of_10_x_minus_1_rational_prec_round_debug",
        "az_float_power_of_10_x_minus_1_rational",
    ),
    (
        "demo_float_power_of_10_x_minus_1_rational_prec_round_ref_debug",
        "az_float_power_of_10_x_minus_1_rational",
    ),
    (
        "demo_float_log_base_2_1_plus_x_extreme_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_prec_extreme_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_round_extreme_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    (
        "demo_float_log_base_2_1_plus_x_prec_round_extreme_debug",
        "az_float_log_base_2_1_plus_x",
    ),
    ("demo_float_log_base_10_debug", "az_float_log_base_10"),
    (
        "demo_float_log_base_10_extreme_debug",
        "az_float_log_base_10",
    ),
    ("demo_float_log_base_10_ref_debug", "az_float_log_base_10"),
    (
        "demo_float_log_base_10_assign_debug",
        "az_float_log_base_10",
    ),
    ("demo_float_log_base_10_prec_debug", "az_float_log_base_10"),
    (
        "demo_float_log_base_10_prec_extreme_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_prec_ref_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_prec_assign_debug",
        "az_float_log_base_10",
    ),
    ("demo_float_log_base_10_round_debug", "az_float_log_base_10"),
    (
        "demo_float_log_base_10_round_extreme_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_round_ref_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_round_assign_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_prec_round_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_prec_round_extreme_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_prec_round_ref_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_prec_round_assign_debug",
        "az_float_log_base_10",
    ),
    (
        "demo_float_log_base_10_rational_prec_debug",
        "az_float_log_base_10_rational",
    ),
    (
        "demo_float_log_base_10_rational_prec_ref_debug",
        "az_float_log_base_10_rational",
    ),
    (
        "demo_float_log_base_10_rational_prec_round_debug",
        "az_float_log_base_10_rational",
    ),
    (
        "demo_float_log_base_10_rational_prec_round_ref_debug",
        "az_float_log_base_10_rational",
    ),
    (
        "demo_float_log_base_10_1_plus_x_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_ref_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_assign_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_prec_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_prec_ref_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_prec_assign_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_round_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_round_ref_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_round_assign_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_prec_round_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_prec_round_ref_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_prec_round_assign_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_extreme_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_prec_extreme_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_round_extreme_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    (
        "demo_float_log_base_10_1_plus_x_prec_round_extreme_debug",
        "az_float_log_base_10_1_plus_x",
    ),
    ("demo_float_reciprocal_debug", "az_float_reciprocal"),
    ("demo_float_reciprocal_assign_debug", "az_float_reciprocal"),
    ("demo_float_reciprocal_ref_debug", "az_float_reciprocal"),
    ("demo_float_reciprocal_extreme_debug", "az_float_reciprocal"),
    ("demo_float_reciprocal_prec_debug", "az_float_reciprocal"),
    (
        "demo_float_reciprocal_prec_assign_debug",
        "az_float_reciprocal",
    ),
    (
        "demo_float_reciprocal_prec_ref_debug",
        "az_float_reciprocal",
    ),
    (
        "demo_float_reciprocal_prec_extreme_debug",
        "az_float_reciprocal",
    ),
    ("demo_float_reciprocal_round_debug", "az_float_reciprocal"),
    (
        "demo_float_reciprocal_round_assign_debug",
        "az_float_reciprocal",
    ),
    (
        "demo_float_reciprocal_round_ref_debug",
        "az_float_reciprocal",
    ),
    (
        "demo_float_reciprocal_round_extreme_debug",
        "az_float_reciprocal",
    ),
    (
        "demo_float_reciprocal_prec_round_debug",
        "az_float_reciprocal",
    ),
    (
        "demo_float_reciprocal_prec_round_assign_debug",
        "az_float_reciprocal",
    ),
    (
        "demo_float_reciprocal_prec_round_ref_debug",
        "az_float_reciprocal",
    ),
    (
        "demo_float_reciprocal_prec_round_extreme_debug",
        "az_float_reciprocal",
    ),
    ("demo_primitive_float_sum_f64", "az_f64_sum"),
    ("demo_primitive_float_product_f64", "az_f64_product"),
    ("demo_float_add_mul_prec_round_debug", "az_float_add_mul"),
    (
        "demo_float_add_mul_prec_round_extreme_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_round_ref_ref_ref_debug",
        "az_float_add_mul",
    ),
    ("demo_float_add_mul_debug", "az_float_add_mul"),
    ("demo_float_add_mul_val_val_ref_debug", "az_float_add_mul"),
    ("demo_float_add_mul_val_ref_val_debug", "az_float_add_mul"),
    ("demo_float_add_mul_val_ref_ref_debug", "az_float_add_mul"),
    ("demo_float_add_mul_ref_val_val_debug", "az_float_add_mul"),
    ("demo_float_add_mul_ref_val_ref_debug", "az_float_add_mul"),
    ("demo_float_add_mul_ref_ref_val_debug", "az_float_add_mul"),
    ("demo_float_add_mul_ref_ref_ref_debug", "az_float_add_mul"),
    ("demo_float_add_mul_assign_debug", "az_float_add_mul"),
    (
        "demo_float_add_mul_assign_val_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_assign_ref_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_assign_ref_ref_debug",
        "az_float_add_mul",
    ),
    ("demo_float_add_mul_prec_debug", "az_float_add_mul"),
    (
        "demo_float_add_mul_prec_val_val_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_val_ref_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_val_ref_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_ref_val_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_ref_val_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_ref_ref_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_ref_ref_ref_debug",
        "az_float_add_mul",
    ),
    ("demo_float_add_mul_prec_assign_debug", "az_float_add_mul"),
    (
        "demo_float_add_mul_prec_assign_val_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_assign_ref_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_prec_assign_ref_ref_debug",
        "az_float_add_mul",
    ),
    ("demo_float_add_mul_round_debug", "az_float_add_mul"),
    (
        "demo_float_add_mul_round_val_val_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_round_val_ref_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_round_val_ref_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_round_ref_val_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_round_ref_val_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_round_ref_ref_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_round_ref_ref_ref_debug",
        "az_float_add_mul",
    ),
    ("demo_float_add_mul_round_assign_debug", "az_float_add_mul"),
    (
        "demo_float_add_mul_round_assign_val_ref_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_round_assign_ref_val_debug",
        "az_float_add_mul",
    ),
    (
        "demo_float_add_mul_round_assign_ref_ref_debug",
        "az_float_add_mul",
    ),
    ("demo_primitive_float_add_mul_f64", "az_f64_add_mul"),
    ("demo_float_sub_mul_prec_round_debug", "az_float_sub_mul"),
    (
        "demo_float_sub_mul_prec_round_extreme_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_round_ref_ref_ref_debug",
        "az_float_sub_mul",
    ),
    ("demo_float_sub_mul_debug", "az_float_sub_mul"),
    ("demo_float_sub_mul_val_val_ref_debug", "az_float_sub_mul"),
    ("demo_float_sub_mul_val_ref_val_debug", "az_float_sub_mul"),
    ("demo_float_sub_mul_val_ref_ref_debug", "az_float_sub_mul"),
    ("demo_float_sub_mul_ref_val_val_debug", "az_float_sub_mul"),
    ("demo_float_sub_mul_ref_val_ref_debug", "az_float_sub_mul"),
    ("demo_float_sub_mul_ref_ref_val_debug", "az_float_sub_mul"),
    ("demo_float_sub_mul_ref_ref_ref_debug", "az_float_sub_mul"),
    ("demo_float_sub_mul_assign_debug", "az_float_sub_mul"),
    (
        "demo_float_sub_mul_assign_val_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_assign_ref_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_assign_ref_ref_debug",
        "az_float_sub_mul",
    ),
    ("demo_float_sub_mul_prec_debug", "az_float_sub_mul"),
    (
        "demo_float_sub_mul_prec_val_val_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_val_ref_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_val_ref_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_ref_val_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_ref_val_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_ref_ref_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_ref_ref_ref_debug",
        "az_float_sub_mul",
    ),
    ("demo_float_sub_mul_prec_assign_debug", "az_float_sub_mul"),
    (
        "demo_float_sub_mul_prec_assign_val_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_assign_ref_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_prec_assign_ref_ref_debug",
        "az_float_sub_mul",
    ),
    ("demo_float_sub_mul_round_debug", "az_float_sub_mul"),
    (
        "demo_float_sub_mul_round_val_val_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_round_val_ref_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_round_val_ref_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_round_ref_val_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_round_ref_val_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_round_ref_ref_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_round_ref_ref_ref_debug",
        "az_float_sub_mul",
    ),
    ("demo_float_sub_mul_round_assign_debug", "az_float_sub_mul"),
    (
        "demo_float_sub_mul_round_assign_val_ref_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_round_assign_ref_val_debug",
        "az_float_sub_mul",
    ),
    (
        "demo_float_sub_mul_round_assign_ref_ref_debug",
        "az_float_sub_mul",
    ),
    ("demo_primitive_float_sub_mul_f64", "az_f64_sub_mul"),
    (
        "demo_float_add_mul_rational_prec_round_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_assign_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_val_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_val_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_val_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_ref_val_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_ref_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_ref_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_ref_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_assign_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_val_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_val_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_val_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_ref_val_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_ref_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_ref_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_ref_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_assign_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_val_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_val_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_val_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_ref_val_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_ref_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_ref_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_ref_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_primitive_float_add_mul_rational_f64",
        "az_f64_add_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_assign_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_val_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_val_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_val_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_ref_val_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_ref_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_ref_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_ref_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_assign_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_val_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_val_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_val_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_ref_val_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_ref_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_ref_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_ref_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_assign_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_val_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_val_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_val_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_ref_val_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_ref_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_ref_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_ref_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_primitive_float_sub_mul_rational_f64",
        "az_f64_sub_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_prec_round_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_assign_debug",
        "az_float_mul_add_mul",
    ),
    ("demo_float_mul_add_mul_prec_debug", "az_float_mul_add_mul"),
    (
        "demo_float_mul_add_mul_prec_val_val_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_val_val_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_val_val_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_val_ref_val_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_val_ref_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_val_ref_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_val_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_ref_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_assign_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_assign_val_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_assign_val_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_assign_val_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_assign_ref_val_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_assign_ref_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_assign_ref_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_assign_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    ("demo_float_mul_add_mul_round_debug", "az_float_mul_add_mul"),
    (
        "demo_float_mul_add_mul_round_val_val_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_val_val_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_val_val_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_val_ref_val_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_val_ref_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_val_ref_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_val_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_ref_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_assign_debug",
        "az_float_mul_add_mul",
    ),
    ("demo_float_mul_add_mul_debug", "az_float_mul_add_mul"),
    (
        "demo_float_mul_add_mul_val_val_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_val_val_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_val_val_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_val_ref_val_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_val_ref_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_val_ref_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_val_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_ref_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    ("demo_primitive_float_mul_add_mul_f64", "az_f64_mul_add_mul"),
    (
        "demo_float_mul_sub_mul_prec_round_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_assign_debug",
        "az_float_mul_sub_mul",
    ),
    ("demo_float_mul_sub_mul_prec_debug", "az_float_mul_sub_mul"),
    (
        "demo_float_mul_sub_mul_prec_val_val_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_val_val_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_val_val_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_val_ref_val_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_val_ref_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_val_ref_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_val_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_ref_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_assign_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_assign_val_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_assign_val_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_assign_val_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_assign_ref_val_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_assign_ref_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_assign_ref_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_assign_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    ("demo_float_mul_sub_mul_round_debug", "az_float_mul_sub_mul"),
    (
        "demo_float_mul_sub_mul_round_val_val_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_val_val_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_val_val_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_val_ref_val_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_val_ref_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_val_ref_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_val_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_ref_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_assign_debug",
        "az_float_mul_sub_mul",
    ),
    ("demo_float_mul_sub_mul_debug", "az_float_mul_sub_mul"),
    (
        "demo_float_mul_sub_mul_val_val_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_val_val_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_val_val_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_val_ref_val_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_val_ref_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_val_ref_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_val_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_ref_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    ("demo_primitive_float_mul_sub_mul_f64", "az_f64_mul_sub_mul"),
    (
        "demo_float_mul_add_mul_rational_prec_round_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_assign_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_assign_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_primitive_float_mul_add_mul_rational_f64",
        "az_f64_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_assign_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_assign_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_primitive_float_mul_sub_mul_rational_f64",
        "az_f64_mul_sub_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_val_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_val_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_val_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_ref_val_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_ref_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_ref_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_ref_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_assign_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_assign_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_round_assign_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_assign_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_assign_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_prec_assign_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_assign_val_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_assign_ref_val_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_add_mul_rational_round_assign_ref_ref_debug",
        "az_float_add_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_val_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_val_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_val_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_ref_val_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_ref_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_ref_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_ref_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_assign_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_assign_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_round_assign_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_assign_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_assign_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_prec_assign_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_assign_val_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_assign_ref_val_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_sub_mul_rational_round_assign_ref_ref_debug",
        "az_float_sub_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_prec_round_val_val_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_val_val_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_val_val_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_val_ref_val_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_val_ref_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_val_ref_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_val_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_ref_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_assign_val_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_assign_val_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_assign_val_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_assign_ref_val_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_assign_ref_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_assign_ref_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_prec_round_assign_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_assign_val_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_assign_val_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_assign_val_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_assign_ref_val_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_assign_ref_val_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_assign_ref_ref_val_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_add_mul_round_assign_ref_ref_ref_debug",
        "az_float_mul_add_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_val_val_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_val_val_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_val_val_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_val_ref_val_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_val_ref_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_val_ref_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_val_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_ref_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_assign_val_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_assign_val_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_assign_val_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_assign_ref_val_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_assign_ref_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_assign_ref_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_prec_round_assign_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_assign_val_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_assign_val_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_assign_val_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_assign_ref_val_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_assign_ref_val_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_assign_ref_ref_val_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_sub_mul_round_assign_ref_ref_ref_debug",
        "az_float_mul_sub_mul",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_val_val_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_val_val_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_val_val_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_val_ref_val_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_val_ref_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_val_ref_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_val_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_ref_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_assign_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_assign_val_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_assign_val_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_assign_val_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_assign_ref_val_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_assign_ref_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_assign_ref_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_round_assign_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_val_val_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_val_val_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_val_val_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_val_ref_val_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_val_ref_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_val_ref_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_val_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_ref_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_assign_val_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_assign_val_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_assign_val_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_assign_ref_val_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_assign_ref_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_assign_ref_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_prec_assign_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_val_val_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_val_val_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_val_val_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_val_ref_val_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_val_ref_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_val_ref_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_val_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_ref_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_assign_val_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_assign_val_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_assign_val_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_assign_ref_val_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_assign_ref_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_assign_ref_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_round_assign_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_val_val_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_val_val_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_val_val_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_val_ref_val_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_val_ref_val_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_val_ref_ref_val_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_val_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_add_mul_rational_ref_ref_ref_ref_debug",
        "az_float_mul_add_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_val_val_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_val_val_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_val_val_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_val_ref_val_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_val_ref_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_val_ref_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_val_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_ref_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_assign_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_assign_val_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_assign_val_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_assign_val_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_assign_ref_val_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_assign_ref_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_assign_ref_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_round_assign_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_val_val_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_val_val_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_val_val_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_val_ref_val_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_val_ref_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_val_ref_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_val_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_ref_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_assign_val_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_assign_val_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_assign_val_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_assign_ref_val_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_assign_ref_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_assign_ref_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_prec_assign_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_val_val_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_val_val_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_val_val_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_val_ref_val_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_val_ref_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_val_ref_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_val_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_ref_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_assign_val_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_assign_val_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_assign_val_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_assign_ref_val_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_assign_ref_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_assign_ref_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_round_assign_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_val_val_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_val_val_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_val_val_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_val_ref_val_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_val_ref_val_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_val_ref_ref_val_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_val_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    (
        "demo_float_mul_sub_mul_rational_ref_ref_ref_ref_debug",
        "az_float_mul_sub_mul_rational",
    ),
    ("demo_float_rem_debug", "az_float_rem"),
    ("demo_float_rem_extreme_debug", "az_float_rem"),
    ("demo_float_rem_prec_debug", "az_float_rem"),
    ("demo_float_rem_prec_extreme_debug", "az_float_rem"),
    ("demo_float_rem_round_debug", "az_float_rem"),
    ("demo_float_rem_prec_round_debug", "az_float_rem"),
    ("demo_float_rem_prec_round_extreme_debug", "az_float_rem"),
    (
        "demo_float_round_to_integer_debug",
        "az_float_round_to_integer",
    ),
    (
        "demo_float_round_to_integer_prec_debug",
        "az_float_round_to_integer",
    ),
    (
        "demo_float_round_to_integer_round_debug",
        "az_float_round_to_integer",
    ),
    (
        "demo_float_round_to_integer_prec_round_debug",
        "az_float_round_to_integer",
    ),
    (
        "demo_float_round_to_integer_then_prec_round_debug",
        "az_float_round_to_integer_then",
    ),
    ("demo_float_neg_debug", "az_float_neg"),
    ("demo_float_neg_assign_debug", "az_float_neg"),
    ("demo_float_neg_ref_debug", "az_float_neg"),
    ("demo_float_neg_extreme_debug", "az_float_neg"),
    ("demo_float_abs_debug", "az_float_abs"),
    ("demo_float_abs_assign_debug", "az_float_abs"),
    ("demo_float_abs_ref_debug", "az_float_abs"),
    ("demo_float_abs_extreme_debug", "az_float_abs"),
    ("demo_float_shl_unsigned_debug_u8", "az_float_shl"),
    ("demo_float_shr_unsigned_debug_u8", "az_float_shr"),
    ("demo_float_shl_unsigned_debug_u64", "az_float_shl"),
    ("demo_float_shr_unsigned_debug_u64", "az_float_shr"),
    ("demo_float_shl_unsigned_extreme_debug_u8", "az_float_shl"),
    ("demo_float_shr_unsigned_extreme_debug_u8", "az_float_shr"),
    ("demo_float_shl_unsigned_extreme_debug_u64", "az_float_shl"),
    ("demo_float_shr_unsigned_extreme_debug_u64", "az_float_shr"),
    ("demo_float_shl_signed_debug_i8", "az_float_shl"),
    ("demo_float_shr_signed_debug_i8", "az_float_shr"),
    ("demo_float_shl_signed_debug_i64", "az_float_shl"),
    ("demo_float_shr_signed_debug_i64", "az_float_shr"),
    ("demo_float_shl_signed_extreme_debug_i8", "az_float_shl"),
    ("demo_float_shr_signed_extreme_debug_i8", "az_float_shr"),
    ("demo_float_shl_signed_extreme_debug_i64", "az_float_shl"),
    ("demo_float_shr_signed_extreme_debug_i64", "az_float_shr"),
    ("demo_float_set_prec_round_debug", "az_float_set_prec"),
    (
        "demo_float_set_prec_round_extreme_debug",
        "az_float_set_prec",
    ),
    ("demo_float_set_prec_debug", "az_float_set_prec"),
    ("demo_float_set_prec_extreme_debug", "az_float_set_prec"),
    ("demo_float_is_nan_debug", "az_float_is_nan"),
    ("demo_float_is_nan_extreme_debug", "az_float_is_nan"),
    ("demo_float_is_finite_debug", "az_float_is_finite"),
    ("demo_float_is_finite_extreme_debug", "az_float_is_finite"),
    ("demo_float_is_infinite_debug", "az_float_is_infinite"),
    (
        "demo_float_is_infinite_extreme_debug",
        "az_float_is_infinite",
    ),
    ("demo_float_is_zero_debug", "az_float_is_zero"),
    ("demo_float_is_zero_extreme_debug", "az_float_is_zero"),
    ("demo_float_is_normal_debug", "az_float_is_normal"),
    ("demo_float_is_normal_extreme_debug", "az_float_is_normal"),
    ("demo_float_is_integer_debug", "az_float_is_integer"),
    ("demo_float_is_integer_extreme_debug", "az_float_is_integer"),
    ("demo_float_is_power_of_2_debug", "az_float_is_power_of_2"),
    ("demo_float_sign_debug", "az_float_sign"),
    ("demo_float_sign_extreme_debug", "az_float_sign"),
    ("demo_float_get_exponent_debug", "az_float_get_exponent"),
    (
        "demo_float_get_exponent_extreme_debug",
        "az_float_get_exponent",
    ),
    ("demo_float_get_prec_debug", "az_float_get_prec"),
    ("demo_float_to_significand_debug", "az_float_to_significand"),
    (
        "demo_float_to_significand_extreme_debug",
        "az_float_to_significand",
    ),
    ("demo_float_ulp_debug", "az_float_ulp"),
    ("demo_float_ulp_extreme_debug", "az_float_ulp"),
    ("demo_float_partial_cmp_debug", "az_float_partial_cmp"),
    (
        "demo_float_partial_cmp_extreme_debug",
        "az_float_partial_cmp",
    ),
    (
        "demo_comparable_float_partial_cmp_debug",
        "az_float_comparable_partial_cmp",
    ),
    (
        "demo_comparable_float_partial_cmp_extreme_debug",
        "az_float_comparable_partial_cmp",
    ),
    ("demo_float_eq_debug", "az_float_eq"),
    ("demo_float_eq_extreme_debug", "az_float_eq"),
    ("demo_comparable_float_eq_debug", "az_float_comparable_eq"),
    (
        "demo_comparable_float_eq_extreme_debug",
        "az_float_comparable_eq",
    ),
    (
        "demo_float_partial_cmp_natural_debug",
        "az_float_partial_cmp_integer",
    ),
    (
        "demo_float_partial_cmp_integer_debug",
        "az_float_partial_cmp_integer",
    ),
    (
        "demo_float_partial_eq_natural_debug",
        "az_float_partial_eq_integer",
    ),
    (
        "demo_float_partial_eq_integer_debug",
        "az_float_partial_eq_integer",
    ),
    ("demo_float_try_from_natural_debug", "az_float_from_natural"),
    (
        "demo_float_try_from_natural_ref_debug",
        "az_float_from_natural",
    ),
    (
        "demo_float_from_natural_prec_debug",
        "az_float_from_natural",
    ),
    (
        "demo_float_from_natural_prec_ref_debug",
        "az_float_from_natural",
    ),
    (
        "demo_float_from_natural_prec_round_debug",
        "az_float_from_natural",
    ),
    (
        "demo_float_from_natural_prec_round_ref_debug",
        "az_float_from_natural",
    ),
    ("demo_float_try_from_integer_debug", "az_float_from_integer"),
    (
        "demo_float_try_from_integer_ref_debug",
        "az_float_from_integer",
    ),
    (
        "demo_float_from_integer_prec_debug",
        "az_float_from_integer",
    ),
    (
        "demo_float_from_integer_prec_ref_debug",
        "az_float_from_integer",
    ),
    (
        "demo_float_from_integer_prec_round_debug",
        "az_float_from_integer",
    ),
    (
        "demo_float_from_integer_prec_round_ref_debug",
        "az_float_from_integer",
    ),
    (
        "demo_float_from_unsigned_debug_u8",
        "az_float_from_unsigned",
    ),
    (
        "demo_float_from_unsigned_debug_u64",
        "az_float_from_unsigned",
    ),
    (
        "demo_float_from_rational_prec_debug",
        "az_float_from_rational",
    ),
    (
        "demo_float_from_rational_prec_ref_debug",
        "az_float_from_rational",
    ),
    (
        "demo_float_from_rational_prec_round_debug",
        "az_float_from_rational",
    ),
    (
        "demo_float_from_rational_prec_round_ref_debug",
        "az_float_from_rational",
    ),
    (
        "demo_float_pow_integer_prec_round_debug",
        "az_float_pow_integer",
    ),
    ("demo_float_pow_integer_prec_debug", "az_float_pow_integer"),
    ("demo_float_pow_integer_round_debug", "az_float_pow_integer"),
    ("demo_float_pow_integer_debug", "az_float_pow_integer"),
    ("demo_float_pow_s_prec_round_debug", "az_float_pow_s"),
    ("demo_float_pow_s_prec_debug", "az_float_pow_s"),
    ("demo_float_pow_s_round_debug", "az_float_pow_s"),
    ("demo_float_pow_s_debug", "az_float_pow_s"),
    ("demo_float_pow_u_prec_round_debug", "az_float_pow_u"),
    ("demo_float_pow_u_prec_debug", "az_float_pow_u"),
    ("demo_float_pow_u_round_debug", "az_float_pow_u"),
    ("demo_float_pow_u_debug", "az_float_pow_u"),
    ("demo_float_cbrt_debug", "az_float_cbrt"),
    ("demo_float_cbrt_ref_debug", "az_float_cbrt"),
    ("demo_float_cbrt_assign_debug", "az_float_cbrt"),
    ("demo_float_cbrt_prec_debug", "az_float_cbrt"),
    ("demo_float_cbrt_prec_ref_debug", "az_float_cbrt"),
    ("demo_float_cbrt_prec_assign_debug", "az_float_cbrt"),
    ("demo_float_cbrt_round_debug", "az_float_cbrt"),
    ("demo_float_cbrt_round_ref_debug", "az_float_cbrt"),
    ("demo_float_cbrt_round_assign_debug", "az_float_cbrt"),
    ("demo_float_cbrt_prec_round_debug", "az_float_cbrt"),
    ("demo_float_cbrt_prec_round_ref_debug", "az_float_cbrt"),
    ("demo_float_cbrt_prec_round_assign_debug", "az_float_cbrt"),
    (
        "demo_float_cbrt_rational_prec_debug",
        "az_float_cbrt_rational",
    ),
    (
        "demo_float_cbrt_rational_prec_ref_debug",
        "az_float_cbrt_rational",
    ),
    ("demo_float_pow_debug", "az_float_pow"),
    ("demo_float_pow_val_ref_debug", "az_float_pow"),
    ("demo_float_pow_ref_val_debug", "az_float_pow"),
    ("demo_float_pow_ref_ref_debug", "az_float_pow"),
    ("demo_float_pow_assign_debug", "az_float_pow"),
    ("demo_float_pow_assign_ref_debug", "az_float_pow"),
    ("demo_float_pow_prec_debug", "az_float_pow"),
    ("demo_float_pow_prec_val_ref_debug", "az_float_pow"),
    ("demo_float_pow_prec_ref_val_debug", "az_float_pow"),
    ("demo_float_pow_prec_ref_ref_debug", "az_float_pow"),
    ("demo_float_pow_prec_assign_debug", "az_float_pow"),
    ("demo_float_pow_prec_assign_ref_debug", "az_float_pow"),
    ("demo_float_pow_round_debug", "az_float_pow"),
    ("demo_float_pow_round_val_ref_debug", "az_float_pow"),
    ("demo_float_pow_round_ref_val_debug", "az_float_pow"),
    ("demo_float_pow_round_ref_ref_debug", "az_float_pow"),
    ("demo_float_pow_round_assign_debug", "az_float_pow"),
    ("demo_float_pow_round_assign_ref_debug", "az_float_pow"),
    ("demo_float_pow_prec_round_debug", "az_float_pow"),
    ("demo_float_pow_prec_round_val_ref_debug", "az_float_pow"),
    ("demo_float_pow_prec_round_ref_val_debug", "az_float_pow"),
    ("demo_float_pow_prec_round_ref_ref_debug", "az_float_pow"),
    ("demo_float_pow_prec_round_assign_debug", "az_float_pow"),
    ("demo_float_pow_prec_round_assign_ref_debug", "az_float_pow"),
    ("demo_float_pow_extreme_debug", "az_float_pow"),
    ("demo_float_pow_prec_extreme_debug", "az_float_pow"),
    ("demo_float_pow_round_extreme_debug", "az_float_pow"),
    ("demo_float_pow_prec_round_extreme_debug", "az_float_pow"),
    (
        "demo_float_pow_rational_prec_round_debug",
        "az_float_pow_rational",
    ),
    (
        "demo_float_pow_rational_prec_debug",
        "az_float_pow_rational",
    ),
    ("demo_float_pow_rational_debug", "az_float_pow_rational"),
    (
        "demo_float_rational_pow_prec_round_debug",
        "az_float_rational_pow",
    ),
    (
        "demo_float_rational_pow_prec_debug",
        "az_float_rational_pow",
    ),
    (
        "demo_float_rational_pow_rational_prec_round_debug",
        "az_float_rational_pow_rational",
    ),
    (
        "demo_float_rational_pow_rational_prec_debug",
        "az_float_rational_pow_rational",
    ),
    ("demo_float_cos_debug", "az_float_cos"),
    ("demo_float_cos_ref_debug", "az_float_cos"),
    ("demo_float_cos_assign_debug", "az_float_cos"),
    ("demo_float_cos_prec_debug", "az_float_cos"),
    ("demo_float_cos_round_debug", "az_float_cos"),
    ("demo_float_cos_prec_round_debug", "az_float_cos"),
    (
        "demo_float_cos_rational_prec_debug",
        "az_float_cos_rational",
    ),
    (
        "demo_float_cos_rational_prec_ref_debug",
        "az_float_cos_rational",
    ),
    (
        "demo_float_cos_rational_prec_round_debug",
        "az_float_cos_rational",
    ),
    (
        "demo_float_cos_rational_prec_round_ref_debug",
        "az_float_cos_rational",
    ),
    (
        "demo_float_cos_with_period_debug",
        "az_float_cos_with_period",
    ),
    (
        "demo_float_cos_with_period_prec_debug",
        "az_float_cos_with_period",
    ),
    (
        "demo_float_cos_with_period_round_debug",
        "az_float_cos_with_period",
    ),
    (
        "demo_float_cos_with_period_prec_round_debug",
        "az_float_cos_with_period",
    ),
    (
        "demo_float_cos_with_period_prec_round_extreme_debug",
        "az_float_cos_with_period",
    ),
    (
        "demo_float_cos_with_period_rational_prec_debug",
        "az_float_cos_with_period_rational",
    ),
    (
        "demo_float_cos_with_period_rational_prec_round_debug",
        "az_float_cos_with_period_rational",
    ),
    ("demo_float_cos_pi_debug", "az_float_cos_pi"),
    ("demo_float_cos_pi_prec_debug", "az_float_cos_pi"),
    ("demo_float_cos_pi_round_debug", "az_float_cos_pi"),
    ("demo_float_cos_pi_prec_round_debug", "az_float_cos_pi"),
    (
        "demo_float_cos_pi_rational_prec_debug",
        "az_float_cos_pi_rational",
    ),
    (
        "demo_float_cos_pi_rational_prec_round_debug",
        "az_float_cos_pi_rational",
    ),
    ("demo_float_sin_debug", "az_float_sin"),
    ("demo_float_sin_ref_debug", "az_float_sin"),
    ("demo_float_sin_assign_debug", "az_float_sin"),
    ("demo_float_sin_prec_debug", "az_float_sin"),
    ("demo_float_sin_round_debug", "az_float_sin"),
    ("demo_float_sin_prec_round_debug", "az_float_sin"),
    (
        "demo_float_sin_rational_prec_debug",
        "az_float_sin_rational",
    ),
    (
        "demo_float_sin_rational_prec_ref_debug",
        "az_float_sin_rational",
    ),
    (
        "demo_float_sin_rational_prec_round_debug",
        "az_float_sin_rational",
    ),
    (
        "demo_float_sin_rational_prec_round_ref_debug",
        "az_float_sin_rational",
    ),
    (
        "demo_float_sin_with_period_debug",
        "az_float_sin_with_period",
    ),
    (
        "demo_float_sin_with_period_prec_debug",
        "az_float_sin_with_period",
    ),
    (
        "demo_float_sin_with_period_round_debug",
        "az_float_sin_with_period",
    ),
    (
        "demo_float_sin_with_period_prec_round_debug",
        "az_float_sin_with_period",
    ),
    (
        "demo_float_sin_with_period_prec_round_extreme_debug",
        "az_float_sin_with_period",
    ),
    (
        "demo_float_sin_with_period_rational_prec_debug",
        "az_float_sin_with_period_rational",
    ),
    (
        "demo_float_sin_with_period_rational_prec_round_debug",
        "az_float_sin_with_period_rational",
    ),
    ("demo_float_sin_pi_debug", "az_float_sin_pi"),
    ("demo_float_sin_pi_prec_debug", "az_float_sin_pi"),
    ("demo_float_sin_pi_round_debug", "az_float_sin_pi"),
    ("demo_float_sin_pi_prec_round_debug", "az_float_sin_pi"),
    (
        "demo_float_sin_pi_rational_prec_debug",
        "az_float_sin_pi_rational",
    ),
    (
        "demo_float_sin_pi_rational_prec_round_debug",
        "az_float_sin_pi_rational",
    ),
    ("demo_float_sin_cos_debug", "az_float_sin_cos"),
    ("demo_float_sin_cos_prec_debug", "az_float_sin_cos"),
    ("demo_float_sin_cos_round_debug", "az_float_sin_cos"),
    ("demo_float_sin_cos_prec_round_debug", "az_float_sin_cos"),
    (
        "demo_float_sin_cos_rational_prec_debug",
        "az_float_sin_cos_rational",
    ),
    (
        "demo_float_sin_cos_rational_prec_round_debug",
        "az_float_sin_cos_rational",
    ),
    (
        "demo_float_sin_cos_with_period_debug",
        "az_float_sin_cos_with_period",
    ),
    (
        "demo_float_sin_cos_with_period_prec_debug",
        "az_float_sin_cos_with_period",
    ),
    (
        "demo_float_sin_cos_with_period_round_debug",
        "az_float_sin_cos_with_period",
    ),
    (
        "demo_float_sin_cos_with_period_prec_round_debug",
        "az_float_sin_cos_with_period",
    ),
    (
        "demo_float_sin_cos_with_period_rational_prec_debug",
        "az_float_sin_cos_with_period_rational",
    ),
    (
        "demo_float_sin_cos_with_period_rational_prec_round_debug",
        "az_float_sin_cos_with_period_rational",
    ),
    ("demo_float_sin_cos_pi_debug", "az_float_sin_cos_pi"),
    ("demo_float_sin_cos_pi_prec_debug", "az_float_sin_cos_pi"),
    ("demo_float_sin_cos_pi_round_debug", "az_float_sin_cos_pi"),
    (
        "demo_float_sin_cos_pi_prec_round_debug",
        "az_float_sin_cos_pi",
    ),
    (
        "demo_float_sin_cos_pi_rational_prec_debug",
        "az_float_sin_cos_pi_rational",
    ),
    (
        "demo_float_sin_cos_pi_rational_prec_round_debug",
        "az_float_sin_cos_pi_rational",
    ),
    ("demo_float_tan_debug", "az_float_tan"),
    ("demo_float_tan_ref_debug", "az_float_tan"),
    ("demo_float_tan_assign_debug", "az_float_tan"),
    ("demo_float_tan_prec_debug", "az_float_tan"),
    ("demo_float_tan_round_debug", "az_float_tan"),
    ("demo_float_tan_prec_round_debug", "az_float_tan"),
    (
        "demo_float_tan_rational_prec_debug",
        "az_float_tan_rational",
    ),
    (
        "demo_float_tan_rational_prec_ref_debug",
        "az_float_tan_rational",
    ),
    (
        "demo_float_tan_rational_prec_round_debug",
        "az_float_tan_rational",
    ),
    (
        "demo_float_tan_rational_prec_round_ref_debug",
        "az_float_tan_rational",
    ),
    (
        "demo_float_tan_with_period_debug",
        "az_float_tan_with_period",
    ),
    (
        "demo_float_tan_with_period_prec_debug",
        "az_float_tan_with_period",
    ),
    (
        "demo_float_tan_with_period_round_debug",
        "az_float_tan_with_period",
    ),
    (
        "demo_float_tan_with_period_prec_round_debug",
        "az_float_tan_with_period",
    ),
    (
        "demo_float_tan_with_period_rational_prec_debug",
        "az_float_tan_with_period_rational",
    ),
    (
        "demo_float_tan_with_period_rational_prec_round_debug",
        "az_float_tan_with_period_rational",
    ),
    ("demo_float_tan_pi_debug", "az_float_tan_pi"),
    ("demo_float_tan_pi_prec_debug", "az_float_tan_pi"),
    ("demo_float_tan_pi_round_debug", "az_float_tan_pi"),
    ("demo_float_tan_pi_prec_round_debug", "az_float_tan_pi"),
    (
        "demo_float_tan_pi_rational_prec_debug",
        "az_float_tan_pi_rational",
    ),
    (
        "demo_float_tan_pi_rational_prec_round_debug",
        "az_float_tan_pi_rational",
    ),
    ("demo_float_sec_debug", "az_float_sec"),
    ("demo_float_sec_ref_debug", "az_float_sec"),
    ("demo_float_sec_assign_debug", "az_float_sec"),
    ("demo_float_sec_prec_debug", "az_float_sec"),
    ("demo_float_sec_round_debug", "az_float_sec"),
    ("demo_float_sec_prec_round_debug", "az_float_sec"),
    (
        "demo_float_sec_rational_prec_debug",
        "az_float_sec_rational",
    ),
    (
        "demo_float_sec_rational_prec_ref_debug",
        "az_float_sec_rational",
    ),
    (
        "demo_float_sec_rational_prec_round_debug",
        "az_float_sec_rational",
    ),
    (
        "demo_float_sec_rational_prec_round_ref_debug",
        "az_float_sec_rational",
    ),
    (
        "demo_float_sec_with_period_debug",
        "az_float_sec_with_period",
    ),
    (
        "demo_float_sec_with_period_prec_debug",
        "az_float_sec_with_period",
    ),
    (
        "demo_float_sec_with_period_round_debug",
        "az_float_sec_with_period",
    ),
    (
        "demo_float_sec_with_period_prec_round_debug",
        "az_float_sec_with_period",
    ),
    (
        "demo_float_sec_with_period_rational_prec_debug",
        "az_float_sec_with_period_rational",
    ),
    (
        "demo_float_sec_with_period_rational_prec_round_debug",
        "az_float_sec_with_period_rational",
    ),
    ("demo_float_sec_pi_debug", "az_float_sec_pi"),
    ("demo_float_sec_pi_prec_debug", "az_float_sec_pi"),
    ("demo_float_sec_pi_round_debug", "az_float_sec_pi"),
    ("demo_float_sec_pi_prec_round_debug", "az_float_sec_pi"),
    (
        "demo_float_sec_pi_rational_prec_debug",
        "az_float_sec_pi_rational",
    ),
    (
        "demo_float_sec_pi_rational_prec_round_debug",
        "az_float_sec_pi_rational",
    ),
    ("demo_float_csc_debug", "az_float_csc"),
    ("demo_float_csc_ref_debug", "az_float_csc"),
    ("demo_float_csc_assign_debug", "az_float_csc"),
    ("demo_float_csc_prec_debug", "az_float_csc"),
    ("demo_float_csc_round_debug", "az_float_csc"),
    ("demo_float_csc_prec_round_debug", "az_float_csc"),
    (
        "demo_float_csc_rational_prec_debug",
        "az_float_csc_rational",
    ),
    (
        "demo_float_csc_rational_prec_ref_debug",
        "az_float_csc_rational",
    ),
    (
        "demo_float_csc_rational_prec_round_debug",
        "az_float_csc_rational",
    ),
    (
        "demo_float_csc_rational_prec_round_ref_debug",
        "az_float_csc_rational",
    ),
    (
        "demo_float_csc_with_period_debug",
        "az_float_csc_with_period",
    ),
    (
        "demo_float_csc_with_period_prec_debug",
        "az_float_csc_with_period",
    ),
    (
        "demo_float_csc_with_period_round_debug",
        "az_float_csc_with_period",
    ),
    (
        "demo_float_csc_with_period_prec_round_debug",
        "az_float_csc_with_period",
    ),
    (
        "demo_float_csc_with_period_rational_prec_debug",
        "az_float_csc_with_period_rational",
    ),
    (
        "demo_float_csc_with_period_rational_prec_round_debug",
        "az_float_csc_with_period_rational",
    ),
    ("demo_float_csc_pi_debug", "az_float_csc_pi"),
    ("demo_float_csc_pi_prec_debug", "az_float_csc_pi"),
    ("demo_float_csc_pi_round_debug", "az_float_csc_pi"),
    ("demo_float_csc_pi_prec_round_debug", "az_float_csc_pi"),
    (
        "demo_float_csc_pi_rational_prec_debug",
        "az_float_csc_pi_rational",
    ),
    (
        "demo_float_csc_pi_rational_prec_round_debug",
        "az_float_csc_pi_rational",
    ),
    ("demo_float_cot_debug", "az_float_cot"),
    ("demo_float_cot_ref_debug", "az_float_cot"),
    ("demo_float_cot_assign_debug", "az_float_cot"),
    ("demo_float_cot_prec_debug", "az_float_cot"),
    ("demo_float_cot_round_debug", "az_float_cot"),
    ("demo_float_cot_prec_round_debug", "az_float_cot"),
    (
        "demo_float_cot_rational_prec_debug",
        "az_float_cot_rational",
    ),
    (
        "demo_float_cot_rational_prec_ref_debug",
        "az_float_cot_rational",
    ),
    (
        "demo_float_cot_rational_prec_round_debug",
        "az_float_cot_rational",
    ),
    (
        "demo_float_cot_rational_prec_round_ref_debug",
        "az_float_cot_rational",
    ),
    (
        "demo_float_cot_with_period_debug",
        "az_float_cot_with_period",
    ),
    (
        "demo_float_cot_with_period_prec_debug",
        "az_float_cot_with_period",
    ),
    (
        "demo_float_cot_with_period_round_debug",
        "az_float_cot_with_period",
    ),
    (
        "demo_float_cot_with_period_prec_round_debug",
        "az_float_cot_with_period",
    ),
    (
        "demo_float_cot_with_period_rational_prec_debug",
        "az_float_cot_with_period_rational",
    ),
    (
        "demo_float_cot_with_period_rational_prec_round_debug",
        "az_float_cot_with_period_rational",
    ),
    ("demo_float_cot_pi_debug", "az_float_cot_pi"),
    ("demo_float_cot_pi_prec_debug", "az_float_cot_pi"),
    ("demo_float_cot_pi_round_debug", "az_float_cot_pi"),
    ("demo_float_cot_pi_prec_round_debug", "az_float_cot_pi"),
    (
        "demo_float_cot_pi_rational_prec_debug",
        "az_float_cot_pi_rational",
    ),
    (
        "demo_float_cot_pi_rational_prec_round_debug",
        "az_float_cot_pi_rational",
    ),
    ("demo_float_atan_debug", "az_float_atan"),
    ("demo_float_atan_ref_debug", "az_float_atan"),
    ("demo_float_atan_assign_debug", "az_float_atan"),
    ("demo_float_atan_prec_debug", "az_float_atan"),
    ("demo_float_atan_round_debug", "az_float_atan"),
    ("demo_float_atan_prec_round_debug", "az_float_atan"),
    (
        "demo_float_atan_rational_prec_debug",
        "az_float_atan_rational",
    ),
    (
        "demo_float_atan_rational_prec_ref_debug",
        "az_float_atan_rational",
    ),
    (
        "demo_float_atan_rational_prec_round_debug",
        "az_float_atan_rational",
    ),
    (
        "demo_float_atan_rational_prec_round_ref_debug",
        "az_float_atan_rational",
    ),
    (
        "demo_float_atan_with_period_debug",
        "az_float_atan_with_period",
    ),
    (
        "demo_float_atan_with_period_prec_debug",
        "az_float_atan_with_period",
    ),
    (
        "demo_float_atan_with_period_round_debug",
        "az_float_atan_with_period",
    ),
    (
        "demo_float_atan_with_period_prec_round_debug",
        "az_float_atan_with_period",
    ),
    (
        "demo_float_atan_with_period_rational_prec_debug",
        "az_float_atan_with_period_rational",
    ),
    (
        "demo_float_atan_with_period_rational_prec_round_debug",
        "az_float_atan_with_period_rational",
    ),
    ("demo_float_atan_pi_debug", "az_float_atan_pi"),
    ("demo_float_atan_pi_prec_debug", "az_float_atan_pi"),
    ("demo_float_atan_pi_round_debug", "az_float_atan_pi"),
    ("demo_float_atan_pi_prec_round_debug", "az_float_atan_pi"),
    (
        "demo_float_atan_pi_rational_prec_debug",
        "az_float_atan_pi_rational",
    ),
    (
        "demo_float_atan_pi_rational_prec_round_debug",
        "az_float_atan_pi_rational",
    ),
    ("demo_float_atan2_debug", "az_float_atan2"),
    ("demo_float_atan2_prec_debug", "az_float_atan2"),
    ("demo_float_atan2_round_debug", "az_float_atan2"),
    ("demo_float_atan2_prec_round_debug", "az_float_atan2"),
    (
        "demo_float_atan2_rational_prec_debug",
        "az_float_atan2_rational",
    ),
    (
        "demo_float_atan2_rational_prec_round_debug",
        "az_float_atan2_rational",
    ),
    (
        "demo_float_atan2_with_period_prec_debug",
        "az_float_atan2_with_period",
    ),
    (
        "demo_float_atan2_with_period_round_debug",
        "az_float_atan2_with_period",
    ),
    (
        "demo_float_atan2_with_period_prec_round_debug",
        "az_float_atan2_with_period",
    ),
    (
        "demo_float_atan2_with_period_rational_prec_debug",
        "az_float_atan2_with_period_rational",
    ),
    (
        "demo_float_atan2_with_period_rational_prec_round_debug",
        "az_float_atan2_with_period_rational",
    ),
    ("demo_float_atan2_pi_prec_debug", "az_float_atan2_pi"),
    ("demo_float_atan2_pi_round_debug", "az_float_atan2_pi"),
    ("demo_float_atan2_pi_prec_round_debug", "az_float_atan2_pi"),
    (
        "demo_float_atan2_pi_rational_prec_round_debug",
        "az_float_atan2_pi_rational",
    ),
    ("demo_float_asin_debug", "az_float_asin"),
    ("demo_float_asin_prec_debug", "az_float_asin"),
    ("demo_float_asin_round_debug", "az_float_asin"),
    ("demo_float_asin_prec_round_debug", "az_float_asin"),
    (
        "demo_float_asin_rational_prec_debug",
        "az_float_asin_rational",
    ),
    (
        "demo_float_asin_rational_prec_round_debug",
        "az_float_asin_rational",
    ),
    (
        "demo_float_asin_with_period_debug",
        "az_float_asin_with_period",
    ),
    (
        "demo_float_asin_with_period_prec_debug",
        "az_float_asin_with_period",
    ),
    (
        "demo_float_asin_with_period_round_debug",
        "az_float_asin_with_period",
    ),
    (
        "demo_float_asin_with_period_prec_round_debug",
        "az_float_asin_with_period",
    ),
    (
        "demo_float_asin_with_period_rational_prec_debug",
        "az_float_asin_with_period_rational",
    ),
    (
        "demo_float_asin_with_period_rational_prec_round_debug",
        "az_float_asin_with_period_rational",
    ),
    ("demo_float_asin_pi_debug", "az_float_asin_pi"),
    ("demo_float_asin_pi_prec_debug", "az_float_asin_pi"),
    ("demo_float_asin_pi_round_debug", "az_float_asin_pi"),
    ("demo_float_asin_pi_prec_round_debug", "az_float_asin_pi"),
    (
        "demo_float_asin_pi_rational_prec_debug",
        "az_float_asin_pi_rational",
    ),
    (
        "demo_float_asin_pi_rational_prec_round_debug",
        "az_float_asin_pi_rational",
    ),
    ("demo_float_acos_debug", "az_float_acos"),
    ("demo_float_acos_prec_debug", "az_float_acos"),
    ("demo_float_acos_round_debug", "az_float_acos"),
    ("demo_float_acos_prec_round_debug", "az_float_acos"),
    (
        "demo_float_acos_rational_prec_debug",
        "az_float_acos_rational",
    ),
    (
        "demo_float_acos_rational_prec_round_debug",
        "az_float_acos_rational",
    ),
    (
        "demo_float_acos_with_period_debug",
        "az_float_acos_with_period",
    ),
    (
        "demo_float_acos_with_period_prec_debug",
        "az_float_acos_with_period",
    ),
    (
        "demo_float_acos_with_period_round_debug",
        "az_float_acos_with_period",
    ),
    (
        "demo_float_acos_with_period_prec_round_debug",
        "az_float_acos_with_period",
    ),
    (
        "demo_float_acos_with_period_rational_prec_debug",
        "az_float_acos_with_period_rational",
    ),
    (
        "demo_float_acos_with_period_rational_prec_round_debug",
        "az_float_acos_with_period_rational",
    ),
    ("demo_float_acos_pi_debug", "az_float_acos_pi"),
    ("demo_float_acos_pi_prec_debug", "az_float_acos_pi"),
    ("demo_float_acos_pi_round_debug", "az_float_acos_pi"),
    ("demo_float_acos_pi_prec_round_debug", "az_float_acos_pi"),
    (
        "demo_float_acos_pi_rational_prec_debug",
        "az_float_acos_pi_rational",
    ),
    (
        "demo_float_acos_pi_rational_prec_round_debug",
        "az_float_acos_pi_rational",
    ),
    ("demo_float_asec_debug", "az_float_asec"),
    ("demo_float_asec_prec_debug", "az_float_asec"),
    ("demo_float_asec_round_debug", "az_float_asec"),
    ("demo_float_asec_prec_round_debug", "az_float_asec"),
    (
        "demo_float_asec_rational_prec_debug",
        "az_float_asec_rational",
    ),
    (
        "demo_float_asec_rational_prec_round_debug",
        "az_float_asec_rational",
    ),
    (
        "demo_float_asec_with_period_debug",
        "az_float_asec_with_period",
    ),
    (
        "demo_float_asec_with_period_prec_debug",
        "az_float_asec_with_period",
    ),
    (
        "demo_float_asec_with_period_round_debug",
        "az_float_asec_with_period",
    ),
    (
        "demo_float_asec_with_period_prec_round_debug",
        "az_float_asec_with_period",
    ),
    (
        "demo_float_asec_with_period_rational_prec_debug",
        "az_float_asec_with_period_rational",
    ),
    (
        "demo_float_asec_with_period_rational_prec_round_debug",
        "az_float_asec_with_period_rational",
    ),
    ("demo_float_asec_pi_debug", "az_float_asec_pi"),
    ("demo_float_asec_pi_prec_debug", "az_float_asec_pi"),
    ("demo_float_asec_pi_round_debug", "az_float_asec_pi"),
    ("demo_float_asec_pi_prec_round_debug", "az_float_asec_pi"),
    (
        "demo_float_asec_pi_rational_prec_debug",
        "az_float_asec_pi_rational",
    ),
    (
        "demo_float_asec_pi_rational_prec_round_debug",
        "az_float_asec_pi_rational",
    ),
    ("demo_float_acsc_debug", "az_float_acsc"),
    ("demo_float_acsc_prec_debug", "az_float_acsc"),
    ("demo_float_acsc_round_debug", "az_float_acsc"),
    ("demo_float_acsc_prec_round_debug", "az_float_acsc"),
    (
        "demo_float_acsc_rational_prec_debug",
        "az_float_acsc_rational",
    ),
    (
        "demo_float_acsc_rational_prec_round_debug",
        "az_float_acsc_rational",
    ),
    (
        "demo_float_acsc_with_period_debug",
        "az_float_acsc_with_period",
    ),
    (
        "demo_float_acsc_with_period_prec_debug",
        "az_float_acsc_with_period",
    ),
    (
        "demo_float_acsc_with_period_round_debug",
        "az_float_acsc_with_period",
    ),
    (
        "demo_float_acsc_with_period_prec_round_debug",
        "az_float_acsc_with_period",
    ),
    (
        "demo_float_acsc_with_period_rational_prec_debug",
        "az_float_acsc_with_period_rational",
    ),
    (
        "demo_float_acsc_with_period_rational_prec_round_debug",
        "az_float_acsc_with_period_rational",
    ),
    ("demo_float_acsc_pi_debug", "az_float_acsc_pi"),
    ("demo_float_acsc_pi_prec_debug", "az_float_acsc_pi"),
    ("demo_float_acsc_pi_round_debug", "az_float_acsc_pi"),
    ("demo_float_acsc_pi_prec_round_debug", "az_float_acsc_pi"),
    (
        "demo_float_acsc_pi_rational_prec_debug",
        "az_float_acsc_pi_rational",
    ),
    (
        "demo_float_acsc_pi_rational_prec_round_debug",
        "az_float_acsc_pi_rational",
    ),
    ("demo_float_acot_debug", "az_float_acot"),
    ("demo_float_acot_prec_debug", "az_float_acot"),
    ("demo_float_acot_round_debug", "az_float_acot"),
    ("demo_float_acot_prec_round_debug", "az_float_acot"),
    (
        "demo_float_acot_rational_prec_debug",
        "az_float_acot_rational",
    ),
    (
        "demo_float_acot_rational_prec_round_debug",
        "az_float_acot_rational",
    ),
    (
        "demo_float_acot_with_period_debug",
        "az_float_acot_with_period",
    ),
    (
        "demo_float_acot_with_period_prec_debug",
        "az_float_acot_with_period",
    ),
    (
        "demo_float_acot_with_period_round_debug",
        "az_float_acot_with_period",
    ),
    (
        "demo_float_acot_with_period_prec_round_debug",
        "az_float_acot_with_period",
    ),
    (
        "demo_float_acot_with_period_rational_prec_debug",
        "az_float_acot_with_period_rational",
    ),
    (
        "demo_float_acot_with_period_rational_prec_round_debug",
        "az_float_acot_with_period_rational",
    ),
    ("demo_float_acot_pi_debug", "az_float_acot_pi"),
    ("demo_float_acot_pi_prec_debug", "az_float_acot_pi"),
    ("demo_float_acot_pi_round_debug", "az_float_acot_pi"),
    ("demo_float_acot_pi_prec_round_debug", "az_float_acot_pi"),
    (
        "demo_float_acot_pi_rational_prec_debug",
        "az_float_acot_pi_rational",
    ),
    (
        "demo_float_acot_pi_rational_prec_round_debug",
        "az_float_acot_pi_rational",
    ),
    ("demo_float_sinh_debug", "az_float_sinh"),
    ("demo_float_sinh_ref_debug", "az_float_sinh"),
    ("demo_float_sinh_assign_debug", "az_float_sinh"),
    ("demo_float_sinh_prec_debug", "az_float_sinh"),
    ("demo_float_sinh_round_debug", "az_float_sinh"),
    ("demo_float_sinh_prec_round_debug", "az_float_sinh"),
    (
        "demo_float_sinh_rational_prec_debug",
        "az_float_sinh_rational",
    ),
    (
        "demo_float_sinh_rational_prec_ref_debug",
        "az_float_sinh_rational",
    ),
    (
        "demo_float_sinh_rational_prec_round_debug",
        "az_float_sinh_rational",
    ),
    (
        "demo_float_sinh_rational_prec_round_ref_debug",
        "az_float_sinh_rational",
    ),
    ("demo_float_cosh_debug", "az_float_cosh"),
    ("demo_float_cosh_ref_debug", "az_float_cosh"),
    ("demo_float_cosh_assign_debug", "az_float_cosh"),
    ("demo_float_cosh_prec_debug", "az_float_cosh"),
    ("demo_float_cosh_round_debug", "az_float_cosh"),
    ("demo_float_cosh_prec_round_debug", "az_float_cosh"),
    (
        "demo_float_cosh_rational_prec_debug",
        "az_float_cosh_rational",
    ),
    (
        "demo_float_cosh_rational_prec_ref_debug",
        "az_float_cosh_rational",
    ),
    (
        "demo_float_cosh_rational_prec_round_debug",
        "az_float_cosh_rational",
    ),
    (
        "demo_float_cosh_rational_prec_round_ref_debug",
        "az_float_cosh_rational",
    ),
    ("demo_float_sinh_cosh_debug", "az_float_sinh_cosh"),
    ("demo_float_sinh_cosh_prec_debug", "az_float_sinh_cosh"),
    ("demo_float_sinh_cosh_round_debug", "az_float_sinh_cosh"),
    (
        "demo_float_sinh_cosh_prec_round_debug",
        "az_float_sinh_cosh",
    ),
    (
        "demo_float_sinh_cosh_rational_prec_round_debug",
        "az_float_sinh_cosh_rational",
    ),
    (
        "demo_float_sinh_cosh_rational_prec_debug",
        "az_float_sinh_cosh_rational",
    ),
    ("demo_float_tanh_debug", "az_float_tanh"),
    ("demo_float_tanh_extreme_debug", "az_float_tanh"),
    ("demo_float_tanh_ref_debug", "az_float_tanh"),
    ("demo_float_tanh_assign_debug", "az_float_tanh"),
    ("demo_float_tanh_prec_debug", "az_float_tanh"),
    ("demo_float_tanh_round_debug", "az_float_tanh"),
    ("demo_float_tanh_prec_round_debug", "az_float_tanh"),
    (
        "demo_float_tanh_rational_prec_debug",
        "az_float_tanh_rational",
    ),
    (
        "demo_float_tanh_rational_prec_ref_debug",
        "az_float_tanh_rational",
    ),
    (
        "demo_float_tanh_rational_prec_round_debug",
        "az_float_tanh_rational",
    ),
    (
        "demo_float_tanh_rational_prec_round_ref_debug",
        "az_float_tanh_rational",
    ),
    ("demo_float_sech_debug", "az_float_sech"),
    ("demo_float_sech_ref_debug", "az_float_sech"),
    ("demo_float_sech_assign_debug", "az_float_sech"),
    ("demo_float_sech_prec_debug", "az_float_sech"),
    ("demo_float_sech_round_debug", "az_float_sech"),
    ("demo_float_sech_prec_round_debug", "az_float_sech"),
    (
        "demo_float_sech_rational_prec_debug",
        "az_float_sech_rational",
    ),
    (
        "demo_float_sech_rational_prec_ref_debug",
        "az_float_sech_rational",
    ),
    (
        "demo_float_sech_rational_prec_round_debug",
        "az_float_sech_rational",
    ),
    (
        "demo_float_sech_rational_prec_round_ref_debug",
        "az_float_sech_rational",
    ),
    ("demo_float_csch_debug", "az_float_csch"),
    ("demo_float_csch_ref_debug", "az_float_csch"),
    ("demo_float_csch_assign_debug", "az_float_csch"),
    ("demo_float_csch_prec_debug", "az_float_csch"),
    ("demo_float_csch_round_debug", "az_float_csch"),
    ("demo_float_csch_prec_round_debug", "az_float_csch"),
    (
        "demo_float_csch_rational_prec_debug",
        "az_float_csch_rational",
    ),
    (
        "demo_float_csch_rational_prec_ref_debug",
        "az_float_csch_rational",
    ),
    (
        "demo_float_csch_rational_prec_round_debug",
        "az_float_csch_rational",
    ),
    (
        "demo_float_csch_rational_prec_round_ref_debug",
        "az_float_csch_rational",
    ),
    ("demo_float_coth_debug", "az_float_coth"),
    ("demo_float_coth_extreme_debug", "az_float_coth"),
    ("demo_float_coth_ref_debug", "az_float_coth"),
    ("demo_float_coth_assign_debug", "az_float_coth"),
    ("demo_float_coth_prec_debug", "az_float_coth"),
    ("demo_float_coth_round_debug", "az_float_coth"),
    ("demo_float_coth_prec_round_debug", "az_float_coth"),
    (
        "demo_float_coth_rational_prec_debug",
        "az_float_coth_rational",
    ),
    (
        "demo_float_coth_rational_prec_ref_debug",
        "az_float_coth_rational",
    ),
    (
        "demo_float_coth_rational_prec_round_debug",
        "az_float_coth_rational",
    ),
    (
        "demo_float_coth_rational_prec_round_ref_debug",
        "az_float_coth_rational",
    ),
    ("demo_float_asinh_debug", "az_float_asinh"),
    ("demo_float_asinh_extreme_debug", "az_float_asinh"),
    ("demo_float_asinh_ref_debug", "az_float_asinh"),
    ("demo_float_asinh_assign_debug", "az_float_asinh"),
    ("demo_float_asinh_prec_debug", "az_float_asinh"),
    ("demo_float_asinh_round_debug", "az_float_asinh"),
    ("demo_float_asinh_prec_round_debug", "az_float_asinh"),
    (
        "demo_float_asinh_rational_prec_debug",
        "az_float_asinh_rational",
    ),
    (
        "demo_float_asinh_rational_prec_ref_debug",
        "az_float_asinh_rational",
    ),
    (
        "demo_float_asinh_rational_prec_round_debug",
        "az_float_asinh_rational",
    ),
    (
        "demo_float_asinh_rational_prec_round_ref_debug",
        "az_float_asinh_rational",
    ),
    ("demo_float_acosh_debug", "az_float_acosh"),
    ("demo_float_acosh_extreme_debug", "az_float_acosh"),
    ("demo_float_acosh_ref_debug", "az_float_acosh"),
    ("demo_float_acosh_assign_debug", "az_float_acosh"),
    ("demo_float_acosh_prec_debug", "az_float_acosh"),
    ("demo_float_acosh_round_debug", "az_float_acosh"),
    ("demo_float_acosh_prec_round_debug", "az_float_acosh"),
    (
        "demo_float_acosh_rational_prec_debug",
        "az_float_acosh_rational",
    ),
    (
        "demo_float_acosh_rational_prec_ref_debug",
        "az_float_acosh_rational",
    ),
    (
        "demo_float_acosh_rational_prec_round_debug",
        "az_float_acosh_rational",
    ),
    (
        "demo_float_acosh_rational_prec_round_ref_debug",
        "az_float_acosh_rational",
    ),
    ("demo_float_atanh_debug", "az_float_atanh"),
    ("demo_float_atanh_extreme_debug", "az_float_atanh"),
    ("demo_float_atanh_ref_debug", "az_float_atanh"),
    ("demo_float_atanh_assign_debug", "az_float_atanh"),
    ("demo_float_atanh_prec_debug", "az_float_atanh"),
    ("demo_float_atanh_round_debug", "az_float_atanh"),
    ("demo_float_atanh_prec_round_debug", "az_float_atanh"),
    (
        "demo_float_atanh_rational_prec_debug",
        "az_float_atanh_rational",
    ),
    (
        "demo_float_atanh_rational_prec_ref_debug",
        "az_float_atanh_rational",
    ),
    (
        "demo_float_atanh_rational_prec_round_debug",
        "az_float_atanh_rational",
    ),
    (
        "demo_float_atanh_rational_prec_round_ref_debug",
        "az_float_atanh_rational",
    ),
    ("demo_float_asech_debug", "az_float_asech"),
    ("demo_float_asech_extreme_debug", "az_float_asech"),
    ("demo_float_asech_ref_debug", "az_float_asech"),
    ("demo_float_asech_assign_debug", "az_float_asech"),
    ("demo_float_asech_prec_debug", "az_float_asech"),
    ("demo_float_asech_round_debug", "az_float_asech"),
    ("demo_float_asech_prec_round_debug", "az_float_asech"),
    (
        "demo_float_asech_rational_prec_debug",
        "az_float_asech_rational",
    ),
    (
        "demo_float_asech_rational_prec_ref_debug",
        "az_float_asech_rational",
    ),
    (
        "demo_float_asech_rational_prec_round_debug",
        "az_float_asech_rational",
    ),
    (
        "demo_float_asech_rational_prec_round_ref_debug",
        "az_float_asech_rational",
    ),
    ("demo_float_acsch_debug", "az_float_acsch"),
    ("demo_float_acsch_extreme_debug", "az_float_acsch"),
    ("demo_float_acsch_ref_debug", "az_float_acsch"),
    ("demo_float_acsch_assign_debug", "az_float_acsch"),
    ("demo_float_acsch_prec_debug", "az_float_acsch"),
    ("demo_float_acsch_round_debug", "az_float_acsch"),
    ("demo_float_acsch_prec_round_debug", "az_float_acsch"),
    (
        "demo_float_acsch_rational_prec_debug",
        "az_float_acsch_rational",
    ),
    (
        "demo_float_acsch_rational_prec_ref_debug",
        "az_float_acsch_rational",
    ),
    (
        "demo_float_acsch_rational_prec_round_debug",
        "az_float_acsch_rational",
    ),
    (
        "demo_float_acsch_rational_prec_round_ref_debug",
        "az_float_acsch_rational",
    ),
    ("demo_float_acoth_debug", "az_float_acoth"),
    ("demo_float_acoth_extreme_debug", "az_float_acoth"),
    ("demo_float_acoth_ref_debug", "az_float_acoth"),
    ("demo_float_acoth_assign_debug", "az_float_acoth"),
    ("demo_float_acoth_prec_debug", "az_float_acoth"),
    ("demo_float_acoth_round_debug", "az_float_acoth"),
    ("demo_float_acoth_prec_round_debug", "az_float_acoth"),
    (
        "demo_float_acoth_rational_prec_debug",
        "az_float_acoth_rational",
    ),
    (
        "demo_float_acoth_rational_prec_ref_debug",
        "az_float_acoth_rational",
    ),
    (
        "demo_float_acoth_rational_prec_round_debug",
        "az_float_acoth_rational",
    ),
    (
        "demo_float_acoth_rational_prec_round_ref_debug",
        "az_float_acoth_rational",
    ),
];

// The line limit for the Natural APR-CL demo on primes, whose lines are slow for Azurite to check.
const AZURITE_APRCL_PRIMES_LIMIT: usize = 1000;

// The line limit for the RationalMatrix minimal polynomial demos, whose lines are slow to check.
const FMPQ_MAT_MINPOLY_LIMIT: usize = 1000;

// The input limit for the Natural sum_of_squares_count demo, which prints 11 lines per input and
// has no special_random mode. Azurite counts representations with a table up to n, about n k
// sqrt(n) operations per line, so the exhaustive inputs, whose n grows with the input number, are
// checked only while n stays below 1000 (about 20 seconds).
const AZURITE_SUM_OF_SQUARES_COUNT_LIMIT: usize = 1000;

// Float demos whose extreme inputs make each line slow on Malachite's side (about a tenth of a
// second per line for the sums and differences, a fiftieth for the `_round` products and
// quotients), checked on fewer lines.
const AZURITE_FLOAT_SLOW_LIMIT: usize = 300;

const AZURITE_FLOAT_STAGES_SLOW: &[(&str, &str)] = &[
    (
        "demo_float_add_rational_extreme_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_extreme_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_round_extreme_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_add_rational_prec_round_extreme_debug",
        "az_float_add_rational",
    ),
    (
        "demo_rational_add_float_extreme_debug",
        "az_float_add_rational",
    ),
    (
        "demo_float_sub_rational_extreme_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_extreme_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_round_extreme_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_sub_rational_prec_round_extreme_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_rational_sub_float_extreme_debug",
        "az_float_sub_rational",
    ),
    (
        "demo_float_mul_rational_round_extreme_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_mul_rational_prec_round_extreme_debug",
        "az_float_mul_rational",
    ),
    (
        "demo_float_div_rational_round_extreme_debug",
        "az_float_div_rational",
    ),
    (
        "demo_float_div_rational_prec_round_extreme_debug",
        "az_float_div_rational",
    ),
    (
        "demo_rational_div_float_round_extreme_debug",
        "az_float_div_rational",
    ),
    (
        "demo_rational_div_float_prec_round_extreme_debug",
        "az_float_div_rational",
    ),
];

// The Float demos whose generators have no `special_random` mode.
const AZURITE_FLOAT_STAGES_NO_SPECIAL: &[(&str, &str)] = &[
    (
        "demo_float_power_of_2_prec_round_debug",
        "az_float_power_of_2",
    ),
    ("demo_float_power_of_2_prec_debug", "az_float_power_of_2"),
    ("demo_float_power_of_2_u64_debug", "az_float_power_of_2"),
    ("demo_float_power_of_2_i64_debug", "az_float_power_of_2"),
    (
        "demo_float_min_positive_value_prec_debug",
        "az_float_constant",
    ),
    (
        "demo_float_max_finite_value_with_prec_debug",
        "az_float_constant",
    ),
    ("demo_float_one_prec_debug", "az_float_constant"),
    ("demo_float_two_prec_debug", "az_float_constant"),
    (
        "demo_float_sqrt_2_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_2_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_3_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_3_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_5_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_5_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_2_over_2_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_2_over_2_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_3_over_3_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_3_over_3_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_5_over_5_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_5_over_5_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_phi_prec_round_debug",
        "az_float_irrational_constant",
    ),
    ("demo_float_phi_prec_debug", "az_float_irrational_constant"),
    (
        "demo_float_prime_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_prime_constant_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_prouhet_thue_morse_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_prouhet_thue_morse_constant_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_ln_2_prec_round_debug",
        "az_float_irrational_constant",
    ),
    ("demo_float_ln_2_prec_debug", "az_float_irrational_constant"),
    (
        "demo_float_log_2_e_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_log_2_e_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_ln_10_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_ln_10_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_log_10_e_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_log_10_e_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_log_2_10_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_log_2_10_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_log_10_2_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_log_10_2_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_prec_round_debug",
        "az_float_irrational_constant",
    ),
    ("demo_float_pi_prec_debug", "az_float_irrational_constant"),
    (
        "demo_float_tau_prec_round_debug",
        "az_float_irrational_constant",
    ),
    ("demo_float_tau_prec_debug", "az_float_irrational_constant"),
    (
        "demo_float_e_prec_round_debug",
        "az_float_irrational_constant",
    ),
    ("demo_float_e_prec_debug", "az_float_irrational_constant"),
    (
        "demo_float_gauss_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_gauss_constant_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_lemniscate_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_lemniscate_constant_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_2_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_2_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_3_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_3_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_4_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_4_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_6_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_6_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_8_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_pi_over_8_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_one_over_pi_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_one_over_pi_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_two_over_pi_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_two_over_pi_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_pi_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_sqrt_pi_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_one_over_sqrt_pi_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_one_over_sqrt_pi_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_two_over_sqrt_pi_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_two_over_sqrt_pi_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_one_over_sqrt_tau_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_one_over_sqrt_tau_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_gelfonds_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_gelfonds_constant_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_ramanujans_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_ramanujans_constant_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_gelfond_schneider_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_gelfond_schneider_constant_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_eulers_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_eulers_constant_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_cbrt_2_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_cbrt_2_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_dottie_number_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_dottie_number_prec_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_catalans_constant_prec_round_debug",
        "az_float_irrational_constant",
    ),
    (
        "demo_float_catalans_constant_prec_debug",
        "az_float_irrational_constant",
    ),
];

// The number of lines of each complex demo that are checked against Azurite: there are over a
// thousand demos, and the results have at least two parts.
const AZURITE_COMPLEX_LIMIT: usize = 1000;

// The same for the powers, the exponential, and the functions that are computed in pairs, which
// take up to a hundredth of a second per line.
const AZURITE_COMPLEX_SLOW_LIMIT: usize = 100;

// The same for the powers with one `GaussianRational` operand: if the exponent is large, Azurite
// may take minutes for a line.
const AZURITE_COMPLEX_RATIONAL_POWER_LIMIT: usize = 40;

// The ComplexFloat and ComplexBigExponentFloat demos checked against Azurite. One oracle mode for
// each type reads the lines of all its operations, and another one those of the comparisons.
const AZURITE_COMPLEX_STAGES: &[(&str, &str)] = &[
    (
        "demo_complex_float_abs_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_abs_squared_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_add_complex_float_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_add_complex_float_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_add_complex_float_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_add_complex_float_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_gaussian_rational_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_val_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_val_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_val_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_ref_val_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_ref_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_ref_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_ref_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_assign_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_assign_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_assign_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_val_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_assign_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_val_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_val_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_val_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_ref_val_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_ref_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_assign_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_val_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_val_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_val_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_ref_val_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_ref_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_ref_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_ref_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_assign_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_assign_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_add_mul_gaussian_rational_round_assign_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_conjugate_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_conjugate_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_conjugate_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_gaussian_rational_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_i_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_i_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_div_i_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_div_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_mul_complex_float_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_mul_complex_float_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_mul_complex_float_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_mul_complex_float_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_gaussian_rational_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_i_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_i_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_i_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_i_pow_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_i_pow_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_mul_i_pow_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_neg_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_neg_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_neg_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_s_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_u_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_reciprocal_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_unsigned_ref_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_assign_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_signed_ref_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_assign_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_round_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_round_ref_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_round_assign_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_round_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_round_ref_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_round_assign_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_round_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_round_ref_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_round_assign_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_round_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_round_ref_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_round_assign_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_ref_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_assign_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_ref_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shl_prec_assign_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_unsigned_ref_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_assign_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_signed_ref_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_assign_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_round_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_round_ref_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_round_assign_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_round_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_round_ref_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_round_assign_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_round_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_round_ref_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_round_assign_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_round_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_round_ref_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_round_assign_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_ref_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_assign_unsigned_debug_u64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_ref_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_shr_prec_assign_signed_debug_i64",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sqrt_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_square_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_sub_complex_float_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_sub_complex_float_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_sub_complex_float_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_gaussian_rational_sub_complex_float_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_gaussian_rational_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_val_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_val_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_val_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_ref_val_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_ref_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_ref_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_ref_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_assign_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_assign_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_assign_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_val_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_val_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_val_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_ref_val_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_ref_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_ref_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_ref_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_assign_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_assign_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_round_assign_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_val_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_val_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_val_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_ref_val_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_ref_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_ref_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_ref_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_assign_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_assign_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_prec_assign_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_val_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_val_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_val_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_ref_val_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_ref_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_ref_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_ref_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_assign_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_assign_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sub_mul_gaussian_rational_round_assign_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_set_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_complex_float_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_complex_float_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_set_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_complex_float_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_complex_float_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_eq_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_eq_abs_gaussian_integer_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_gaussian_integer_eq_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_eq_abs_gaussian_rational_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_gaussian_rational_eq_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_eq_abs_integer_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_integer_eq_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_eq_abs_natural_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_natural_eq_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_eq_abs_unsigned_debug_u64",
        "az_complex_float_comparison",
    ),
    (
        "demo_unsigned_eq_abs_complex_float_debug_u64",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_eq_abs_signed_debug_i64",
        "az_complex_float_comparison",
    ),
    (
        "demo_signed_eq_abs_complex_float_debug_i64",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_eq_abs_rational_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_rational_eq_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_cmp_abs_gaussian_integer_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_cmp_abs_gaussian_rational_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_cmp_abs_integer_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_integer_partial_cmp_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_cmp_abs_natural_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_natural_partial_cmp_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_cmp_abs_unsigned_debug_u64",
        "az_complex_float_comparison",
    ),
    (
        "demo_unsigned_partial_cmp_abs_complex_float_debug_u64",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_cmp_abs_signed_debug_i64",
        "az_complex_float_comparison",
    ),
    (
        "demo_signed_partial_cmp_abs_complex_float_debug_i64",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_cmp_abs_rational_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_rational_partial_cmp_abs_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_eq_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_float_partial_eq_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_eq_gaussian_integer_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_gaussian_integer_partial_eq_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_eq_gaussian_rational_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_gaussian_rational_partial_eq_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_eq_integer_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_integer_partial_eq_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_eq_natural_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_natural_partial_eq_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_eq_unsigned_debug_u64",
        "az_complex_float_comparison",
    ),
    (
        "demo_unsigned_partial_eq_complex_float_debug_u64",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_eq_signed_debug_i64",
        "az_complex_float_comparison",
    ),
    (
        "demo_signed_partial_eq_complex_float_debug_i64",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_partial_eq_rational_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_rational_partial_eq_complex_float_debug",
        "az_complex_float_comparison",
    ),
    (
        "demo_complex_float_from_gaussian_integer_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_gaussian_integer_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_gaussian_integer_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_gaussian_integer_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_1_plus_x_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_ln_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_with_period_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_arg_pi_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_with_period_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_from_polar_form_pi_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_with_period_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_polar_form_pi_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_squared_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_squared_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_squared_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_squared_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_squared_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_squared_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_abs_squared_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_gaussian_rational_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_val_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_val_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_val_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_ref_val_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_ref_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_ref_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_ref_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_assign_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_assign_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_round_assign_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_val_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_val_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_val_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_ref_val_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_ref_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_ref_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_ref_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_assign_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_assign_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_add_mul_gaussian_rational_prec_assign_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_conjugate_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_conjugate_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_conjugate_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_gaussian_rational_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_i_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_i_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_div_i_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_div_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_div_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_div_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_div_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_div_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_div_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_div_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_div_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_gaussian_rational_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_i_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_i_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_i_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_i_pow_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_i_pow_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_mul_i_pow_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_neg_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_neg_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_neg_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_s_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_s_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_s_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_s_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_s_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_s_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_u_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_reciprocal_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_reciprocal_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_reciprocal_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_reciprocal_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_reciprocal_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_reciprocal_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shl_unsigned_debug_u64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shl_unsigned_ref_debug_u64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shl_assign_unsigned_debug_u64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shl_signed_debug_i64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shl_signed_ref_debug_i64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shl_assign_signed_debug_i64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shr_unsigned_debug_u64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shr_unsigned_ref_debug_u64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shr_assign_unsigned_debug_u64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shr_signed_debug_i64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shr_signed_ref_debug_i64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_shr_assign_signed_debug_i64",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sqrt_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_square_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_gaussian_rational_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_val_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_val_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_val_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_ref_val_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_ref_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_ref_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_ref_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_assign_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_assign_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_round_assign_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_val_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_val_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_val_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_ref_val_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_ref_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_ref_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_ref_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_assign_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_assign_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sub_mul_gaussian_rational_prec_assign_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_round_to_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_round_to_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_round_to_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_round_to_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_round_to_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_round_to_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_eq_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_eq_abs_gaussian_integer_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_gaussian_integer_eq_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_eq_abs_gaussian_rational_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_gaussian_rational_eq_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_eq_abs_integer_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_integer_eq_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_eq_abs_natural_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_natural_eq_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_eq_abs_unsigned_debug_u64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_unsigned_eq_abs_complex_big_exponent_float_debug_u64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_eq_abs_signed_debug_i64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_signed_eq_abs_complex_big_exponent_float_debug_i64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_eq_abs_rational_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_rational_eq_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_cmp_abs_gaussian_integer_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_gaussian_integer_partial_cmp_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_cmp_abs_gaussian_rational_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_gaussian_rational_partial_cmp_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_cmp_abs_integer_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_integer_partial_cmp_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_cmp_abs_natural_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_natural_partial_cmp_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_cmp_abs_unsigned_debug_u64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_unsigned_partial_cmp_abs_complex_big_exponent_float_debug_u64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_cmp_abs_signed_debug_i64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_signed_partial_cmp_abs_complex_big_exponent_float_debug_i64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_cmp_abs_rational_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_rational_partial_cmp_abs_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_eq_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_big_exponent_float_partial_eq_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_eq_gaussian_integer_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_gaussian_integer_partial_eq_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_eq_gaussian_rational_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_gaussian_rational_partial_eq_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_eq_integer_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_integer_partial_eq_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_eq_natural_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_natural_partial_eq_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_eq_unsigned_debug_u64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_unsigned_partial_eq_complex_big_exponent_float_debug_u64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_eq_signed_debug_i64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_signed_partial_eq_complex_big_exponent_float_debug_i64",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_partial_eq_rational_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_rational_partial_eq_complex_big_exponent_float_debug",
        "az_complex_big_exponent_float_comparison",
    ),
    (
        "demo_complex_big_exponent_float_from_gaussian_integer_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_gaussian_integer_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_gaussian_integer_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_gaussian_integer_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_1_plus_x_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_ln_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_with_period_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_with_period_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_with_period_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_with_period_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_pi_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_pi_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_pi_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_pi_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_with_period_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_with_period_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_with_period_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_with_period_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_pi_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_pi_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_pi_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_pi_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_with_period_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_with_period_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_with_period_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_with_period_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_pi_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_pi_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_pi_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_pi_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
];

const AZURITE_COMPLEX_STAGES_SLOW: &[(&str, &str)] = &[
    (
        "demo_complex_float_gaussian_rational_pow_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_integer_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_exp_x_minus_1_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cos_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sin_cos_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cosh_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sinh_cosh_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tan_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tanh_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sech_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csch_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_coth_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cbrt_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_u_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_root_s_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_compound_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asin_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acos_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atan_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asinh_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acosh_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_atanh_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsc_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asec_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acot_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acsch_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_asech_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_acoth_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_lambert_w_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_wright_omega_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gudermannian_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_inverse_gudermannian_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_tree_t_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_agm_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_with_period_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cis_pi_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_sec_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_csc_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_gaussian_rational_prec_round_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_cot_gaussian_rational_prec_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_integer_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_exp_x_minus_1_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cos_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sin_cos_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cosh_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sinh_cosh_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tan_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tanh_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sech_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csch_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_coth_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cbrt_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_u_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_root_s_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_compound_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asin_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acos_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atan_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asinh_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acosh_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_atanh_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsc_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asec_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acot_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acsch_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_asech_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_acoth_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_with_period_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_with_period_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_with_period_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_with_period_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_pi_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_pi_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_pi_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_pi_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_lambert_w_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_wright_omega_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gudermannian_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_inverse_gudermannian_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_tree_t_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_agm_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_with_period_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_with_period_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_with_period_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_with_period_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_pi_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_pi_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_pi_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cis_pi_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_sec_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_csc_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_gaussian_rational_prec_round_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_cot_gaussian_rational_prec_ref_debug",
        "az_complex_big_exponent_float",
    ),
];

const AZURITE_COMPLEX_STAGES_RATIONAL_POWER: &[(&str, &str)] = &[
    (
        "demo_complex_float_gaussian_rational_pow_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_gaussian_rational_pow_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_prec_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_round_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_round_val_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_round_ref_val_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_round_ref_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_round_assign_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_float_pow_gaussian_rational_round_assign_ref_debug",
        "az_complex_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_gaussian_rational_pow_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_round_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_round_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_round_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_round_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_round_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_round_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_val_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_ref_val_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_ref_ref_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_assign_debug",
        "az_complex_big_exponent_float",
    ),
    (
        "demo_complex_big_exponent_float_pow_gaussian_rational_prec_assign_ref_debug",
        "az_complex_big_exponent_float",
    ),
];

// The BigExponentFloat demos checked against Azurite, read by the oracle's
// `az_big_exponent_float_*` modes; each `_debug` twin prints exact hex.
const AZURITE_BIG_EXPONENT_FLOAT_STAGES: &[(&str, &str)] = &[
    (
        "demo_big_exponent_float_sum_debug",
        "az_big_exponent_float_sum",
    ),
    (
        "demo_big_exponent_float_sum_prec_debug",
        "az_big_exponent_float_sum",
    ),
    (
        "demo_big_exponent_float_sum_prec_round_debug",
        "az_big_exponent_float_sum",
    ),
    (
        "demo_big_exponent_float_product_debug",
        "az_big_exponent_float_product",
    ),
    (
        "demo_big_exponent_float_product_prec_debug",
        "az_big_exponent_float_product",
    ),
    (
        "demo_big_exponent_float_product_prec_round_debug",
        "az_big_exponent_float_product",
    ),
    (
        "demo_big_exponent_float_add_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_assign_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_assign_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_val_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_ref_val_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_ref_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_assign_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_assign_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_ref_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_ref_val_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_val_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_round_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_round_assign_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_round_assign_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_round_ref_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_round_ref_val_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_add_prec_round_val_ref_debug",
        "az_big_exponent_float_add",
    ),
    (
        "demo_big_exponent_float_sub_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_assign_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_assign_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_val_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_ref_val_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_ref_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_assign_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_assign_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_ref_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_ref_val_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_val_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_round_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_round_assign_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_round_assign_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_round_ref_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_round_ref_val_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_sub_prec_round_val_ref_debug",
        "az_big_exponent_float_sub",
    ),
    (
        "demo_big_exponent_float_add_rational_prec_debug",
        "az_big_exponent_float_add_rational",
    ),
    (
        "demo_big_exponent_float_add_rational_prec_assign_debug",
        "az_big_exponent_float_add_rational",
    ),
    (
        "demo_big_exponent_float_add_rational_prec_assign_ref_debug",
        "az_big_exponent_float_add_rational",
    ),
    (
        "demo_big_exponent_float_add_rational_prec_ref_ref_debug",
        "az_big_exponent_float_add_rational",
    ),
    (
        "demo_big_exponent_float_add_rational_prec_ref_val_debug",
        "az_big_exponent_float_add_rational",
    ),
    (
        "demo_big_exponent_float_add_rational_prec_val_ref_debug",
        "az_big_exponent_float_add_rational",
    ),
    (
        "demo_big_exponent_float_add_rational_prec_round_debug",
        "az_big_exponent_float_add_rational",
    ),
    (
        "demo_big_exponent_float_sub_rational_prec_debug",
        "az_big_exponent_float_sub_rational",
    ),
    (
        "demo_big_exponent_float_sub_rational_prec_assign_debug",
        "az_big_exponent_float_sub_rational",
    ),
    (
        "demo_big_exponent_float_sub_rational_prec_assign_ref_debug",
        "az_big_exponent_float_sub_rational",
    ),
    (
        "demo_big_exponent_float_sub_rational_prec_ref_ref_debug",
        "az_big_exponent_float_sub_rational",
    ),
    (
        "demo_big_exponent_float_sub_rational_prec_ref_val_debug",
        "az_big_exponent_float_sub_rational",
    ),
    (
        "demo_big_exponent_float_sub_rational_prec_val_ref_debug",
        "az_big_exponent_float_sub_rational",
    ),
    (
        "demo_big_exponent_float_sub_rational_prec_round_debug",
        "az_big_exponent_float_sub_rational",
    ),
    (
        "demo_big_exponent_float_mul_rational_prec_debug",
        "az_big_exponent_float_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_rational_prec_assign_debug",
        "az_big_exponent_float_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_rational_prec_assign_ref_debug",
        "az_big_exponent_float_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_rational_prec_ref_ref_debug",
        "az_big_exponent_float_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_rational_prec_ref_val_debug",
        "az_big_exponent_float_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_rational_prec_val_ref_debug",
        "az_big_exponent_float_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_rational_prec_round_debug",
        "az_big_exponent_float_mul_rational",
    ),
    (
        "demo_big_exponent_float_div_rational_prec_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_div_rational_prec_assign_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_div_rational_prec_assign_ref_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_div_rational_prec_ref_ref_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_div_rational_prec_ref_val_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_div_rational_prec_val_ref_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_div_rational_prec_round_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_rational_div_big_exponent_float_prec_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_rational_div_big_exponent_float_prec_round_debug",
        "az_big_exponent_float_div_rational",
    ),
    (
        "demo_big_exponent_float_mul_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_assign_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_assign_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_val_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_ref_val_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_ref_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_assign_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_assign_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_ref_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_ref_val_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_val_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_round_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_round_assign_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_round_assign_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_round_ref_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_round_ref_val_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_mul_prec_round_val_ref_debug",
        "az_big_exponent_float_mul",
    ),
    (
        "demo_big_exponent_float_div_prec_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_assign_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_assign_ref_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_ref_ref_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_ref_val_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_val_ref_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_round_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_round_assign_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_round_assign_ref_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_round_ref_ref_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_round_ref_val_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_div_prec_round_val_ref_debug",
        "az_big_exponent_float_div",
    ),
    (
        "demo_big_exponent_float_square_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_square_assign_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_square_ref_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_square_prec_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_square_prec_assign_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_square_prec_ref_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_square_prec_round_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_square_prec_round_assign_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_square_prec_round_ref_debug",
        "az_big_exponent_float_square",
    ),
    (
        "demo_big_exponent_float_sqrt_prec_debug",
        "az_big_exponent_float_sqrt",
    ),
    (
        "demo_big_exponent_float_sqrt_prec_assign_debug",
        "az_big_exponent_float_sqrt",
    ),
    (
        "demo_big_exponent_float_sqrt_prec_ref_debug",
        "az_big_exponent_float_sqrt",
    ),
    (
        "demo_big_exponent_float_sqrt_prec_round_debug",
        "az_big_exponent_float_sqrt",
    ),
    (
        "demo_big_exponent_float_sqrt_prec_round_assign_debug",
        "az_big_exponent_float_sqrt",
    ),
    (
        "demo_big_exponent_float_sqrt_prec_round_ref_debug",
        "az_big_exponent_float_sqrt",
    ),
    (
        "demo_big_exponent_float_reciprocal_sqrt_prec_debug",
        "az_big_exponent_float_reciprocal_sqrt",
    ),
    (
        "demo_big_exponent_float_reciprocal_sqrt_prec_round_debug",
        "az_big_exponent_float_reciprocal_sqrt",
    ),
    (
        "demo_big_exponent_float_sqrt_rational_prec_debug",
        "az_big_exponent_float_sqrt_rational",
    ),
    (
        "demo_big_exponent_float_sqrt_rational_prec_ref_debug",
        "az_big_exponent_float_sqrt_rational",
    ),
    (
        "demo_big_exponent_float_sqrt_rational_prec_round_debug",
        "az_big_exponent_float_sqrt_rational",
    ),
    (
        "demo_big_exponent_float_reciprocal_sqrt_rational_prec_debug",
        "az_big_exponent_float_reciprocal_sqrt_rational",
    ),
    (
        "demo_big_exponent_float_reciprocal_sqrt_rational_prec_round_debug",
        "az_big_exponent_float_reciprocal_sqrt_rational",
    ),
    (
        "demo_big_exponent_float_agm_prec_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_val_ref_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_ref_val_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_ref_ref_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_assign_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_assign_ref_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_round_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_round_val_ref_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_round_ref_val_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_round_ref_ref_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_round_assign_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_prec_round_assign_ref_debug",
        "az_big_exponent_float_agm",
    ),
    (
        "demo_big_exponent_float_agm_big_exponent_float_rational_prec_debug",
        "az_big_exponent_float_agm_float_rational",
    ),
    (
        "demo_big_exponent_float_agm_big_exponent_float_rational_prec_round_debug",
        "az_big_exponent_float_agm_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_prec_round_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_round_ref_ref_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_round_val_ref_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_round_ref_val_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_round_assign_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_round_assign_ref_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_ref_ref_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_val_ref_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_ref_val_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_assign_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_prec_assign_ref_debug",
        "az_big_exponent_float_hypot",
    ),
    (
        "demo_big_exponent_float_hypot_rational_prec_round_debug",
        "az_big_exponent_float_hypot_rational",
    ),
    (
        "demo_big_exponent_float_hypot_rational_prec_round_val_ref_debug",
        "az_big_exponent_float_hypot_rational",
    ),
    (
        "demo_big_exponent_float_hypot_rational_prec_round_ref_val_debug",
        "az_big_exponent_float_hypot_rational",
    ),
    (
        "demo_big_exponent_float_hypot_rational_prec_round_ref_ref_debug",
        "az_big_exponent_float_hypot_rational",
    ),
    (
        "demo_big_exponent_float_hypot_rational_prec_debug",
        "az_big_exponent_float_hypot_rational",
    ),
    (
        "demo_big_exponent_float_hypot_rational_prec_val_ref_debug",
        "az_big_exponent_float_hypot_rational",
    ),
    (
        "demo_big_exponent_float_hypot_rational_prec_ref_val_debug",
        "az_big_exponent_float_hypot_rational",
    ),
    (
        "demo_big_exponent_float_hypot_rational_prec_ref_ref_debug",
        "az_big_exponent_float_hypot_rational",
    ),
    (
        "demo_big_exponent_float_compound_prec_round_debug",
        "az_big_exponent_float_compound",
    ),
    (
        "demo_big_exponent_float_compound_prec_debug",
        "az_big_exponent_float_compound",
    ),
    (
        "demo_big_exponent_float_compound_rational_prec_round_debug",
        "az_big_exponent_float_compound_rational",
    ),
    (
        "demo_big_exponent_float_compound_rational_prec_round_ref_debug",
        "az_big_exponent_float_compound_rational",
    ),
    (
        "demo_big_exponent_float_compound_rational_prec_debug",
        "az_big_exponent_float_compound_rational",
    ),
    (
        "demo_big_exponent_float_compound_rational_prec_ref_debug",
        "az_big_exponent_float_compound_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_val_ref_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_val_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_ref_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign_ref_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_val_ref_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_val_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_ref_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign_ref_debug",
        "az_big_exponent_float_hypot_float_rational",
    ),
    (
        "demo_big_exponent_float_gudermannian_prec_debug",
        "az_big_exponent_float_gudermannian",
    ),
    (
        "demo_big_exponent_float_gudermannian_prec_round_debug",
        "az_big_exponent_float_gudermannian",
    ),
    (
        "demo_big_exponent_float_gudermannian_rational_prec_debug",
        "az_big_exponent_float_gudermannian_rational",
    ),
    (
        "demo_big_exponent_float_gudermannian_rational_prec_round_debug",
        "az_big_exponent_float_gudermannian_rational",
    ),
    (
        "demo_big_exponent_float_inverse_gudermannian_prec_debug",
        "az_big_exponent_float_inverse_gudermannian",
    ),
    (
        "demo_big_exponent_float_inverse_gudermannian_prec_round_debug",
        "az_big_exponent_float_inverse_gudermannian",
    ),
    (
        "demo_big_exponent_float_inverse_gudermannian_rational_prec_debug",
        "az_big_exponent_float_inverse_gudermannian_rational",
    ),
    (
        "demo_big_exponent_float_inverse_gudermannian_rational_prec_round_debug",
        "az_big_exponent_float_inverse_gudermannian_rational",
    ),
    (
        "demo_big_exponent_float_gamma_prec_debug",
        "az_big_exponent_float_gamma",
    ),
    (
        "demo_big_exponent_float_gamma_prec_round_debug",
        "az_big_exponent_float_gamma",
    ),
    (
        "demo_big_exponent_float_gamma_rational_prec_debug",
        "az_big_exponent_float_gamma_rational",
    ),
    (
        "demo_big_exponent_float_gamma_rational_prec_round_debug",
        "az_big_exponent_float_gamma_rational",
    ),
    (
        "demo_big_exponent_float_reciprocal_gamma_prec_debug",
        "az_big_exponent_float_reciprocal_gamma",
    ),
    (
        "demo_big_exponent_float_reciprocal_gamma_prec_round_debug",
        "az_big_exponent_float_reciprocal_gamma",
    ),
    (
        "demo_big_exponent_float_reciprocal_gamma_rational_prec_debug",
        "az_big_exponent_float_reciprocal_gamma_rational",
    ),
    (
        "demo_big_exponent_float_reciprocal_gamma_rational_prec_round_debug",
        "az_big_exponent_float_reciprocal_gamma_rational",
    ),
    (
        "demo_big_exponent_float_ln_abs_gamma_prec_debug",
        "az_big_exponent_float_ln_abs_gamma",
    ),
    (
        "demo_big_exponent_float_ln_abs_gamma_prec_round_debug",
        "az_big_exponent_float_ln_abs_gamma",
    ),
    (
        "demo_big_exponent_float_ln_abs_gamma_rational_prec_debug",
        "az_big_exponent_float_ln_abs_gamma_rational",
    ),
    (
        "demo_big_exponent_float_ln_abs_gamma_rational_prec_round_debug",
        "az_big_exponent_float_ln_abs_gamma_rational",
    ),
    (
        "demo_big_exponent_float_ln_gamma_prec_debug",
        "az_big_exponent_float_ln_gamma",
    ),
    (
        "demo_big_exponent_float_ln_gamma_prec_round_debug",
        "az_big_exponent_float_ln_gamma",
    ),
    (
        "demo_big_exponent_float_ln_gamma_rational_prec_debug",
        "az_big_exponent_float_ln_gamma_rational",
    ),
    (
        "demo_big_exponent_float_ln_gamma_rational_prec_round_debug",
        "az_big_exponent_float_ln_gamma_rational",
    ),
    (
        "demo_big_exponent_float_lambert_w0_prec_debug",
        "az_big_exponent_float_lambert_w0",
    ),
    (
        "demo_big_exponent_float_lambert_w0_prec_round_debug",
        "az_big_exponent_float_lambert_w0",
    ),
    (
        "demo_big_exponent_float_lambert_w0_rational_prec_debug",
        "az_big_exponent_float_lambert_w0_rational",
    ),
    (
        "demo_big_exponent_float_lambert_w0_rational_prec_round_debug",
        "az_big_exponent_float_lambert_w0_rational",
    ),
    (
        "demo_big_exponent_float_lambert_w_minus_1_prec_debug",
        "az_big_exponent_float_lambert_w_minus_1",
    ),
    (
        "demo_big_exponent_float_lambert_w_minus_1_prec_round_debug",
        "az_big_exponent_float_lambert_w_minus_1",
    ),
    (
        "demo_big_exponent_float_lambert_w_minus_1_rational_prec_debug",
        "az_big_exponent_float_lambert_w_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_lambert_w_minus_1_rational_prec_round_debug",
        "az_big_exponent_float_lambert_w_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_ln_prec_debug",
        "az_big_exponent_float_ln",
    ),
    (
        "demo_big_exponent_float_ln_prec_ref_debug",
        "az_big_exponent_float_ln",
    ),
    (
        "demo_big_exponent_float_ln_prec_assign_debug",
        "az_big_exponent_float_ln",
    ),
    (
        "demo_big_exponent_float_ln_prec_round_debug",
        "az_big_exponent_float_ln",
    ),
    (
        "demo_big_exponent_float_ln_prec_round_ref_debug",
        "az_big_exponent_float_ln",
    ),
    (
        "demo_big_exponent_float_ln_prec_round_assign_debug",
        "az_big_exponent_float_ln",
    ),
    (
        "demo_big_exponent_float_ln_rational_prec_debug",
        "az_big_exponent_float_ln_rational",
    ),
    (
        "demo_big_exponent_float_ln_rational_prec_ref_debug",
        "az_big_exponent_float_ln_rational",
    ),
    (
        "demo_big_exponent_float_ln_rational_prec_round_debug",
        "az_big_exponent_float_ln_rational",
    ),
    (
        "demo_big_exponent_float_ln_unsigned_prec_debug",
        "az_big_exponent_float_ln_rational",
    ),
    (
        "demo_big_exponent_float_ln_unsigned_prec_round_debug",
        "az_big_exponent_float_ln_rational",
    ),
    (
        "demo_big_exponent_float_ln_1_plus_x_prec_debug",
        "az_big_exponent_float_ln_1_plus_x",
    ),
    (
        "demo_big_exponent_float_ln_1_plus_x_prec_ref_debug",
        "az_big_exponent_float_ln_1_plus_x",
    ),
    (
        "demo_big_exponent_float_ln_1_plus_x_prec_assign_debug",
        "az_big_exponent_float_ln_1_plus_x",
    ),
    (
        "demo_big_exponent_float_ln_1_plus_x_prec_round_debug",
        "az_big_exponent_float_ln_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_2_prec_debug",
        "az_big_exponent_float_log_base_2",
    ),
    (
        "demo_big_exponent_float_log_base_2_prec_ref_debug",
        "az_big_exponent_float_log_base_2",
    ),
    (
        "demo_big_exponent_float_log_base_2_prec_assign_debug",
        "az_big_exponent_float_log_base_2",
    ),
    (
        "demo_big_exponent_float_log_base_2_prec_round_debug",
        "az_big_exponent_float_log_base_2",
    ),
    (
        "demo_big_exponent_float_log_base_2_rational_prec_debug",
        "az_big_exponent_float_log_base_2_rational",
    ),
    (
        "demo_big_exponent_float_log_base_2_rational_prec_round_debug",
        "az_big_exponent_float_log_base_2_rational",
    ),
    (
        "demo_big_exponent_float_log_base_2_1_plus_x_prec_debug",
        "az_big_exponent_float_log_base_2_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_2_1_plus_x_prec_round_debug",
        "az_big_exponent_float_log_base_2_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_power_of_2_prec_debug",
        "az_big_exponent_float_log_base_power_of_2",
    ),
    (
        "demo_big_exponent_float_log_base_power_of_2_prec_round_debug",
        "az_big_exponent_float_log_base_power_of_2",
    ),
    (
        "demo_big_exponent_float_log_base_power_of_2_rational_prec_debug",
        "az_big_exponent_float_log_base_power_of_2_rational",
    ),
    (
        "demo_big_exponent_float_log_base_power_of_2_rational_prec_round_debug",
        "az_big_exponent_float_log_base_power_of_2_rational",
    ),
    (
        "demo_big_exponent_float_log_base_power_of_2_1_plus_x_prec_debug",
        "az_big_exponent_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_power_of_2_1_plus_x_prec_round_debug",
        "az_big_exponent_float_log_base_power_of_2_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_prec_debug",
        "az_big_exponent_float_log_base",
    ),
    (
        "demo_big_exponent_float_log_base_prec_ref_debug",
        "az_big_exponent_float_log_base",
    ),
    (
        "demo_big_exponent_float_log_base_prec_assign_debug",
        "az_big_exponent_float_log_base",
    ),
    (
        "demo_big_exponent_float_log_base_prec_round_debug",
        "az_big_exponent_float_log_base",
    ),
    (
        "demo_big_exponent_float_log_base_rational_prec_debug",
        "az_big_exponent_float_log_base_rational",
    ),
    (
        "demo_big_exponent_float_log_base_rational_prec_round_debug",
        "az_big_exponent_float_log_base_rational",
    ),
    (
        "demo_big_exponent_float_log_base_1_plus_x_prec_debug",
        "az_big_exponent_float_log_base_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_1_plus_x_prec_round_debug",
        "az_big_exponent_float_log_base_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_big_exponent_float_base_prec_debug",
        "az_big_exponent_float_log_base_float_base",
    ),
    (
        "demo_big_exponent_float_log_base_big_exponent_float_base_prec_round_debug",
        "az_big_exponent_float_log_base_float_base",
    ),
    (
        "demo_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_debug",
        "az_big_exponent_float_log_base_float_base_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_debug",
        "az_big_exponent_float_log_base_float_base_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_rational_big_exponent_float_base_prec_debug",
        "az_big_exponent_float_log_base_rational_float_base",
    ),
    (
        "demo_big_exponent_float_log_base_rational_big_exponent_float_base_prec_round_debug",
        "az_big_exponent_float_log_base_rational_float_base",
    ),
    (
        "demo_big_exponent_float_log_base_rational_base_prec_debug",
        "az_big_exponent_float_log_base_rational_base",
    ),
    (
        "demo_big_exponent_float_log_base_rational_base_prec_round_debug",
        "az_big_exponent_float_log_base_rational_base",
    ),
    (
        "demo_big_exponent_float_log_base_rational_base_1_plus_x_prec_debug",
        "az_big_exponent_float_log_base_rational_base_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_rational_base_1_plus_x_prec_round_debug",
        "az_big_exponent_float_log_base_rational_base_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_rational_rational_base_prec_debug",
        "az_big_exponent_float_log_base_rational_rational_base",
    ),
    (
        "demo_big_exponent_float_log_base_rational_rational_base_prec_round_debug",
        "az_big_exponent_float_log_base_rational_rational_base",
    ),
    (
        "demo_big_exponent_float_exp_prec_debug",
        "az_big_exponent_float_exp",
    ),
    (
        "demo_big_exponent_float_exp_prec_round_debug",
        "az_big_exponent_float_exp",
    ),
    (
        "demo_big_exponent_float_exp_rational_prec_debug",
        "az_big_exponent_float_exp_rational",
    ),
    (
        "demo_big_exponent_float_exp_rational_prec_ref_debug",
        "az_big_exponent_float_exp_rational",
    ),
    (
        "demo_big_exponent_float_exp_rational_prec_round_debug",
        "az_big_exponent_float_exp_rational",
    ),
    (
        "demo_big_exponent_float_exp_x_minus_1_prec_debug",
        "az_big_exponent_float_exp_x_minus_1",
    ),
    (
        "demo_big_exponent_float_exp_x_minus_1_prec_round_debug",
        "az_big_exponent_float_exp_x_minus_1",
    ),
    (
        "demo_big_exponent_float_exp_x_minus_1_rational_prec_debug",
        "az_big_exponent_float_exp_x_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_exp_x_minus_1_rational_prec_round_debug",
        "az_big_exponent_float_exp_x_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_power_of_2_of_big_exponent_float_prec_debug",
        "az_big_exponent_float_power_of_2_of_float",
    ),
    (
        "demo_big_exponent_float_power_of_2_of_big_exponent_float_prec_round_debug",
        "az_big_exponent_float_power_of_2_of_float",
    ),
    (
        "demo_big_exponent_float_power_of_2_rational_prec_debug",
        "az_big_exponent_float_power_of_2_rational",
    ),
    (
        "demo_big_exponent_float_power_of_2_rational_prec_round_debug",
        "az_big_exponent_float_power_of_2_rational",
    ),
    (
        "demo_big_exponent_float_power_of_2_x_minus_1_prec_debug",
        "az_big_exponent_float_power_of_2_x_minus_1",
    ),
    (
        "demo_big_exponent_float_power_of_2_x_minus_1_prec_round_debug",
        "az_big_exponent_float_power_of_2_x_minus_1",
    ),
    (
        "demo_big_exponent_float_power_of_2_x_minus_1_rational_prec_debug",
        "az_big_exponent_float_power_of_2_x_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_power_of_2_x_minus_1_rational_prec_round_debug",
        "az_big_exponent_float_power_of_2_x_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_tree_t0_prec_debug",
        "az_big_exponent_float_tree_t0",
    ),
    (
        "demo_big_exponent_float_tree_t0_prec_round_debug",
        "az_big_exponent_float_tree_t0",
    ),
    (
        "demo_big_exponent_float_tree_t0_rational_prec_debug",
        "az_big_exponent_float_tree_t0_rational",
    ),
    (
        "demo_big_exponent_float_tree_t0_rational_prec_round_debug",
        "az_big_exponent_float_tree_t0_rational",
    ),
    (
        "demo_big_exponent_float_tree_t_minus_1_prec_debug",
        "az_big_exponent_float_tree_t_minus_1",
    ),
    (
        "demo_big_exponent_float_tree_t_minus_1_prec_round_debug",
        "az_big_exponent_float_tree_t_minus_1",
    ),
    (
        "demo_big_exponent_float_tree_t_minus_1_rational_prec_debug",
        "az_big_exponent_float_tree_t_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_tree_t_minus_1_rational_prec_round_debug",
        "az_big_exponent_float_tree_t_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_wright_omega_prec_debug",
        "az_big_exponent_float_wright_omega",
    ),
    (
        "demo_big_exponent_float_wright_omega_prec_round_debug",
        "az_big_exponent_float_wright_omega",
    ),
    (
        "demo_big_exponent_float_wright_omega_rational_prec_debug",
        "az_big_exponent_float_wright_omega_rational",
    ),
    (
        "demo_big_exponent_float_wright_omega_rational_prec_round_debug",
        "az_big_exponent_float_wright_omega_rational",
    ),
    (
        "demo_big_exponent_float_unsigned_pow_rational_prec_debug",
        "az_big_exponent_float_unsigned_pow_rational",
    ),
    (
        "demo_big_exponent_float_unsigned_pow_rational_prec_round_debug",
        "az_big_exponent_float_unsigned_pow_rational",
    ),
    (
        "demo_big_exponent_float_unsigned_pow_prec_debug",
        "az_big_exponent_float_unsigned_pow",
    ),
    (
        "demo_big_exponent_float_unsigned_pow_prec_round_debug",
        "az_big_exponent_float_unsigned_pow",
    ),
    (
        "demo_big_exponent_float_unsigned_pow_unsigned_prec_debug",
        "az_big_exponent_float_unsigned_pow_unsigned",
    ),
    (
        "demo_big_exponent_float_unsigned_pow_unsigned_prec_round_debug",
        "az_big_exponent_float_unsigned_pow_unsigned",
    ),
    (
        "demo_big_exponent_float_power_of_10_of_big_exponent_float_prec_debug",
        "az_big_exponent_float_power_of_10_of_float",
    ),
    (
        "demo_big_exponent_float_power_of_10_of_big_exponent_float_prec_round_debug",
        "az_big_exponent_float_power_of_10_of_float",
    ),
    (
        "demo_big_exponent_float_power_of_10_rational_prec_debug",
        "az_big_exponent_float_power_of_10_rational",
    ),
    (
        "demo_big_exponent_float_power_of_10_rational_prec_round_debug",
        "az_big_exponent_float_power_of_10_rational",
    ),
    (
        "demo_big_exponent_float_power_of_10_x_minus_1_prec_debug",
        "az_big_exponent_float_power_of_10_x_minus_1",
    ),
    (
        "demo_big_exponent_float_power_of_10_x_minus_1_prec_round_debug",
        "az_big_exponent_float_power_of_10_x_minus_1",
    ),
    (
        "demo_big_exponent_float_power_of_10_x_minus_1_rational_prec_debug",
        "az_big_exponent_float_power_of_10_x_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_power_of_10_x_minus_1_rational_prec_round_debug",
        "az_big_exponent_float_power_of_10_x_minus_1_rational",
    ),
    (
        "demo_big_exponent_float_log_base_10_prec_debug",
        "az_big_exponent_float_log_base_10",
    ),
    (
        "demo_big_exponent_float_log_base_10_prec_ref_debug",
        "az_big_exponent_float_log_base_10",
    ),
    (
        "demo_big_exponent_float_log_base_10_prec_assign_debug",
        "az_big_exponent_float_log_base_10",
    ),
    (
        "demo_big_exponent_float_log_base_10_prec_round_debug",
        "az_big_exponent_float_log_base_10",
    ),
    (
        "demo_big_exponent_float_log_base_10_rational_prec_debug",
        "az_big_exponent_float_log_base_10_rational",
    ),
    (
        "demo_big_exponent_float_log_base_10_rational_prec_round_debug",
        "az_big_exponent_float_log_base_10_rational",
    ),
    (
        "demo_big_exponent_float_log_base_10_1_plus_x_prec_debug",
        "az_big_exponent_float_log_base_10_1_plus_x",
    ),
    (
        "demo_big_exponent_float_log_base_10_1_plus_x_prec_round_debug",
        "az_big_exponent_float_log_base_10_1_plus_x",
    ),
    (
        "demo_big_exponent_float_reciprocal_prec_debug",
        "az_big_exponent_float_reciprocal",
    ),
    (
        "demo_big_exponent_float_reciprocal_prec_assign_debug",
        "az_big_exponent_float_reciprocal",
    ),
    (
        "demo_big_exponent_float_reciprocal_prec_ref_debug",
        "az_big_exponent_float_reciprocal",
    ),
    (
        "demo_big_exponent_float_reciprocal_prec_round_debug",
        "az_big_exponent_float_reciprocal",
    ),
    (
        "demo_big_exponent_float_add_mul_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_val_val_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_val_ref_val_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_val_ref_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_ref_val_val_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_ref_val_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_ref_ref_val_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_ref_ref_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_assign_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_assign_val_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_assign_ref_val_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_assign_ref_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_val_val_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_val_ref_val_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_val_ref_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_ref_val_val_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_ref_val_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_ref_ref_val_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_ref_ref_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_assign_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_assign_val_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_assign_ref_val_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_assign_ref_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_round_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_prec_round_ref_ref_ref_debug",
        "az_big_exponent_float_add_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_val_val_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_val_ref_val_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_val_ref_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_ref_val_val_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_ref_val_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_ref_ref_val_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_ref_ref_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_assign_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_assign_val_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_assign_ref_val_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_assign_ref_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_val_val_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_val_ref_val_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_val_ref_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_ref_val_val_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_ref_val_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_ref_ref_val_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_ref_ref_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_assign_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_assign_val_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_assign_ref_val_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_assign_ref_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_round_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_sub_mul_prec_round_ref_ref_ref_debug",
        "az_big_exponent_float_sub_mul",
    ),
    (
        "demo_big_exponent_float_add_mul_rational_prec_debug",
        "az_big_exponent_float_add_mul_rational",
    ),
    (
        "demo_big_exponent_float_add_mul_rational_prec_round_debug",
        "az_big_exponent_float_add_mul_rational",
    ),
    (
        "demo_big_exponent_float_sub_mul_rational_prec_debug",
        "az_big_exponent_float_sub_mul_rational",
    ),
    (
        "demo_big_exponent_float_sub_mul_rational_prec_round_debug",
        "az_big_exponent_float_sub_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_add_mul_debug",
        "az_big_exponent_float_mul_add_mul",
    ),
    (
        "demo_big_exponent_float_mul_add_mul_prec_debug",
        "az_big_exponent_float_mul_add_mul",
    ),
    (
        "demo_big_exponent_float_mul_add_mul_prec_assign_debug",
        "az_big_exponent_float_mul_add_mul",
    ),
    (
        "demo_big_exponent_float_mul_add_mul_prec_round_debug",
        "az_big_exponent_float_mul_add_mul",
    ),
    (
        "demo_big_exponent_float_mul_sub_mul_debug",
        "az_big_exponent_float_mul_sub_mul",
    ),
    (
        "demo_big_exponent_float_mul_sub_mul_prec_debug",
        "az_big_exponent_float_mul_sub_mul",
    ),
    (
        "demo_big_exponent_float_mul_sub_mul_prec_assign_debug",
        "az_big_exponent_float_mul_sub_mul",
    ),
    (
        "demo_big_exponent_float_mul_sub_mul_prec_round_debug",
        "az_big_exponent_float_mul_sub_mul",
    ),
    (
        "demo_big_exponent_float_mul_add_mul_rational_prec_debug",
        "az_big_exponent_float_mul_add_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_add_mul_rational_prec_round_debug",
        "az_big_exponent_float_mul_add_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_sub_mul_rational_prec_debug",
        "az_big_exponent_float_mul_sub_mul_rational",
    ),
    (
        "demo_big_exponent_float_mul_sub_mul_rational_prec_round_debug",
        "az_big_exponent_float_mul_sub_mul_rational",
    ),
    (
        "demo_big_exponent_float_rem_debug",
        "az_big_exponent_float_rem",
    ),
    (
        "demo_big_exponent_float_rem_prec_debug",
        "az_big_exponent_float_rem",
    ),
    (
        "demo_big_exponent_float_rem_prec_round_debug",
        "az_big_exponent_float_rem",
    ),
    (
        "demo_big_exponent_float_round_to_integer_debug",
        "az_big_exponent_float_round_to_integer",
    ),
    (
        "demo_big_exponent_float_round_to_integer_prec_debug",
        "az_big_exponent_float_round_to_integer",
    ),
    (
        "demo_big_exponent_float_round_to_integer_prec_round_debug",
        "az_big_exponent_float_round_to_integer",
    ),
    (
        "demo_big_exponent_float_round_to_integer_round_debug",
        "az_big_exponent_float_round_to_integer",
    ),
    (
        "demo_big_exponent_float_round_to_integer_then_prec_round_debug",
        "az_big_exponent_float_round_to_integer_then",
    ),
    (
        "demo_big_exponent_float_neg_debug",
        "az_big_exponent_float_neg",
    ),
    (
        "demo_big_exponent_float_neg_assign_debug",
        "az_big_exponent_float_neg",
    ),
    (
        "demo_big_exponent_float_neg_ref_debug",
        "az_big_exponent_float_neg",
    ),
    (
        "demo_big_exponent_float_abs_debug",
        "az_big_exponent_float_abs",
    ),
    (
        "demo_big_exponent_float_abs_assign_debug",
        "az_big_exponent_float_abs",
    ),
    (
        "demo_big_exponent_float_abs_ref_debug",
        "az_big_exponent_float_abs",
    ),
    (
        "demo_big_exponent_float_shl_signed_debug_i128",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_signed_debug_i16",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_signed_debug_i32",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_signed_debug_i64",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_signed_debug_i8",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_signed_debug_isize",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_unsigned_debug_u128",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_unsigned_debug_u16",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_unsigned_debug_u32",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_unsigned_debug_u64",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_unsigned_debug_u8",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shl_unsigned_debug_usize",
        "az_big_exponent_float_shl",
    ),
    (
        "demo_big_exponent_float_shr_signed_debug_i128",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_signed_debug_i16",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_signed_debug_i32",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_signed_debug_i64",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_signed_debug_i8",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_signed_debug_isize",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_unsigned_debug_u128",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_unsigned_debug_u16",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_unsigned_debug_u32",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_unsigned_debug_u64",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_unsigned_debug_u8",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_shr_unsigned_debug_usize",
        "az_big_exponent_float_shr",
    ),
    (
        "demo_big_exponent_float_is_nan_debug",
        "az_big_exponent_float_is_nan",
    ),
    (
        "demo_big_exponent_float_is_finite_debug",
        "az_big_exponent_float_is_finite",
    ),
    (
        "demo_big_exponent_float_is_infinite_debug",
        "az_big_exponent_float_is_infinite",
    ),
    (
        "demo_big_exponent_float_is_zero_debug",
        "az_big_exponent_float_is_zero",
    ),
    (
        "demo_big_exponent_float_is_normal_debug",
        "az_big_exponent_float_is_normal",
    ),
    (
        "demo_big_exponent_float_is_integer_debug",
        "az_big_exponent_float_is_integer",
    ),
    (
        "demo_big_exponent_float_is_power_of_2_debug",
        "az_big_exponent_float_is_power_of_2",
    ),
    (
        "demo_big_exponent_float_sign_debug",
        "az_big_exponent_float_sign",
    ),
    (
        "demo_big_exponent_float_get_exponent_debug",
        "az_big_exponent_float_get_exponent",
    ),
    (
        "demo_big_exponent_float_get_prec_debug",
        "az_big_exponent_float_get_prec",
    ),
    (
        "demo_big_exponent_float_to_significand_debug",
        "az_big_exponent_float_to_significand",
    ),
    (
        "demo_big_exponent_float_partial_cmp_debug",
        "az_big_exponent_float_partial_cmp",
    ),
    (
        "demo_big_exponent_float_eq_debug",
        "az_big_exponent_float_eq",
    ),
    (
        "demo_big_exponent_float_partial_cmp_integer_debug",
        "az_big_exponent_float_partial_cmp_integer",
    ),
    (
        "demo_big_exponent_float_partial_cmp_natural_debug",
        "az_big_exponent_float_partial_cmp_integer",
    ),
    (
        "demo_big_exponent_float_from_natural_debug",
        "az_big_exponent_float_from_natural",
    ),
    (
        "demo_big_exponent_float_from_natural_prec_debug",
        "az_big_exponent_float_from_natural",
    ),
    (
        "demo_big_exponent_float_from_natural_prec_ref_debug",
        "az_big_exponent_float_from_natural",
    ),
    (
        "demo_big_exponent_float_from_natural_prec_round_debug",
        "az_big_exponent_float_from_natural",
    ),
    (
        "demo_big_exponent_float_from_integer_debug",
        "az_big_exponent_float_from_integer",
    ),
    (
        "demo_big_exponent_float_from_integer_prec_debug",
        "az_big_exponent_float_from_integer",
    ),
    (
        "demo_big_exponent_float_from_integer_prec_ref_debug",
        "az_big_exponent_float_from_integer",
    ),
    (
        "demo_big_exponent_float_from_integer_prec_round_debug",
        "az_big_exponent_float_from_integer",
    ),
    (
        "demo_big_exponent_float_from_unsigned_prec_round_debug",
        "az_big_exponent_float_from_unsigned",
    ),
    (
        "demo_big_exponent_float_from_rational_prec_debug",
        "az_big_exponent_float_from_rational",
    ),
    (
        "demo_big_exponent_float_from_rational_prec_ref_debug",
        "az_big_exponent_float_from_rational",
    ),
    (
        "demo_big_exponent_float_from_rational_prec_round_debug",
        "az_big_exponent_float_from_rational",
    ),
    (
        "demo_big_exponent_float_pow_integer_prec_debug",
        "az_big_exponent_float_pow_integer",
    ),
    (
        "demo_big_exponent_float_pow_integer_prec_round_debug",
        "az_big_exponent_float_pow_integer",
    ),
    (
        "demo_big_exponent_float_pow_s_prec_debug",
        "az_big_exponent_float_pow_s",
    ),
    (
        "demo_big_exponent_float_pow_s_prec_round_debug",
        "az_big_exponent_float_pow_s",
    ),
    (
        "demo_big_exponent_float_pow_u_prec_debug",
        "az_big_exponent_float_pow_u",
    ),
    (
        "demo_big_exponent_float_pow_u_prec_round_debug",
        "az_big_exponent_float_pow_u",
    ),
    (
        "demo_big_exponent_float_cbrt_prec_debug",
        "az_big_exponent_float_cbrt",
    ),
    (
        "demo_big_exponent_float_cbrt_prec_ref_debug",
        "az_big_exponent_float_cbrt",
    ),
    (
        "demo_big_exponent_float_cbrt_prec_assign_debug",
        "az_big_exponent_float_cbrt",
    ),
    (
        "demo_big_exponent_float_cbrt_prec_round_debug",
        "az_big_exponent_float_cbrt",
    ),
    (
        "demo_big_exponent_float_cbrt_prec_round_ref_debug",
        "az_big_exponent_float_cbrt",
    ),
    (
        "demo_big_exponent_float_cbrt_prec_round_assign_debug",
        "az_big_exponent_float_cbrt",
    ),
    (
        "demo_big_exponent_float_cbrt_rational_prec_debug",
        "az_big_exponent_float_cbrt_rational",
    ),
    (
        "demo_big_exponent_float_cbrt_rational_prec_ref_debug",
        "az_big_exponent_float_cbrt_rational",
    ),
    (
        "demo_big_exponent_float_cbrt_rational_prec_round_debug",
        "az_big_exponent_float_cbrt_rational",
    ),
    (
        "demo_big_exponent_float_pow_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_val_ref_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_ref_val_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_ref_ref_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_assign_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_assign_ref_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_round_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_round_val_ref_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_round_ref_val_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_round_ref_ref_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_round_assign_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_prec_round_assign_ref_debug",
        "az_big_exponent_float_pow",
    ),
    (
        "demo_big_exponent_float_pow_rational_prec_debug",
        "az_big_exponent_float_pow_rational",
    ),
    (
        "demo_big_exponent_float_pow_rational_prec_round_debug",
        "az_big_exponent_float_pow_rational",
    ),
    (
        "demo_big_exponent_float_rational_pow_prec_debug",
        "az_big_exponent_float_rational_pow",
    ),
    (
        "demo_big_exponent_float_rational_pow_prec_round_debug",
        "az_big_exponent_float_rational_pow",
    ),
    (
        "demo_big_exponent_float_rational_pow_rational_prec_debug",
        "az_big_exponent_float_rational_pow_rational",
    ),
    (
        "demo_big_exponent_float_rational_pow_rational_prec_round_debug",
        "az_big_exponent_float_rational_pow_rational",
    ),
    (
        "demo_big_exponent_float_cos_prec_debug",
        "az_big_exponent_float_cos",
    ),
    (
        "demo_big_exponent_float_cos_prec_round_debug",
        "az_big_exponent_float_cos",
    ),
    (
        "demo_big_exponent_float_cos_rational_prec_debug",
        "az_big_exponent_float_cos_rational",
    ),
    (
        "demo_big_exponent_float_cos_rational_prec_ref_debug",
        "az_big_exponent_float_cos_rational",
    ),
    (
        "demo_big_exponent_float_cos_rational_prec_round_debug",
        "az_big_exponent_float_cos_rational",
    ),
    (
        "demo_big_exponent_float_cos_with_period_prec_debug",
        "az_big_exponent_float_cos_with_period",
    ),
    (
        "demo_big_exponent_float_cos_with_period_prec_round_debug",
        "az_big_exponent_float_cos_with_period",
    ),
    (
        "demo_big_exponent_float_cos_with_period_rational_prec_debug",
        "az_big_exponent_float_cos_with_period_rational",
    ),
    (
        "demo_big_exponent_float_cos_with_period_rational_prec_round_debug",
        "az_big_exponent_float_cos_with_period_rational",
    ),
    (
        "demo_big_exponent_float_cos_pi_prec_debug",
        "az_big_exponent_float_cos_pi",
    ),
    (
        "demo_big_exponent_float_cos_pi_prec_round_debug",
        "az_big_exponent_float_cos_pi",
    ),
    (
        "demo_big_exponent_float_cos_pi_rational_prec_debug",
        "az_big_exponent_float_cos_pi_rational",
    ),
    (
        "demo_big_exponent_float_cos_pi_rational_prec_round_debug",
        "az_big_exponent_float_cos_pi_rational",
    ),
    (
        "demo_big_exponent_float_sin_prec_debug",
        "az_big_exponent_float_sin",
    ),
    (
        "demo_big_exponent_float_sin_prec_round_debug",
        "az_big_exponent_float_sin",
    ),
    (
        "demo_big_exponent_float_sin_rational_prec_debug",
        "az_big_exponent_float_sin_rational",
    ),
    (
        "demo_big_exponent_float_sin_rational_prec_ref_debug",
        "az_big_exponent_float_sin_rational",
    ),
    (
        "demo_big_exponent_float_sin_rational_prec_round_debug",
        "az_big_exponent_float_sin_rational",
    ),
    (
        "demo_big_exponent_float_sin_with_period_prec_debug",
        "az_big_exponent_float_sin_with_period",
    ),
    (
        "demo_big_exponent_float_sin_with_period_prec_round_debug",
        "az_big_exponent_float_sin_with_period",
    ),
    (
        "demo_big_exponent_float_sin_with_period_rational_prec_debug",
        "az_big_exponent_float_sin_with_period_rational",
    ),
    (
        "demo_big_exponent_float_sin_with_period_rational_prec_round_debug",
        "az_big_exponent_float_sin_with_period_rational",
    ),
    (
        "demo_big_exponent_float_sin_pi_prec_debug",
        "az_big_exponent_float_sin_pi",
    ),
    (
        "demo_big_exponent_float_sin_pi_prec_round_debug",
        "az_big_exponent_float_sin_pi",
    ),
    (
        "demo_big_exponent_float_sin_pi_rational_prec_debug",
        "az_big_exponent_float_sin_pi_rational",
    ),
    (
        "demo_big_exponent_float_sin_pi_rational_prec_round_debug",
        "az_big_exponent_float_sin_pi_rational",
    ),
    (
        "demo_big_exponent_float_sin_cos_prec_debug",
        "az_big_exponent_float_sin_cos",
    ),
    (
        "demo_big_exponent_float_sin_cos_prec_round_debug",
        "az_big_exponent_float_sin_cos",
    ),
    (
        "demo_big_exponent_float_sin_cos_rational_prec_debug",
        "az_big_exponent_float_sin_cos_rational",
    ),
    (
        "demo_big_exponent_float_sin_cos_rational_prec_round_debug",
        "az_big_exponent_float_sin_cos_rational",
    ),
    (
        "demo_big_exponent_float_sin_cos_with_period_prec_debug",
        "az_big_exponent_float_sin_cos_with_period",
    ),
    (
        "demo_big_exponent_float_sin_cos_with_period_prec_round_debug",
        "az_big_exponent_float_sin_cos_with_period",
    ),
    (
        "demo_big_exponent_float_sin_cos_with_period_rational_prec_debug",
        "az_big_exponent_float_sin_cos_with_period_rational",
    ),
    (
        "demo_big_exponent_float_sin_cos_with_period_rational_prec_round_debug",
        "az_big_exponent_float_sin_cos_with_period_rational",
    ),
    (
        "demo_big_exponent_float_sin_cos_pi_prec_debug",
        "az_big_exponent_float_sin_cos_pi",
    ),
    (
        "demo_big_exponent_float_sin_cos_pi_prec_round_debug",
        "az_big_exponent_float_sin_cos_pi",
    ),
    (
        "demo_big_exponent_float_sin_cos_pi_rational_prec_debug",
        "az_big_exponent_float_sin_cos_pi_rational",
    ),
    (
        "demo_big_exponent_float_sin_cos_pi_rational_prec_round_debug",
        "az_big_exponent_float_sin_cos_pi_rational",
    ),
    (
        "demo_big_exponent_float_tan_prec_debug",
        "az_big_exponent_float_tan",
    ),
    (
        "demo_big_exponent_float_tan_prec_round_debug",
        "az_big_exponent_float_tan",
    ),
    (
        "demo_big_exponent_float_tan_rational_prec_debug",
        "az_big_exponent_float_tan_rational",
    ),
    (
        "demo_big_exponent_float_tan_rational_prec_ref_debug",
        "az_big_exponent_float_tan_rational",
    ),
    (
        "demo_big_exponent_float_tan_rational_prec_round_debug",
        "az_big_exponent_float_tan_rational",
    ),
    (
        "demo_big_exponent_float_tan_with_period_prec_debug",
        "az_big_exponent_float_tan_with_period",
    ),
    (
        "demo_big_exponent_float_tan_with_period_prec_round_debug",
        "az_big_exponent_float_tan_with_period",
    ),
    (
        "demo_big_exponent_float_tan_with_period_rational_prec_debug",
        "az_big_exponent_float_tan_with_period_rational",
    ),
    (
        "demo_big_exponent_float_tan_with_period_rational_prec_round_debug",
        "az_big_exponent_float_tan_with_period_rational",
    ),
    (
        "demo_big_exponent_float_tan_pi_prec_debug",
        "az_big_exponent_float_tan_pi",
    ),
    (
        "demo_big_exponent_float_tan_pi_prec_round_debug",
        "az_big_exponent_float_tan_pi",
    ),
    (
        "demo_big_exponent_float_tan_pi_rational_prec_debug",
        "az_big_exponent_float_tan_pi_rational",
    ),
    (
        "demo_big_exponent_float_tan_pi_rational_prec_round_debug",
        "az_big_exponent_float_tan_pi_rational",
    ),
    (
        "demo_big_exponent_float_sec_prec_debug",
        "az_big_exponent_float_sec",
    ),
    (
        "demo_big_exponent_float_sec_prec_round_debug",
        "az_big_exponent_float_sec",
    ),
    (
        "demo_big_exponent_float_sec_rational_prec_debug",
        "az_big_exponent_float_sec_rational",
    ),
    (
        "demo_big_exponent_float_sec_rational_prec_ref_debug",
        "az_big_exponent_float_sec_rational",
    ),
    (
        "demo_big_exponent_float_sec_rational_prec_round_debug",
        "az_big_exponent_float_sec_rational",
    ),
    (
        "demo_big_exponent_float_sec_with_period_prec_debug",
        "az_big_exponent_float_sec_with_period",
    ),
    (
        "demo_big_exponent_float_sec_with_period_prec_round_debug",
        "az_big_exponent_float_sec_with_period",
    ),
    (
        "demo_big_exponent_float_sec_with_period_rational_prec_debug",
        "az_big_exponent_float_sec_with_period_rational",
    ),
    (
        "demo_big_exponent_float_sec_with_period_rational_prec_round_debug",
        "az_big_exponent_float_sec_with_period_rational",
    ),
    (
        "demo_big_exponent_float_sec_pi_prec_debug",
        "az_big_exponent_float_sec_pi",
    ),
    (
        "demo_big_exponent_float_sec_pi_prec_round_debug",
        "az_big_exponent_float_sec_pi",
    ),
    (
        "demo_big_exponent_float_sec_pi_rational_prec_debug",
        "az_big_exponent_float_sec_pi_rational",
    ),
    (
        "demo_big_exponent_float_sec_pi_rational_prec_round_debug",
        "az_big_exponent_float_sec_pi_rational",
    ),
    (
        "demo_big_exponent_float_csc_prec_debug",
        "az_big_exponent_float_csc",
    ),
    (
        "demo_big_exponent_float_csc_prec_round_debug",
        "az_big_exponent_float_csc",
    ),
    (
        "demo_big_exponent_float_csc_rational_prec_debug",
        "az_big_exponent_float_csc_rational",
    ),
    (
        "demo_big_exponent_float_csc_rational_prec_ref_debug",
        "az_big_exponent_float_csc_rational",
    ),
    (
        "demo_big_exponent_float_csc_rational_prec_round_debug",
        "az_big_exponent_float_csc_rational",
    ),
    (
        "demo_big_exponent_float_csc_with_period_prec_debug",
        "az_big_exponent_float_csc_with_period",
    ),
    (
        "demo_big_exponent_float_csc_with_period_prec_round_debug",
        "az_big_exponent_float_csc_with_period",
    ),
    (
        "demo_big_exponent_float_csc_with_period_rational_prec_debug",
        "az_big_exponent_float_csc_with_period_rational",
    ),
    (
        "demo_big_exponent_float_csc_with_period_rational_prec_round_debug",
        "az_big_exponent_float_csc_with_period_rational",
    ),
    (
        "demo_big_exponent_float_csc_pi_prec_debug",
        "az_big_exponent_float_csc_pi",
    ),
    (
        "demo_big_exponent_float_csc_pi_prec_round_debug",
        "az_big_exponent_float_csc_pi",
    ),
    (
        "demo_big_exponent_float_csc_pi_rational_prec_debug",
        "az_big_exponent_float_csc_pi_rational",
    ),
    (
        "demo_big_exponent_float_csc_pi_rational_prec_round_debug",
        "az_big_exponent_float_csc_pi_rational",
    ),
    (
        "demo_big_exponent_float_cot_prec_debug",
        "az_big_exponent_float_cot",
    ),
    (
        "demo_big_exponent_float_cot_prec_round_debug",
        "az_big_exponent_float_cot",
    ),
    (
        "demo_big_exponent_float_cot_rational_prec_debug",
        "az_big_exponent_float_cot_rational",
    ),
    (
        "demo_big_exponent_float_cot_rational_prec_ref_debug",
        "az_big_exponent_float_cot_rational",
    ),
    (
        "demo_big_exponent_float_cot_rational_prec_round_debug",
        "az_big_exponent_float_cot_rational",
    ),
    (
        "demo_big_exponent_float_cot_with_period_prec_debug",
        "az_big_exponent_float_cot_with_period",
    ),
    (
        "demo_big_exponent_float_cot_with_period_prec_round_debug",
        "az_big_exponent_float_cot_with_period",
    ),
    (
        "demo_big_exponent_float_cot_with_period_rational_prec_debug",
        "az_big_exponent_float_cot_with_period_rational",
    ),
    (
        "demo_big_exponent_float_cot_with_period_rational_prec_round_debug",
        "az_big_exponent_float_cot_with_period_rational",
    ),
    (
        "demo_big_exponent_float_cot_pi_prec_debug",
        "az_big_exponent_float_cot_pi",
    ),
    (
        "demo_big_exponent_float_cot_pi_prec_round_debug",
        "az_big_exponent_float_cot_pi",
    ),
    (
        "demo_big_exponent_float_cot_pi_rational_prec_debug",
        "az_big_exponent_float_cot_pi_rational",
    ),
    (
        "demo_big_exponent_float_cot_pi_rational_prec_round_debug",
        "az_big_exponent_float_cot_pi_rational",
    ),
    (
        "demo_big_exponent_float_atan_prec_debug",
        "az_big_exponent_float_atan",
    ),
    (
        "demo_big_exponent_float_atan_prec_round_debug",
        "az_big_exponent_float_atan",
    ),
    (
        "demo_big_exponent_float_atan_rational_prec_debug",
        "az_big_exponent_float_atan_rational",
    ),
    (
        "demo_big_exponent_float_atan_rational_prec_ref_debug",
        "az_big_exponent_float_atan_rational",
    ),
    (
        "demo_big_exponent_float_atan_rational_prec_round_debug",
        "az_big_exponent_float_atan_rational",
    ),
    (
        "demo_big_exponent_float_atan_with_period_prec_debug",
        "az_big_exponent_float_atan_with_period",
    ),
    (
        "demo_big_exponent_float_atan_with_period_prec_round_debug",
        "az_big_exponent_float_atan_with_period",
    ),
    (
        "demo_big_exponent_float_atan_with_period_rational_prec_debug",
        "az_big_exponent_float_atan_with_period_rational",
    ),
    (
        "demo_big_exponent_float_atan_with_period_rational_prec_round_debug",
        "az_big_exponent_float_atan_with_period_rational",
    ),
    (
        "demo_big_exponent_float_atan_pi_prec_debug",
        "az_big_exponent_float_atan_pi",
    ),
    (
        "demo_big_exponent_float_atan_pi_prec_round_debug",
        "az_big_exponent_float_atan_pi",
    ),
    (
        "demo_big_exponent_float_atan_pi_rational_prec_debug",
        "az_big_exponent_float_atan_pi_rational",
    ),
    (
        "demo_big_exponent_float_atan_pi_rational_prec_round_debug",
        "az_big_exponent_float_atan_pi_rational",
    ),
    (
        "demo_big_exponent_float_atan2_prec_debug",
        "az_big_exponent_float_atan2",
    ),
    (
        "demo_big_exponent_float_atan2_prec_round_debug",
        "az_big_exponent_float_atan2",
    ),
    (
        "demo_big_exponent_float_atan2_rational_prec_debug",
        "az_big_exponent_float_atan2_rational",
    ),
    (
        "demo_big_exponent_float_atan2_rational_prec_round_debug",
        "az_big_exponent_float_atan2_rational",
    ),
    (
        "demo_big_exponent_float_atan2_with_period_prec_debug",
        "az_big_exponent_float_atan2_with_period",
    ),
    (
        "demo_big_exponent_float_atan2_with_period_prec_round_debug",
        "az_big_exponent_float_atan2_with_period",
    ),
    (
        "demo_big_exponent_float_atan2_with_period_rational_prec_debug",
        "az_big_exponent_float_atan2_with_period_rational",
    ),
    (
        "demo_big_exponent_float_atan2_with_period_rational_prec_round_debug",
        "az_big_exponent_float_atan2_with_period_rational",
    ),
    (
        "demo_big_exponent_float_atan2_pi_prec_debug",
        "az_big_exponent_float_atan2_pi",
    ),
    (
        "demo_big_exponent_float_atan2_pi_prec_round_debug",
        "az_big_exponent_float_atan2_pi",
    ),
    (
        "demo_big_exponent_float_atan2_pi_rational_prec_debug",
        "az_big_exponent_float_atan2_pi_rational",
    ),
    (
        "demo_big_exponent_float_atan2_pi_rational_prec_round_debug",
        "az_big_exponent_float_atan2_pi_rational",
    ),
    (
        "demo_big_exponent_float_asin_prec_debug",
        "az_big_exponent_float_asin",
    ),
    (
        "demo_big_exponent_float_asin_prec_round_debug",
        "az_big_exponent_float_asin",
    ),
    (
        "demo_big_exponent_float_asin_rational_prec_debug",
        "az_big_exponent_float_asin_rational",
    ),
    (
        "demo_big_exponent_float_asin_rational_prec_round_debug",
        "az_big_exponent_float_asin_rational",
    ),
    (
        "demo_big_exponent_float_asin_with_period_prec_debug",
        "az_big_exponent_float_asin_with_period",
    ),
    (
        "demo_big_exponent_float_asin_with_period_prec_round_debug",
        "az_big_exponent_float_asin_with_period",
    ),
    (
        "demo_big_exponent_float_asin_with_period_rational_prec_debug",
        "az_big_exponent_float_asin_with_period_rational",
    ),
    (
        "demo_big_exponent_float_asin_with_period_rational_prec_round_debug",
        "az_big_exponent_float_asin_with_period_rational",
    ),
    (
        "demo_big_exponent_float_asin_pi_prec_debug",
        "az_big_exponent_float_asin_pi",
    ),
    (
        "demo_big_exponent_float_asin_pi_prec_round_debug",
        "az_big_exponent_float_asin_pi",
    ),
    (
        "demo_big_exponent_float_asin_pi_rational_prec_debug",
        "az_big_exponent_float_asin_pi_rational",
    ),
    (
        "demo_big_exponent_float_asin_pi_rational_prec_round_debug",
        "az_big_exponent_float_asin_pi_rational",
    ),
    (
        "demo_big_exponent_float_acos_prec_debug",
        "az_big_exponent_float_acos",
    ),
    (
        "demo_big_exponent_float_acos_prec_round_debug",
        "az_big_exponent_float_acos",
    ),
    (
        "demo_big_exponent_float_acos_rational_prec_debug",
        "az_big_exponent_float_acos_rational",
    ),
    (
        "demo_big_exponent_float_acos_rational_prec_round_debug",
        "az_big_exponent_float_acos_rational",
    ),
    (
        "demo_big_exponent_float_acos_with_period_prec_debug",
        "az_big_exponent_float_acos_with_period",
    ),
    (
        "demo_big_exponent_float_acos_with_period_prec_round_debug",
        "az_big_exponent_float_acos_with_period",
    ),
    (
        "demo_big_exponent_float_acos_with_period_rational_prec_debug",
        "az_big_exponent_float_acos_with_period_rational",
    ),
    (
        "demo_big_exponent_float_acos_with_period_rational_prec_round_debug",
        "az_big_exponent_float_acos_with_period_rational",
    ),
    (
        "demo_big_exponent_float_acos_pi_prec_debug",
        "az_big_exponent_float_acos_pi",
    ),
    (
        "demo_big_exponent_float_acos_pi_prec_round_debug",
        "az_big_exponent_float_acos_pi",
    ),
    (
        "demo_big_exponent_float_acos_pi_rational_prec_debug",
        "az_big_exponent_float_acos_pi_rational",
    ),
    (
        "demo_big_exponent_float_acos_pi_rational_prec_round_debug",
        "az_big_exponent_float_acos_pi_rational",
    ),
    (
        "demo_big_exponent_float_asec_prec_debug",
        "az_big_exponent_float_asec",
    ),
    (
        "demo_big_exponent_float_asec_prec_round_debug",
        "az_big_exponent_float_asec",
    ),
    (
        "demo_big_exponent_float_asec_rational_prec_debug",
        "az_big_exponent_float_asec_rational",
    ),
    (
        "demo_big_exponent_float_asec_rational_prec_round_debug",
        "az_big_exponent_float_asec_rational",
    ),
    (
        "demo_big_exponent_float_asec_with_period_prec_debug",
        "az_big_exponent_float_asec_with_period",
    ),
    (
        "demo_big_exponent_float_asec_with_period_prec_round_debug",
        "az_big_exponent_float_asec_with_period",
    ),
    (
        "demo_big_exponent_float_asec_with_period_rational_prec_debug",
        "az_big_exponent_float_asec_with_period_rational",
    ),
    (
        "demo_big_exponent_float_asec_with_period_rational_prec_round_debug",
        "az_big_exponent_float_asec_with_period_rational",
    ),
    (
        "demo_big_exponent_float_asec_pi_prec_debug",
        "az_big_exponent_float_asec_pi",
    ),
    (
        "demo_big_exponent_float_asec_pi_prec_round_debug",
        "az_big_exponent_float_asec_pi",
    ),
    (
        "demo_big_exponent_float_asec_pi_rational_prec_debug",
        "az_big_exponent_float_asec_pi_rational",
    ),
    (
        "demo_big_exponent_float_asec_pi_rational_prec_round_debug",
        "az_big_exponent_float_asec_pi_rational",
    ),
    (
        "demo_big_exponent_float_acsc_prec_debug",
        "az_big_exponent_float_acsc",
    ),
    (
        "demo_big_exponent_float_acsc_prec_round_debug",
        "az_big_exponent_float_acsc",
    ),
    (
        "demo_big_exponent_float_acsc_rational_prec_debug",
        "az_big_exponent_float_acsc_rational",
    ),
    (
        "demo_big_exponent_float_acsc_rational_prec_round_debug",
        "az_big_exponent_float_acsc_rational",
    ),
    (
        "demo_big_exponent_float_acsc_with_period_prec_debug",
        "az_big_exponent_float_acsc_with_period",
    ),
    (
        "demo_big_exponent_float_acsc_with_period_prec_round_debug",
        "az_big_exponent_float_acsc_with_period",
    ),
    (
        "demo_big_exponent_float_acsc_with_period_rational_prec_debug",
        "az_big_exponent_float_acsc_with_period_rational",
    ),
    (
        "demo_big_exponent_float_acsc_with_period_rational_prec_round_debug",
        "az_big_exponent_float_acsc_with_period_rational",
    ),
    (
        "demo_big_exponent_float_acsc_pi_prec_debug",
        "az_big_exponent_float_acsc_pi",
    ),
    (
        "demo_big_exponent_float_acsc_pi_prec_round_debug",
        "az_big_exponent_float_acsc_pi",
    ),
    (
        "demo_big_exponent_float_acsc_pi_rational_prec_debug",
        "az_big_exponent_float_acsc_pi_rational",
    ),
    (
        "demo_big_exponent_float_acsc_pi_rational_prec_round_debug",
        "az_big_exponent_float_acsc_pi_rational",
    ),
    (
        "demo_big_exponent_float_acot_prec_debug",
        "az_big_exponent_float_acot",
    ),
    (
        "demo_big_exponent_float_acot_prec_round_debug",
        "az_big_exponent_float_acot",
    ),
    (
        "demo_big_exponent_float_acot_rational_prec_debug",
        "az_big_exponent_float_acot_rational",
    ),
    (
        "demo_big_exponent_float_acot_rational_prec_round_debug",
        "az_big_exponent_float_acot_rational",
    ),
    (
        "demo_big_exponent_float_acot_with_period_prec_debug",
        "az_big_exponent_float_acot_with_period",
    ),
    (
        "demo_big_exponent_float_acot_with_period_prec_round_debug",
        "az_big_exponent_float_acot_with_period",
    ),
    (
        "demo_big_exponent_float_acot_with_period_rational_prec_debug",
        "az_big_exponent_float_acot_with_period_rational",
    ),
    (
        "demo_big_exponent_float_acot_with_period_rational_prec_round_debug",
        "az_big_exponent_float_acot_with_period_rational",
    ),
    (
        "demo_big_exponent_float_acot_pi_prec_debug",
        "az_big_exponent_float_acot_pi",
    ),
    (
        "demo_big_exponent_float_acot_pi_prec_round_debug",
        "az_big_exponent_float_acot_pi",
    ),
    (
        "demo_big_exponent_float_acot_pi_rational_prec_debug",
        "az_big_exponent_float_acot_pi_rational",
    ),
    (
        "demo_big_exponent_float_acot_pi_rational_prec_round_debug",
        "az_big_exponent_float_acot_pi_rational",
    ),
    (
        "demo_big_exponent_float_sinh_prec_round_debug",
        "az_big_exponent_float_sinh",
    ),
    (
        "demo_big_exponent_float_sinh_prec_debug",
        "az_big_exponent_float_sinh",
    ),
    (
        "demo_big_exponent_float_sinh_rational_prec_round_debug",
        "az_big_exponent_float_sinh_rational",
    ),
    (
        "demo_big_exponent_float_sinh_rational_prec_debug",
        "az_big_exponent_float_sinh_rational",
    ),
    (
        "demo_big_exponent_float_sinh_rational_prec_ref_debug",
        "az_big_exponent_float_sinh_rational",
    ),
    (
        "demo_big_exponent_float_cosh_prec_round_debug",
        "az_big_exponent_float_cosh",
    ),
    (
        "demo_big_exponent_float_cosh_prec_debug",
        "az_big_exponent_float_cosh",
    ),
    (
        "demo_big_exponent_float_cosh_rational_prec_round_debug",
        "az_big_exponent_float_cosh_rational",
    ),
    (
        "demo_big_exponent_float_cosh_rational_prec_debug",
        "az_big_exponent_float_cosh_rational",
    ),
    (
        "demo_big_exponent_float_cosh_rational_prec_ref_debug",
        "az_big_exponent_float_cosh_rational",
    ),
    (
        "demo_big_exponent_float_sinh_cosh_prec_round_debug",
        "az_big_exponent_float_sinh_cosh",
    ),
    (
        "demo_big_exponent_float_sinh_cosh_prec_debug",
        "az_big_exponent_float_sinh_cosh",
    ),
    (
        "demo_big_exponent_float_sinh_cosh_rational_prec_round_debug",
        "az_big_exponent_float_sinh_cosh_rational",
    ),
    (
        "demo_big_exponent_float_sinh_cosh_rational_prec_debug",
        "az_big_exponent_float_sinh_cosh_rational",
    ),
    (
        "demo_big_exponent_float_tanh_prec_round_debug",
        "az_big_exponent_float_tanh",
    ),
    (
        "demo_big_exponent_float_tanh_prec_debug",
        "az_big_exponent_float_tanh",
    ),
    (
        "demo_big_exponent_float_tanh_rational_prec_round_debug",
        "az_big_exponent_float_tanh_rational",
    ),
    (
        "demo_big_exponent_float_tanh_rational_prec_debug",
        "az_big_exponent_float_tanh_rational",
    ),
    (
        "demo_big_exponent_float_tanh_rational_prec_ref_debug",
        "az_big_exponent_float_tanh_rational",
    ),
    (
        "demo_big_exponent_float_sech_prec_round_debug",
        "az_big_exponent_float_sech",
    ),
    (
        "demo_big_exponent_float_sech_prec_debug",
        "az_big_exponent_float_sech",
    ),
    (
        "demo_big_exponent_float_sech_rational_prec_round_debug",
        "az_big_exponent_float_sech_rational",
    ),
    (
        "demo_big_exponent_float_sech_rational_prec_debug",
        "az_big_exponent_float_sech_rational",
    ),
    (
        "demo_big_exponent_float_sech_rational_prec_ref_debug",
        "az_big_exponent_float_sech_rational",
    ),
    (
        "demo_big_exponent_float_csch_prec_round_debug",
        "az_big_exponent_float_csch",
    ),
    (
        "demo_big_exponent_float_csch_prec_debug",
        "az_big_exponent_float_csch",
    ),
    (
        "demo_big_exponent_float_csch_rational_prec_round_debug",
        "az_big_exponent_float_csch_rational",
    ),
    (
        "demo_big_exponent_float_csch_rational_prec_debug",
        "az_big_exponent_float_csch_rational",
    ),
    (
        "demo_big_exponent_float_csch_rational_prec_ref_debug",
        "az_big_exponent_float_csch_rational",
    ),
    (
        "demo_big_exponent_float_coth_prec_round_debug",
        "az_big_exponent_float_coth",
    ),
    (
        "demo_big_exponent_float_coth_prec_debug",
        "az_big_exponent_float_coth",
    ),
    (
        "demo_big_exponent_float_coth_rational_prec_round_debug",
        "az_big_exponent_float_coth_rational",
    ),
    (
        "demo_big_exponent_float_coth_rational_prec_debug",
        "az_big_exponent_float_coth_rational",
    ),
    (
        "demo_big_exponent_float_coth_rational_prec_ref_debug",
        "az_big_exponent_float_coth_rational",
    ),
    (
        "demo_big_exponent_float_asinh_prec_round_debug",
        "az_big_exponent_float_asinh",
    ),
    (
        "demo_big_exponent_float_asinh_prec_debug",
        "az_big_exponent_float_asinh",
    ),
    (
        "demo_big_exponent_float_asinh_rational_prec_round_debug",
        "az_big_exponent_float_asinh_rational",
    ),
    (
        "demo_big_exponent_float_asinh_rational_prec_debug",
        "az_big_exponent_float_asinh_rational",
    ),
    (
        "demo_big_exponent_float_acosh_prec_round_debug",
        "az_big_exponent_float_acosh",
    ),
    (
        "demo_big_exponent_float_acosh_prec_debug",
        "az_big_exponent_float_acosh",
    ),
    (
        "demo_big_exponent_float_acosh_rational_prec_round_debug",
        "az_big_exponent_float_acosh_rational",
    ),
    (
        "demo_big_exponent_float_acosh_rational_prec_debug",
        "az_big_exponent_float_acosh_rational",
    ),
    (
        "demo_big_exponent_float_atanh_prec_round_debug",
        "az_big_exponent_float_atanh",
    ),
    (
        "demo_big_exponent_float_atanh_prec_debug",
        "az_big_exponent_float_atanh",
    ),
    (
        "demo_big_exponent_float_atanh_rational_prec_round_debug",
        "az_big_exponent_float_atanh_rational",
    ),
    (
        "demo_big_exponent_float_atanh_rational_prec_debug",
        "az_big_exponent_float_atanh_rational",
    ),
    (
        "demo_big_exponent_float_asech_prec_round_debug",
        "az_big_exponent_float_asech",
    ),
    (
        "demo_big_exponent_float_asech_prec_debug",
        "az_big_exponent_float_asech",
    ),
    (
        "demo_big_exponent_float_asech_rational_prec_round_debug",
        "az_big_exponent_float_asech_rational",
    ),
    (
        "demo_big_exponent_float_asech_rational_prec_debug",
        "az_big_exponent_float_asech_rational",
    ),
    (
        "demo_big_exponent_float_acsch_prec_round_debug",
        "az_big_exponent_float_acsch",
    ),
    (
        "demo_big_exponent_float_acsch_prec_debug",
        "az_big_exponent_float_acsch",
    ),
    (
        "demo_big_exponent_float_acsch_rational_prec_round_debug",
        "az_big_exponent_float_acsch_rational",
    ),
    (
        "demo_big_exponent_float_acsch_rational_prec_debug",
        "az_big_exponent_float_acsch_rational",
    ),
    (
        "demo_big_exponent_float_acoth_prec_round_debug",
        "az_big_exponent_float_acoth",
    ),
    (
        "demo_big_exponent_float_acoth_prec_debug",
        "az_big_exponent_float_acoth",
    ),
    (
        "demo_big_exponent_float_acoth_rational_prec_round_debug",
        "az_big_exponent_float_acoth_rational",
    ),
    (
        "demo_big_exponent_float_acoth_rational_prec_debug",
        "az_big_exponent_float_acoth_rational",
    ),
    (
        "demo_big_exponent_float_power_of_2_i64_debug",
        "az_big_exponent_float_power_of_2",
    ),
    (
        "demo_big_exponent_float_power_of_2_u64_debug",
        "az_big_exponent_float_power_of_2",
    ),
    (
        "demo_big_exponent_float_agm_rational_prec_round_debug",
        "az_big_exponent_float_agm_rational",
    ),
    (
        "demo_big_exponent_float_agm_rational_prec_debug",
        "az_big_exponent_float_agm_rational",
    ),
    (
        "demo_big_exponent_float_eq_integer_debug",
        "az_big_exponent_float_partial_eq_integer",
    ),
    (
        "demo_big_exponent_float_eq_natural_debug",
        "az_big_exponent_float_partial_eq_integer",
    ),
    (
        "demo_comparable_big_exponent_float_cmp_debug",
        "az_big_exponent_float_comparable_partial_cmp",
    ),
    (
        "demo_comparable_big_exponent_float_ref_cmp_debug",
        "az_big_exponent_float_comparable_partial_cmp",
    ),
    (
        "demo_comparable_big_exponent_float_ref_eq_debug",
        "az_big_exponent_float_comparable_eq",
    ),
    (
        "demo_big_exponent_float_const_from_unsigned_debug",
        "az_big_exponent_float_from_unsigned",
    ),
];

// The BigExponentFloat demos whose generators have no `special_random` mode.
const AZURITE_BIG_EXPONENT_FLOAT_STAGES_NO_SPECIAL: &[(&str, &str)] = &[
    (
        "demo_big_exponent_float_cbrt_2_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_cbrt_2_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_dottie_number_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_catalans_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_catalans_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_dottie_number_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_e_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_e_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_eulers_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_eulers_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_gauss_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_gauss_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_gelfond_schneider_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_gelfond_schneider_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_gelfonds_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_gelfonds_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_lemniscate_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_lemniscate_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_ln_10_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_ln_10_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_ln_2_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_ln_2_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_log_10_2_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_log_10_2_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_log_10_e_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_log_10_e_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_log_2_10_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_log_2_10_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_log_2_e_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_log_2_e_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_one_over_pi_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_one_over_pi_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_one_over_sqrt_pi_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_one_over_sqrt_pi_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_one_over_sqrt_tau_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_one_over_sqrt_tau_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_phi_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_phi_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_2_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_2_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_3_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_3_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_4_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_4_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_6_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_6_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_8_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_over_8_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_pi_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_prime_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_prime_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_prouhet_thue_morse_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_prouhet_thue_morse_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_ramanujans_constant_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_ramanujans_constant_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_2_over_2_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_2_over_2_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_2_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_2_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_3_over_3_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_3_over_3_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_3_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_3_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_5_over_5_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_5_over_5_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_5_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_5_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_pi_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_sqrt_pi_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_tau_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_tau_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_two_over_pi_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_two_over_pi_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_two_over_sqrt_pi_prec_debug",
        "az_big_exponent_float_irrational_constant",
    ),
    (
        "demo_big_exponent_float_two_over_sqrt_pi_prec_round_debug",
        "az_big_exponent_float_irrational_constant",
    ),
];

fn test_azurite_units(oracle: &Path) {
    plan_test_rows("Azurite", oracle);
}

// Plans every Azurite check. Unless `build` is false (for `-- plan`, which runs nothing), first
// builds the oracle.
fn test_against_azurite(build: bool) {
    let oracle = if build {
        build_azurite_oracle()
    } else {
        PathBuf::from("oracle")
    };
    test_azurite_units(&oracle);
    for (demo, mode) in AZURITE_NATURAL_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-nz", demo, mode);
    }
    for (demo, mode) in AZURITE_NATURAL_STAGES_NO_SPECIAL {
        check_demo_against_azurite_in_modes(&oracle, "../malachite-nz", demo, mode, &MODES[..2]);
    }
    for (demo, mode) in AZURITE_INTEGER_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-nz", demo, mode);
    }
    for (demo, mode) in AZURITE_INTEGER_STAGES_NO_SPECIAL {
        check_demo_against_azurite_in_modes(&oracle, "../malachite-nz", demo, mode, &MODES[..2]);
    }
    for (demo, mode) in AZURITE_GAUSSIAN_INTEGER_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-nz", demo, mode);
    }
    for (demo, mode) in AZURITE_GAUSSIAN_INTEGER_STAGES_NO_SPECIAL {
        check_demo_against_azurite_in_modes(&oracle, "../malachite-nz", demo, mode, &MODES[..2]);
    }
    for (demo, mode) in AZURITE_GAUSSIAN_RATIONAL_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-q", demo, mode);
    }
    for (demo, mode) in AZURITE_GAUSSIAN_RATIONAL_STAGES_NO_SPECIAL {
        check_demo_against_azurite_in_modes(&oracle, "../malachite-q", demo, mode, &MODES[..2]);
    }
    for (demo, mode) in AZURITE_MOD_POWER_OF_2_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-nz", demo, mode);
    }
    // The primitive unsigned mod_power_of_2_sqrt, read by the same mode as the Natural one.
    for demo in [
        "demo_mod_power_of_2_sqrt_u8",
        "demo_mod_power_of_2_sqrt_u16",
        "demo_mod_power_of_2_sqrt_u32",
        "demo_mod_power_of_2_sqrt_u64",
        "demo_mod_power_of_2_sqrt_u128",
        "demo_mod_power_of_2_sqrt_usize",
    ] {
        check_demo_against_azurite(&oracle, "../malachite-base", demo, "az_zmod_pow2_sqrt");
    }
    // The primitive unsigned is_prime, decided by Azurite's proven primality test.
    for demo in [
        "demo_u8_is_prime",
        "demo_u8_is_prime_primes",
        "demo_u16_is_prime",
        "demo_u16_is_prime_primes",
        "demo_u32_is_prime",
        "demo_u32_is_prime_primes",
        "demo_u64_is_prime",
        "demo_u64_is_prime_primes",
        "demo_usize_is_prime",
        "demo_usize_is_prime_primes",
        "demo_u128_is_prime",
        "demo_u128_is_prime_primes",
    ] {
        check_demo_against_azurite(&oracle, "../malachite-base", demo, "az_nat_is_prime");
    }
    for demo in [
        "demo_natural_is_prime",
        "demo_natural_is_prime_odd",
        "demo_natural_is_prime_primes",
    ] {
        check_demo_against_azurite(&oracle, "../malachite-nz", demo, "az_nat_is_prime");
    }
    // Random primes, decided by Azurite's proven isPrime.
    for t in ["u8", "u16", "u32", "u64", "u128", "usize"] {
        check_demo_against_azurite(
            &oracle,
            "../malachite-base",
            &format!("demo_random_unsigned_primes_with_bits_{t}"),
            "az_nat_is_prime",
        );
        check_demo_against_azurite_in_modes(
            &oracle,
            "../malachite-base",
            &format!("demo_random_unsigned_primes_{t}"),
            "az_nat_is_prime",
            &MODES[1..2],
        );
    }
    check_demo_against_azurite_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_natural_get_random_prime_with_bits",
        "az_nat_is_prime",
        &MODES[..2],
        1000,
    );
    check_demo_against_azurite_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_natural_random_primes_with_bits",
        "az_nat_is_prime",
        &MODES[1..2],
        1000,
    );
    check_demo_against_azurite_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_natural_random_primes",
        "az_nat_is_prime",
        &MODES[1..2],
        1000,
    );
    for demo in [
        "demo_u8_factor",
        "demo_u16_factor",
        "demo_u32_factor",
        "demo_u64_factor",
        "demo_usize_factor",
        "demo_u128_factor",
    ] {
        check_demo_against_azurite(&oracle, "../malachite-base", demo, "az_nat_factor");
    }
    // Azurite proves each factor prime, which is slow for factors of hundreds of bits.
    check_demo_against_azurite_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_natural_factor",
        "az_nat_factor",
        &MODES[1..],
        200,
    );
    // The partial factoring functions, validated rather than recomputed.
    check_demo_against_azurite(
        &oracle,
        "../malachite-nz",
        "demo_natural_factor_trial",
        "az_nat_factor_trial",
    );
    check_demo_against_azurite(
        &oracle,
        "../malachite-nz",
        "demo_natural_factor_trial_range",
        "az_nat_factor_trial_range",
    );
    for demo in [
        "demo_natural_factor_pollard_brent_single",
        "demo_natural_factor_pollard_brent",
    ] {
        check_demo_against_azurite(
            &oracle,
            "../malachite-nz",
            demo,
            "az_nat_factor_pollard_brent",
        );
    }
    check_demo_against_azurite(
        &oracle,
        "../malachite-nz",
        "demo_natural_factor_refine",
        "az_nat_factor_refine",
    );
    for demo in ["demo_u64_factor_ecm", "demo_u128_factor_ecm"] {
        check_demo_against_azurite(&oracle, "../malachite-base", demo, "az_nat_factor_ecm");
    }
    check_demo_against_azurite(
        &oracle,
        "../malachite-nz",
        "demo_natural_factor_ecm",
        "az_nat_factor_ecm",
    );
    // Euler's totient function, the Möbius function, the divisor function, the divisors, and the
    // Ramanujan tau function, against Azurite's proven counterparts, which factor the input. The
    // tau demos use small inputs, from a generator without a special_random mode.
    for (op, azurite_mode, special) in [
        ("totient", "az_nat_totient", true),
        ("radical", "az_nat_radical", true),
        ("squarefree_part", "az_nat_squarefree_part", true),
        ("is_squarefree", "az_nat_is_squarefree", true),
        ("moebius_mu", "az_nat_moebius_mu", true),
        ("divisor_sigma", "az_nat_divisor_sigma", true),
        ("checked_divisor_sigma", "az_nat_divisor_sigma", true),
        ("divisors", "az_nat_divisors", true),
        ("unordered_divisors", "az_nat_divisors", true),
        ("checked_ramanujan_tau", "az_nat_ramanujan_tau", false),
    ] {
        for t in ["u8", "u16", "u32", "u64", "u128", "usize"] {
            check_demo_against_azurite_in_modes(
                &oracle,
                "../malachite-base",
                &format!("demo_{op}_{t}"),
                azurite_mode,
                if special { &MODES } else { &MODES[..2] },
            );
        }
    }
    // As for factor, Azurite's factoring limits the Naturals checked.
    for (demo, azurite_mode) in [
        ("demo_natural_totient", "az_nat_totient"),
        ("demo_natural_factors_totient", "az_nat_totient"),
        ("demo_natural_inverse_totient", "az_nat_inverse_totient"),
        (
            "demo_natural_inverse_totient_of_totients",
            "az_nat_inverse_totient",
        ),
        (
            "demo_natural_factors_inverse_totient",
            "az_nat_inverse_totient_of_factor",
        ),
        ("demo_natural_radical", "az_nat_radical"),
        ("demo_natural_factors_radical", "az_nat_radical"),
        ("demo_natural_squarefree_part", "az_nat_squarefree_part"),
        (
            "demo_natural_factors_squarefree_part",
            "az_nat_squarefree_part",
        ),
        ("demo_natural_is_squarefree", "az_nat_is_squarefree"),
        ("demo_natural_factors_is_squarefree", "az_nat_is_squarefree"),
        ("demo_natural_moebius_mu", "az_nat_moebius_mu"),
        ("demo_natural_factors_moebius_mu", "az_nat_moebius_mu"),
        ("demo_natural_divisor_sigma", "az_nat_divisor_sigma"),
        ("demo_natural_factors_divisor_sigma", "az_nat_divisor_sigma"),
        ("demo_natural_divisors", "az_nat_divisors"),
        ("demo_natural_unordered_divisors", "az_nat_divisors"),
        ("demo_natural_factors_divisors", "az_nat_divisors"),
        ("demo_natural_factors_unordered_divisors", "az_nat_divisors"),
    ] {
        check_demo_against_azurite_with_limit(
            &oracle,
            "../malachite-nz",
            demo,
            azurite_mode,
            &MODES[1..],
            200,
        );
    }
    for (demo, azurite_mode) in [
        ("demo_natural_ramanujan_tau", "az_nat_ramanujan_tau"),
        ("demo_natural_factors_ramanujan_tau", "az_nat_ramanujan_tau"),
        (
            "demo_integer_polynomial_ramanujan_tau_series",
            "az_nat_ramanujan_tau_series",
        ),
    ] {
        check_demo_against_azurite_with_limit(
            &oracle,
            "../malachite-nz",
            demo,
            azurite_mode,
            &MODES[..2],
            1000,
        );
    }
    // The APR-CL test, which settles every input.
    for demo in [
        "demo_u128_is_prime_aprcl",
        "demo_u128_is_prime_aprcl_primes",
    ] {
        check_demo_against_azurite(&oracle, "../malachite-base", demo, "az_nat_is_prime_proven");
    }
    check_demo_against_azurite(
        &oracle,
        "../malachite-nz",
        "demo_natural_is_prime_aprcl",
        "az_nat_is_prime_proven",
    );
    // Its primes run to about 1500 bits, which Azurite proves at about 0.3 s per line.
    check_demo_against_azurite_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_natural_is_prime_aprcl_primes",
        "az_nat_is_prime_proven",
        &MODES,
        AZURITE_APRCL_PRIMES_LIMIT,
    );
    check_demo_against_azurite_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_natural_sum_of_squares_count",
        "az_nat_sum_of_squares_count",
        &MODES[..2],
        AZURITE_SUM_OF_SQUARES_COUNT_LIMIT,
    );
    // Elliptic curve primality certificates, checked by Azurite's proven certificate checker, and
    // printed in the Pari format, which Azurite must read and print back unchanged.
    check_demo_against_azurite(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_certificate_verify",
        "az_ecpp_cert_check",
    );
    check_demo_against_azurite(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_certificate_to_pari_string",
        "az_ecpp_cert_roundtrip",
    );
    // FLINT's format, which `Display` writes: Azurite reads the certificate from the one-line
    // format and must print the same text with `printFlint`.
    check_demo_against_azurite(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_certificate_to_string",
        "az_ecpp_cert_get_str",
    );
    // FromStr, against Azurite's reader of the same grammar. The demo's generator has no
    // special_random mode.
    check_demo_against_azurite_in_modes(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_certificate_from_str",
        "az_ecpp_cert_set_str",
        &MODES[..2],
    );
    // The prover: every certificate it generates must pass Azurite's proven checker, and every
    // number it calls composite must be composite. Proving is slow, so fewer lines are checked.
    check_demo_against_azurite_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_certificate_prove",
        "az_ecpp_prove",
        &MODES,
        300,
    );
    // The primitive unsigned is_probable_prime, checked against Azurite's proven primality test.
    for demo in [
        "demo_u8_is_probable_prime",
        "demo_u16_is_probable_prime",
        "demo_u32_is_probable_prime",
        "demo_u64_is_probable_prime",
        "demo_u128_is_probable_prime",
        "demo_usize_is_probable_prime",
    ] {
        check_demo_against_azurite(
            &oracle,
            "../malachite-base",
            demo,
            "az_nat_is_probable_prime",
        );
    }
    for demo in [
        "demo_natural_is_probable_prime",
        "demo_natural_is_probable_prime_odd",
    ] {
        check_demo_against_azurite(&oracle, "../malachite-nz", demo, "az_nat_is_probable_prime");
    }
    for (demo, mode) in AZURITE_UNSIGNED_VECTOR_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-base", demo, mode);
    }
    for (demo, mode) in AZURITE_UNSIGNED_VECTOR_STAGES_NO_SPECIAL {
        check_demo_against_azurite_in_modes(&oracle, "../malachite-base", demo, mode, &MODES[..2]);
    }
    for (demo, mode) in AZURITE_MOD_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-nz", demo, mode);
    }
    for (demo, mode) in AZURITE_RATIONAL_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-q", demo, mode);
    }
    for (demo, mode) in AZURITE_RATIONAL_STAGES_NO_SPECIAL {
        check_demo_against_azurite_in_modes(&oracle, "../malachite-q", demo, mode, &MODES[..2]);
    }
    for (demo, mode) in AZURITE_FLOAT_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-float", demo, mode);
    }
    for (demo, mode) in AZURITE_FLOAT_STAGES_NO_SPECIAL {
        check_demo_against_azurite_in_modes(&oracle, "../malachite-float", demo, mode, &MODES[..2]);
    }
    for (demo, mode) in AZURITE_FLOAT_STAGES_SLOW {
        check_demo_against_azurite_with_limit(
            &oracle,
            "../malachite-float",
            demo,
            mode,
            &MODES,
            AZURITE_FLOAT_SLOW_LIMIT,
        );
    }
    for (demo, mode) in AZURITE_BIG_EXPONENT_FLOAT_STAGES {
        check_demo_against_azurite(&oracle, "../malachite-float", demo, mode);
    }
    for (demo, mode) in AZURITE_BIG_EXPONENT_FLOAT_STAGES_NO_SPECIAL {
        check_demo_against_azurite_in_modes(&oracle, "../malachite-float", demo, mode, &MODES[..2]);
    }
    for (stages, limit) in [
        (AZURITE_COMPLEX_STAGES, AZURITE_COMPLEX_LIMIT),
        (AZURITE_COMPLEX_STAGES_SLOW, AZURITE_COMPLEX_SLOW_LIMIT),
        (
            AZURITE_COMPLEX_STAGES_RATIONAL_POWER,
            AZURITE_COMPLEX_RATIONAL_POWER_LIMIT,
        ),
    ] {
        for (demo, mode) in stages {
            check_demo_against_azurite_with_limit(
                &oracle,
                "../malachite-float",
                demo,
                mode,
                &MODES,
                limit,
            );
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // `plan` prints the ordered checks without building or running anything.
    let (plan, backends) = match args.split_first() {
        Some((&"plan", rest)) => (true, rest),
        _ => (false, &args[..]),
    };
    let (flint, azurite, units) = match backends {
        [] => (true, true, false),
        ["flint"] => (true, false, false),
        ["azurite"] => (false, true, false),
        // The unit-test rows alone, for both backends: a quick check while adding rows.
        ["units"] => (true, true, true),
        _ => panic!("usage: cargo run --release -- [plan] [flint | azurite | units]"),
    };
    let finish = || if plan { print_plan() } else { run_plan() };
    if flint {
        if units {
            test_flint_units(&if plan {
                PathBuf::from("flint-oracle")
            } else {
                build_oracle()
            });
        } else {
            test_against_flint(!plan);
        }
        finish();
    }
    if azurite {
        if units {
            test_azurite_units(&if plan {
                PathBuf::from("oracle")
            } else {
                build_azurite_oracle()
            });
        } else {
            test_against_azurite(!plan);
        }
        finish();
    }
}

fn test_flint_units(oracle: &Path) {
    plan_test_rows("FLINT", oracle);
}

// Plans every FLINT check. Unless `build` is false (for `-- plan`, which runs nothing), first
// builds the oracle.
fn test_against_flint(build: bool) {
    let oracle = if build {
        build_oracle()
    } else {
        PathBuf::from("flint-oracle")
    };
    test_flint_units(&oracle);

    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_mod_sqrt",
        "fmpz_sqrtmod",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-base",
        "demo_mod_sqrt_u64",
        "n_sqrtmod",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_mod_div",
        "fmpz_mod_divides",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-base",
        "demo_mod_div_u64",
        "fmpz_mod_divides",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_mod_div_list",
        "fmpz_divides_mod_list",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-base",
        "demo_mod_div_list_u64",
        "fmpz_divides_mod_list",
    );
    check_demo_against_flint(&oracle, "../malachite-nz", "demo_natural_crt", "fmpz_CRT");
    check_demo_against_flint(&oracle, "../malachite-base", "demo_crt_u64", "fmpz_CRT");
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_integer_balanced_crt",
        "fmpz_CRT_balanced",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_multi_crt",
        "fmpz_multi_CRT",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_integer_multi_balanced_crt",
        "fmpz_multi_CRT_balanced",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_crt_comb_reduce",
        "fmpz_multi_mod_ui",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_crt_comb_combine",
        "fmpz_multi_CRT_ui",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_crt_comb_combine_balanced",
        "fmpz_multi_CRT_ui_balanced",
    );
    // The generated cases from multi_crt_properties and multi_balanced_crt_properties in
    // malachite-nz's NaturalVector and IntegerVector tests: residues of vectors modulo usable
    // moduli, and residues of 0 modulo arbitrary moduli, most of them unusable.
    for demo_name in [
        "demo_natural_vector_multi_crt",
        "demo_natural_vector_multi_crt_unrestricted_moduli",
        "demo_integer_vector_multi_balanced_crt",
        "demo_integer_vector_multi_balanced_crt_unrestricted_moduli",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "_fmpz_vec_multi_CRT_ui",
        );
    }
    // The generated cases from mod_entrywise_inverse_properties and
    // mod_power_of_2_entrywise_inverse_properties in malachite-base's UnsignedVector tests and
    // malachite-nz's NaturalVector tests: (vector, modulus or power of 2) pairs, by value and by
    // reference, most of them with a non-invertible element, and the same vectors with only their
    // invertible elements kept.
    for demo_name in [
        "demo_unsigned_vector_mod_entrywise_inverse",
        "demo_unsigned_vector_mod_entrywise_inverse_ref",
        "demo_unsigned_vector_mod_entrywise_inverse_units",
        "demo_unsigned_vector_mod_power_of_2_entrywise_inverse",
        "demo_unsigned_vector_mod_power_of_2_entrywise_inverse_ref",
        "demo_unsigned_vector_mod_power_of_2_entrywise_inverse_odd",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "_nmod_vec_invert");
    }
    for demo_name in [
        "demo_natural_vector_mod_entrywise_inverse",
        "demo_natural_vector_mod_entrywise_inverse_ref",
        "demo_natural_vector_mod_entrywise_inverse_units",
        "demo_natural_vector_mod_power_of_2_entrywise_inverse",
        "demo_natural_vector_mod_power_of_2_entrywise_inverse_ref",
        "demo_natural_vector_mod_power_of_2_entrywise_inverse_odd",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "_nmod_vec_invert");
    }
    // The generated cases from mod_power_of_2_taylor_shift_properties in malachite-base's
    // UnsignedPolynomial tests and malachite-nz's NaturalPolynomial tests: by value, by reference,
    // and in place, with long polynomials, and with shifts of at most 3.
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_taylor_shift_u8",
        "demo_unsigned_polynomial_mod_power_of_2_taylor_shift_u64",
        "demo_unsigned_polynomial_mod_power_of_2_taylor_shift_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_taylor_shift_assign_u64",
        "demo_unsigned_polynomial_mod_power_of_2_taylor_shift_long_u8",
        "demo_unsigned_polynomial_mod_power_of_2_taylor_shift_long_u64",
        "demo_unsigned_polynomial_mod_power_of_2_taylor_shift_small_shift_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_taylor_shift",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_taylor_shift",
        "demo_natural_polynomial_mod_power_of_2_taylor_shift_ref",
        "demo_natural_polynomial_mod_power_of_2_taylor_shift_assign",
        "demo_natural_polynomial_mod_power_of_2_taylor_shift_long",
        "demo_natural_polynomial_mod_power_of_2_taylor_shift_small_shift",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_taylor_shift",
        );
    }
    // The generated cases from mod_taylor_shift_properties in malachite-nz's NaturalPolynomial
    // tests: by value, by reference, and in place, with long polynomials, and with shifts of at
    // most 3.
    for demo_name in [
        "demo_natural_polynomial_mod_taylor_shift",
        "demo_natural_polynomial_mod_taylor_shift_ref",
        "demo_natural_polynomial_mod_taylor_shift_assign",
        "demo_natural_polynomial_mod_taylor_shift_long",
        "demo_natural_polynomial_mod_taylor_shift_small_shift",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_taylor_shift");
    }
    // The generated cases from mod_taylor_shift_properties in malachite-base's UnsignedPolynomial
    // tests, for u8 and u64 coefficients.
    for demo_name in [
        "demo_unsigned_polynomial_mod_taylor_shift_u8",
        "demo_unsigned_polynomial_mod_taylor_shift_u64",
        "demo_unsigned_polynomial_mod_taylor_shift_ref_u64",
        "demo_unsigned_polynomial_mod_taylor_shift_assign_u64",
        "demo_unsigned_polynomial_mod_taylor_shift_long_u8",
        "demo_unsigned_polynomial_mod_taylor_shift_long_u64",
        "demo_unsigned_polynomial_mod_taylor_shift_small_shift_u64",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_taylor_shift");
    }
    // The generated cases from compose_properties in malachite-nz's IntegerPolynomial tests: all
    // six forms, long polynomials, linear inner polynomials, and the Horner and divide-and-conquer
    // kernels.
    for demo_name in [
        "demo_integer_polynomial_compose",
        "demo_integer_polynomial_compose_val_ref",
        "demo_integer_polynomial_compose_ref_val",
        "demo_integer_polynomial_compose_ref_ref",
        "demo_integer_polynomial_compose_assign",
        "demo_integer_polynomial_compose_assign_ref",
        "demo_integer_polynomial_compose_long",
        "demo_integer_polynomial_compose_linear",
        "demo_integer_polynomial_compose_horner",
        "demo_integer_polynomial_compose_divide_and_conquer",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_compose");
    }
    // The generated cases from compose_truncated_properties in malachite-nz's IntegerPolynomial and
    // NaturalPolynomial tests: all six forms, and long lengths reaching all three algorithms.
    for demo_name in [
        "demo_integer_polynomial_compose_truncated",
        "demo_integer_polynomial_compose_truncated_val_ref",
        "demo_integer_polynomial_compose_truncated_ref_val",
        "demo_integer_polynomial_compose_truncated_ref_ref",
        "demo_integer_polynomial_compose_truncated_assign",
        "demo_integer_polynomial_compose_truncated_assign_ref",
        "demo_integer_polynomial_compose_truncated_long",
        "demo_natural_polynomial_compose_truncated",
        "demo_natural_polynomial_compose_truncated_val_ref",
        "demo_natural_polynomial_compose_truncated_ref_val",
        "demo_natural_polynomial_compose_truncated_ref_ref",
        "demo_natural_polynomial_compose_truncated_assign",
        "demo_natural_polynomial_compose_truncated_assign_ref",
        "demo_natural_polynomial_compose_truncated_long",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_compose_series",
        );
    }
    // The generated cases from compose_truncated_properties in malachite-q's RationalPolynomial
    // tests: all six forms, and long lengths.
    for demo_name in [
        "demo_rational_polynomial_compose_truncated",
        "demo_rational_polynomial_compose_truncated_val_ref",
        "demo_rational_polynomial_compose_truncated_ref_val",
        "demo_rational_polynomial_compose_truncated_ref_ref",
        "demo_rational_polynomial_compose_truncated_assign",
        "demo_rational_polynomial_compose_truncated_assign_ref",
        "demo_rational_polynomial_compose_truncated_long",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-q",
            demo_name,
            "fmpq_poly_compose_series",
        );
    }
    // The generated cases from compose_properties in malachite-nz's NaturalPolynomial tests: all
    // six forms, long polynomials, and linear inner polynomials.
    for demo_name in [
        "demo_natural_polynomial_compose",
        "demo_natural_polynomial_compose_val_ref",
        "demo_natural_polynomial_compose_ref_val",
        "demo_natural_polynomial_compose_ref_ref",
        "demo_natural_polynomial_compose_assign",
        "demo_natural_polynomial_compose_assign_ref",
        "demo_natural_polynomial_compose_long",
        "demo_natural_polynomial_compose_linear",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_compose");
    }
    // The generated cases from mod_power_of_2_compose_properties in malachite-base's
    // UnsignedPolynomial tests and malachite-nz's NaturalPolynomial tests: by value, by reference,
    // and in place.
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_compose_u8",
        "demo_unsigned_polynomial_mod_power_of_2_compose_u64",
        "demo_unsigned_polynomial_mod_power_of_2_compose_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_compose_assign_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_compose",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_compose",
        "demo_natural_polynomial_mod_power_of_2_compose_ref",
        "demo_natural_polynomial_mod_power_of_2_compose_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_compose",
        );
    }
    // The power series composition demos of malachite-base's UnsignedPolynomial and malachite-nz's
    // NaturalPolynomial, modulo powers of 2: by value, by reference, in place, and with lengths up
    // to 1000.
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_compose_truncated_u8",
        "demo_unsigned_polynomial_mod_power_of_2_compose_truncated_u64",
        "demo_unsigned_polynomial_mod_power_of_2_compose_truncated_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_compose_truncated_assign_u64",
        "demo_unsigned_polynomial_mod_power_of_2_compose_truncated_long_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_compose_series",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_compose_truncated",
        "demo_natural_polynomial_mod_power_of_2_compose_truncated_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_compose_truncated_assign",
        "demo_natural_polynomial_mod_power_of_2_compose_truncated_long",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_compose_series",
        );
    }
    // The Euclidean division, exact division, power removal, and root division demos of
    // malachite-nz's IntegerPolynomial.
    for demo_name in [
        "demo_integer_polynomial_div_rem",
        "demo_integer_polynomial_div_rem_ref_ref",
        "demo_integer_polynomial_div_assign_rem",
        "demo_integer_polynomial_checked_div_rem",
        "demo_integer_polynomial_checked_div_rem_ref_ref",
        "demo_integer_polynomial_div",
        "demo_integer_polynomial_div_ref_ref",
        "demo_integer_polynomial_div_assign",
        "demo_integer_polynomial_checked_div",
        "demo_integer_polynomial_rem_by_polynomial",
        "demo_integer_polynomial_rem_by_polynomial_ref_ref",
        "demo_integer_polynomial_rem_by_polynomial_assign",
        "demo_integer_polynomial_checked_rem",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_divrem");
    }
    for demo_name in [
        "demo_integer_polynomial_div_exact_by_polynomial",
        "demo_integer_polynomial_div_exact_by_polynomial_ref_ref",
        "demo_integer_polynomial_div_exact_by_polynomial_assign",
        "demo_integer_polynomial_checked_div_exact",
        "demo_integer_polynomial_checked_div_exact_divisible",
        "demo_integer_polynomial_divisible_by",
        "demo_integer_polynomial_divisible_by_ref_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_divexact");
    }
    for demo_name in [
        "demo_integer_polynomial_remove_power",
        "demo_integer_polynomial_remove_power_ref_ref",
        "demo_integer_polynomial_remove_power_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_remove");
    }
    for demo_name in [
        "demo_integer_polynomial_div_root",
        "demo_integer_polynomial_div_root_ref_ref",
        "demo_integer_polynomial_div_root_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_div_root");
    }
    // The pseudo-division demos of malachite-nz's IntegerPolynomial.
    for demo_name in [
        "demo_integer_polynomial_pseudo_div_rem",
        "demo_integer_polynomial_pseudo_div_rem_ref_ref",
        "demo_integer_polynomial_pseudo_div_assign_rem",
        "demo_integer_polynomial_pseudo_div",
        "demo_integer_polynomial_pseudo_div_assign",
        "demo_integer_polynomial_pseudo_rem_ref_ref",
        "demo_integer_polynomial_pseudo_rem_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_pseudo_divrem",
        );
    }
    // The power removal and root division demos of malachite-base's UnsignedPolynomial and
    // malachite-nz's NaturalPolynomial, modulo m and modulo powers of 2.
    for demo_name in [
        "demo_unsigned_polynomial_mod_remove_power_u8",
        "demo_unsigned_polynomial_mod_remove_power_u64",
        "demo_unsigned_polynomial_mod_remove_power_ref_ref_u128",
        "demo_unsigned_polynomial_mod_remove_power_assign_u32",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_remove_power");
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_div_root_u8",
        "demo_unsigned_polynomial_mod_div_root_u64",
        "demo_unsigned_polynomial_mod_div_root_ref_u128",
        "demo_unsigned_polynomial_mod_div_root_assign_u32",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_div_root");
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_remove_power_u8",
        "demo_unsigned_polynomial_mod_power_of_2_remove_power_u64",
        "demo_unsigned_polynomial_mod_power_of_2_remove_power_ref_ref_u128",
        "demo_unsigned_polynomial_mod_power_of_2_remove_power_assign_u32",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_remove_power",
        );
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_div_root_u8",
        "demo_unsigned_polynomial_mod_power_of_2_div_root_u64",
        "demo_unsigned_polynomial_mod_power_of_2_div_root_ref_u128",
        "demo_unsigned_polynomial_mod_power_of_2_div_root_assign_u32",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_div_root",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_remove_power",
        "demo_natural_polynomial_mod_remove_power_ref_ref",
        "demo_natural_polynomial_mod_remove_power_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_remove_power");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_div_root",
        "demo_natural_polynomial_mod_div_root_ref_ref",
        "demo_natural_polynomial_mod_div_root_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_div_root");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_remove_power",
        "demo_natural_polynomial_mod_power_of_2_remove_power_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_remove_power_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_remove_power",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_div_root",
        "demo_natural_polynomial_mod_power_of_2_div_root_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_div_root_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_div_root",
        );
    }
    // The exact division and divisibility demos of malachite-base's UnsignedPolynomial and
    // malachite-nz's NaturalPolynomial, modulo m and modulo powers of 2.
    for demo_name in [
        "demo_unsigned_polynomial_mod_div_exact_u8",
        "demo_unsigned_polynomial_mod_div_exact_u64",
        "demo_unsigned_polynomial_mod_div_exact_ref_ref_u128",
        "demo_unsigned_polynomial_mod_div_exact_assign_u32",
        "demo_unsigned_polynomial_checked_mod_div_exact_u8",
        "demo_unsigned_polynomial_checked_mod_div_exact_ref_ref_u64",
        "demo_unsigned_polynomial_mod_divisible_by_u16",
        "demo_unsigned_polynomial_mod_divisible_by_ref_ref_u64",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_div_exact");
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_div_exact_u8",
        "demo_unsigned_polynomial_mod_power_of_2_div_exact_u64",
        "demo_unsigned_polynomial_mod_power_of_2_div_exact_ref_ref_u128",
        "demo_unsigned_polynomial_mod_power_of_2_div_exact_assign_u32",
        "demo_unsigned_polynomial_checked_mod_power_of_2_div_exact_u8",
        "demo_unsigned_polynomial_checked_mod_power_of_2_div_exact_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_divisible_by_u16",
        "demo_unsigned_polynomial_mod_power_of_2_divisible_by_ref_ref_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_div_exact",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_div_exact",
        "demo_natural_polynomial_mod_div_exact_ref_ref",
        "demo_natural_polynomial_mod_div_exact_assign",
        "demo_natural_polynomial_checked_mod_div_exact",
        "demo_natural_polynomial_checked_mod_div_exact_ref_ref",
        "demo_natural_polynomial_mod_divisible_by",
        "demo_natural_polynomial_mod_divisible_by_ref_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_div_exact");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_div_exact",
        "demo_natural_polynomial_mod_power_of_2_div_exact_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_div_exact_assign",
        "demo_natural_polynomial_checked_mod_power_of_2_div_exact",
        "demo_natural_polynomial_checked_mod_power_of_2_div_exact_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_divisible_by",
        "demo_natural_polynomial_mod_power_of_2_divisible_by_ref_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_div_exact",
        );
    }
    // The Euclidean division demos of malachite-base's UnsignedPolynomial and malachite-nz's
    // NaturalPolynomial, modulo m and modulo powers of 2: quotient and remainder, quotient, and
    // remainder, by value, by reference, in place, and checked.
    for demo_name in [
        "demo_unsigned_polynomial_mod_div_rem_u8",
        "demo_unsigned_polynomial_mod_div_rem_u64",
        "demo_unsigned_polynomial_mod_div_rem_ref_ref_u128",
        "demo_unsigned_polynomial_mod_div_assign_rem_u64",
        "demo_unsigned_polynomial_checked_mod_div_rem_u8",
        "demo_unsigned_polynomial_checked_mod_div_rem_ref_ref_u64",
        "demo_unsigned_polynomial_mod_quotient_u32",
        "demo_unsigned_polynomial_mod_quotient_assign_u64",
        "demo_unsigned_polynomial_checked_mod_quotient_u8",
        "demo_unsigned_polynomial_mod_rem_u16",
        "demo_unsigned_polynomial_mod_rem_assign_u64",
        "demo_unsigned_polynomial_checked_mod_rem_ref_ref_u8",
        "demo_unsigned_polynomial_mod_div_rem_precomputed_u8",
        "demo_unsigned_polynomial_mod_div_rem_precomputed_u64",
        "demo_unsigned_polynomial_mod_div_rem_precomputed_ref_ref_u128",
        "demo_unsigned_polynomial_mod_div_assign_rem_precomputed_u32",
        "demo_unsigned_polynomial_mod_quotient_precomputed_u16",
        "demo_unsigned_polynomial_mod_quotient_precomputed_assign_u64",
        "demo_unsigned_polynomial_mod_rem_precomputed_ref_ref_u64",
        "demo_unsigned_polynomial_mod_rem_precomputed_assign_u8",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_div_rem");
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_div_rem_u8",
        "demo_unsigned_polynomial_mod_power_of_2_div_rem_u64",
        "demo_unsigned_polynomial_mod_power_of_2_div_rem_ref_ref_u128",
        "demo_unsigned_polynomial_mod_power_of_2_div_assign_rem_u64",
        "demo_unsigned_polynomial_checked_mod_power_of_2_div_rem_u8",
        "demo_unsigned_polynomial_checked_mod_power_of_2_div_rem_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_quotient_u32",
        "demo_unsigned_polynomial_mod_power_of_2_quotient_assign_u64",
        "demo_unsigned_polynomial_checked_mod_power_of_2_quotient_u8",
        "demo_unsigned_polynomial_mod_power_of_2_rem_u16",
        "demo_unsigned_polynomial_mod_power_of_2_rem_assign_u64",
        "demo_unsigned_polynomial_checked_mod_power_of_2_rem_ref_ref_u8",
        "demo_unsigned_polynomial_mod_power_of_2_div_rem_precomputed_u8",
        "demo_unsigned_polynomial_mod_power_of_2_div_rem_precomputed_u64",
        "demo_unsigned_polynomial_mod_power_of_2_div_rem_precomputed_ref_ref_u128",
        "demo_unsigned_polynomial_mod_power_of_2_div_assign_rem_precomputed_u32",
        "demo_unsigned_polynomial_mod_power_of_2_quotient_precomputed_u16",
        "demo_unsigned_polynomial_mod_power_of_2_quotient_precomputed_assign_u64",
        "demo_unsigned_polynomial_mod_power_of_2_rem_precomputed_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_rem_precomputed_assign_u8",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_div_rem",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_div_rem",
        "demo_natural_polynomial_mod_div_rem_ref_ref",
        "demo_natural_polynomial_mod_div_assign_rem",
        "demo_natural_polynomial_checked_mod_div_rem",
        "demo_natural_polynomial_checked_mod_div_rem_ref_ref",
        "demo_natural_polynomial_mod_quotient",
        "demo_natural_polynomial_mod_quotient_assign",
        "demo_natural_polynomial_checked_mod_quotient_ref_ref",
        "demo_natural_polynomial_mod_rem_ref_ref",
        "demo_natural_polynomial_mod_rem_assign",
        "demo_natural_polynomial_checked_mod_rem",
        "demo_natural_polynomial_mod_div_rem_precomputed",
        "demo_natural_polynomial_mod_div_rem_precomputed_ref_ref",
        "demo_natural_polynomial_mod_div_assign_rem_precomputed",
        "demo_natural_polynomial_mod_quotient_precomputed",
        "demo_natural_polynomial_mod_quotient_precomputed_assign",
        "demo_natural_polynomial_mod_rem_precomputed_ref_ref",
        "demo_natural_polynomial_mod_rem_precomputed_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_div_rem");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_div_rem",
        "demo_natural_polynomial_mod_power_of_2_div_rem_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_div_assign_rem",
        "demo_natural_polynomial_checked_mod_power_of_2_div_rem",
        "demo_natural_polynomial_checked_mod_power_of_2_div_rem_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_quotient",
        "demo_natural_polynomial_mod_power_of_2_quotient_assign",
        "demo_natural_polynomial_checked_mod_power_of_2_quotient_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_rem_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_rem_assign",
        "demo_natural_polynomial_checked_mod_power_of_2_rem",
        "demo_natural_polynomial_mod_power_of_2_div_rem_precomputed",
        "demo_natural_polynomial_mod_power_of_2_div_rem_precomputed_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_div_assign_rem_precomputed",
        "demo_natural_polynomial_mod_power_of_2_quotient_precomputed",
        "demo_natural_polynomial_mod_power_of_2_quotient_precomputed_assign",
        "demo_natural_polynomial_mod_power_of_2_rem_precomputed_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_rem_precomputed_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_div_rem",
        );
    }
    // The demos of multiplication modulo a polynomial of malachite-base's UnsignedPolynomial and
    // malachite-nz's NaturalPolynomial, with coefficients modulo m and modulo powers of 2: by
    // value, by reference, in place, and with precomputed data.
    for demo_name in [
        "demo_unsigned_polynomial_mod_mul_mod_polynomial_u8",
        "demo_unsigned_polynomial_mod_mul_mod_polynomial_ref_ref_u64",
        "demo_unsigned_polynomial_mod_mul_mod_polynomial_assign_u128",
        "demo_unsigned_polynomial_mod_mul_mod_polynomial_precomputed_u8",
        "demo_unsigned_polynomial_mod_mul_mod_polynomial_precomputed_ref_ref_u64",
        "demo_unsigned_polynomial_mod_mul_mod_polynomial_precomputed_assign_u128",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_mul_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_mul_mod_polynomial_u8",
        "demo_unsigned_polynomial_mod_power_of_2_mul_mod_polynomial_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_mul_mod_polynomial_assign_u128",
        "demo_unsigned_polynomial_mod_power_of_2_mul_mod_polynomial_precomputed_u8",
        "demo_unsigned_polynomial_mod_power_of_2_mul_mod_polynomial_precomputed_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_mul_mod_polynomial_precomputed_assign_u128",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_mul_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_mul_mod_polynomial",
        "demo_natural_polynomial_mod_mul_mod_polynomial_ref_ref",
        "demo_natural_polynomial_mod_mul_mod_polynomial_assign",
        "demo_natural_polynomial_mod_mul_mod_polynomial_precomputed",
        "demo_natural_polynomial_mod_mul_mod_polynomial_precomputed_ref_ref",
        "demo_natural_polynomial_mod_mul_mod_polynomial_precomputed_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_mul_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_mul_mod_polynomial",
        "demo_natural_polynomial_mod_power_of_2_mul_mod_polynomial_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_mul_mod_polynomial_assign",
        "demo_natural_polynomial_mod_power_of_2_mul_mod_polynomial_precomputed",
        "demo_natural_polynomial_mod_power_of_2_mul_mod_polynomial_precomputed_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_mul_mod_polynomial_precomputed_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_mul_mod_polynomial",
        );
    }
    // The demos of composition modulo a polynomial of malachite-base's UnsignedPolynomial and
    // malachite-nz's NaturalPolynomial, with coefficients modulo m and modulo powers of 2: by
    // value, by reference, in place, and with precomputed data.
    for demo_name in [
        "demo_unsigned_polynomial_mod_compose_mod_polynomial_u8",
        "demo_unsigned_polynomial_mod_compose_mod_polynomial_ref_ref_u64",
        "demo_unsigned_polynomial_mod_compose_mod_polynomial_assign_u128",
        "demo_unsigned_polynomial_mod_compose_mod_polynomial_precomputed_u8",
        "demo_unsigned_polynomial_mod_compose_mod_polynomial_precomputed_ref_ref_u64",
        "demo_unsigned_polynomial_mod_compose_mod_polynomial_precomputed_assign_u128",
        "demo_unsigned_polynomial_mod_compose_mod_polynomial_precomputed_powers_u8",
        "demo_unsigned_polynomial_mod_compose_mod_polynomial_precomputed_powers_ref_ref_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_compose_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_compose_mod_polynomial_u8",
        "demo_unsigned_polynomial_mod_power_of_2_compose_mod_polynomial_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_compose_mod_polynomial_assign_u128",
        "demo_unsigned_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_u8",
        "demo_unsigned_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_assign_u128",
        "demo_unsigned_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_powers_u8",
        "demo_unsigned_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_powers_ref_ref_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_compose_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_compose_mod_polynomial",
        "demo_natural_polynomial_mod_compose_mod_polynomial_ref_ref",
        "demo_natural_polynomial_mod_compose_mod_polynomial_assign",
        "demo_natural_polynomial_mod_compose_mod_polynomial_precomputed",
        "demo_natural_polynomial_mod_compose_mod_polynomial_precomputed_ref_ref",
        "demo_natural_polynomial_mod_compose_mod_polynomial_precomputed_assign",
        "demo_natural_polynomial_mod_compose_mod_polynomial_precomputed_powers",
        "demo_natural_polynomial_mod_compose_mod_polynomial_precomputed_powers_ref_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_compose_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_compose_mod_polynomial",
        "demo_natural_polynomial_mod_power_of_2_compose_mod_polynomial_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_compose_mod_polynomial_assign",
        "demo_natural_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed",
        "demo_natural_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_assign",
        "demo_natural_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_powers",
        "demo_natural_polynomial_mod_power_of_2_compose_mod_polynomial_precomputed_powers_ref_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_compose_mod_polynomial",
        );
    }
    // The demos of series reversion of malachite-base's UnsignedPolynomial and malachite-nz's
    // NaturalPolynomial, with coefficients modulo m and modulo powers of 2, of malachite-nz's
    // IntegerPolynomial, and of malachite-q's RationalPolynomial: by value and by reference.
    for demo_name in [
        "demo_unsigned_polynomial_mod_compositional_inverse_truncated_u8",
        "demo_unsigned_polynomial_mod_compositional_inverse_truncated_ref_u64",
        "demo_unsigned_polynomial_mod_compositional_inverse_truncated_u128",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_revert_series");
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_compositional_inverse_truncated_u8",
        "demo_unsigned_polynomial_mod_power_of_2_compositional_inverse_truncated_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_compositional_inverse_truncated_u128",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_revert_series",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_compositional_inverse_truncated",
        "demo_natural_polynomial_mod_compositional_inverse_truncated_val_ref",
        "demo_natural_polynomial_mod_compositional_inverse_truncated_ref_val",
        "demo_natural_polynomial_mod_compositional_inverse_truncated_ref_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_revert_series");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_compositional_inverse_truncated",
        "demo_natural_polynomial_mod_power_of_2_compositional_inverse_truncated_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_revert_series",
        );
    }
    for demo_name in [
        "demo_integer_polynomial_compositional_inverse_truncated",
        "demo_integer_polynomial_compositional_inverse_truncated_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_revert_series",
        );
    }
    for demo_name in [
        "demo_rational_polynomial_compositional_inverse_truncated",
        "demo_rational_polynomial_compositional_inverse_truncated_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-q",
            demo_name,
            "fmpq_poly_revert_series",
        );
    }
    // The demos of powering modulo a polynomial of malachite-base's UnsignedPolynomial and
    // malachite-nz's NaturalPolynomial, with coefficients modulo m and modulo powers of 2: by
    // value, by reference, in place, and with precomputed data.
    for demo_name in [
        "demo_unsigned_polynomial_mod_pow_mod_polynomial_u8",
        "demo_unsigned_polynomial_mod_pow_mod_polynomial_ref_ref_u64",
        "demo_unsigned_polynomial_mod_pow_mod_polynomial_assign_u128",
        "demo_unsigned_polynomial_mod_pow_mod_polynomial_precomputed_u8",
        "demo_unsigned_polynomial_mod_pow_mod_polynomial_precomputed_ref_ref_u64",
        "demo_unsigned_polynomial_mod_pow_mod_polynomial_precomputed_assign_u128",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_pow_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_pow_mod_polynomial_u8",
        "demo_unsigned_polynomial_mod_power_of_2_pow_mod_polynomial_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_pow_mod_polynomial_assign_u128",
        "demo_unsigned_polynomial_mod_power_of_2_pow_mod_polynomial_precomputed_u8",
        "demo_unsigned_polynomial_mod_power_of_2_pow_mod_polynomial_precomputed_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_pow_mod_polynomial_precomputed_assign_u128",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_pow_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_pow_mod_polynomial",
        "demo_natural_polynomial_mod_pow_mod_polynomial_ref_ref",
        "demo_natural_polynomial_mod_pow_mod_polynomial_assign",
        "demo_natural_polynomial_mod_pow_mod_polynomial_precomputed",
        "demo_natural_polynomial_mod_pow_mod_polynomial_precomputed_ref_ref",
        "demo_natural_polynomial_mod_pow_mod_polynomial_precomputed_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_pow_mod_polynomial",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_pow_mod_polynomial",
        "demo_natural_polynomial_mod_power_of_2_pow_mod_polynomial_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_pow_mod_polynomial_assign",
        "demo_natural_polynomial_mod_power_of_2_pow_mod_polynomial_precomputed",
        "demo_natural_polynomial_mod_power_of_2_pow_mod_polynomial_precomputed_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_pow_mod_polynomial_precomputed_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_pow_mod_polynomial",
        );
    }
    // The power series division demos of malachite-base's UnsignedPolynomial and malachite-nz's
    // NaturalPolynomial, modulo m and modulo powers of 2: by value, by reference, in place,
    // checked, and with lengths up to 1000.
    for demo_name in [
        "demo_unsigned_polynomial_mod_div_truncated_u8",
        "demo_unsigned_polynomial_mod_div_truncated_u64",
        "demo_unsigned_polynomial_mod_div_truncated_ref_ref_u128",
        "demo_unsigned_polynomial_mod_div_truncated_assign_u64",
        "demo_unsigned_polynomial_checked_mod_div_truncated_u8",
        "demo_unsigned_polynomial_checked_mod_div_truncated_ref_ref_u64",
        "demo_unsigned_polynomial_mod_div_truncated_long_u64",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_div_series");
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_div_truncated_u8",
        "demo_unsigned_polynomial_mod_power_of_2_div_truncated_u64",
        "demo_unsigned_polynomial_mod_power_of_2_div_truncated_ref_ref_u128",
        "demo_unsigned_polynomial_mod_power_of_2_div_truncated_assign_u64",
        "demo_unsigned_polynomial_checked_mod_power_of_2_div_truncated_u8",
        "demo_unsigned_polynomial_checked_mod_power_of_2_div_truncated_ref_ref_u64",
        "demo_unsigned_polynomial_mod_power_of_2_div_truncated_long_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_div_series",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_div_truncated",
        "demo_natural_polynomial_mod_div_truncated_ref_ref",
        "demo_natural_polynomial_mod_div_truncated_assign",
        "demo_natural_polynomial_checked_mod_div_truncated",
        "demo_natural_polynomial_checked_mod_div_truncated_ref_ref",
        "demo_natural_polynomial_mod_div_truncated_long",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_div_series");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_div_truncated",
        "demo_natural_polynomial_mod_power_of_2_div_truncated_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_div_truncated_assign",
        "demo_natural_polynomial_checked_mod_power_of_2_div_truncated",
        "demo_natural_polynomial_checked_mod_power_of_2_div_truncated_ref_ref",
        "demo_natural_polynomial_mod_power_of_2_div_truncated_long",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_div_series",
        );
    }
    // The power series inversion demos of malachite-base's UnsignedPolynomial and malachite-nz's
    // NaturalPolynomial, modulo m and modulo powers of 2: by value, by reference, and with lengths
    // up to 1000.
    for demo_name in [
        "demo_unsigned_polynomial_mod_inverse_truncated_u8",
        "demo_unsigned_polynomial_mod_inverse_truncated_u64",
        "demo_unsigned_polynomial_mod_inverse_truncated_ref_u128",
        "demo_unsigned_polynomial_mod_inverse_truncated_long_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_inverse_series",
        );
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_inverse_truncated_u8",
        "demo_unsigned_polynomial_mod_power_of_2_inverse_truncated_u64",
        "demo_unsigned_polynomial_mod_power_of_2_inverse_truncated_ref_u128",
        "demo_unsigned_polynomial_mod_power_of_2_inverse_truncated_long_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_inverse_series",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_inverse_truncated",
        "demo_natural_polynomial_mod_inverse_truncated_val_ref",
        "demo_natural_polynomial_mod_inverse_truncated_ref_ref",
        "demo_natural_polynomial_mod_inverse_truncated_long",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_inverse_series");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_inverse_truncated",
        "demo_natural_polynomial_mod_power_of_2_inverse_truncated_ref",
        "demo_natural_polynomial_mod_power_of_2_inverse_truncated_long",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_inverse_series",
        );
    }
    // The power series composition demos of malachite-base's UnsignedPolynomial and malachite-nz's
    // NaturalPolynomial, modulo m: by value, by reference, in place, and with lengths up to 1000.
    for demo_name in [
        "demo_unsigned_polynomial_mod_compose_truncated_u8",
        "demo_unsigned_polynomial_mod_compose_truncated_u64",
        "demo_unsigned_polynomial_mod_compose_truncated_ref_ref_u64",
        "demo_unsigned_polynomial_mod_compose_truncated_assign_ref_u64",
        "demo_unsigned_polynomial_mod_compose_truncated_long_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_compose_series",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_compose_truncated",
        "demo_natural_polynomial_mod_compose_truncated_val_ref",
        "demo_natural_polynomial_mod_compose_truncated_ref_ref",
        "demo_natural_polynomial_mod_compose_truncated_assign_ref",
        "demo_natural_polynomial_mod_compose_truncated_long",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_compose_series");
    }
    // The generated cases from mod_compose_properties in malachite-base's UnsignedPolynomial tests
    // and malachite-nz's NaturalPolynomial tests: by value, by reference, and in place.
    for demo_name in [
        "demo_unsigned_polynomial_mod_compose_u8",
        "demo_unsigned_polynomial_mod_compose_u64",
        "demo_unsigned_polynomial_mod_compose_ref_u64",
        "demo_unsigned_polynomial_mod_compose_assign_u64",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_compose");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_compose",
        "demo_natural_polynomial_mod_compose_ref",
        "demo_natural_polynomial_mod_compose_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_compose");
    }
    // Multipoint evaluation, plain and with precomputed subproduct trees, modulo m and modulo 2^k,
    // against fmpz_mod_poly_evaluate_fmpz_vec and nmod_poly_evaluate_nmod_vec_fast.
    for demo_name in [
        "demo_unsigned_polynomial_mod_evaluate_many",
        "demo_unsigned_polynomial_mod_evaluate_many_precomputed_u8",
        "demo_unsigned_polynomial_mod_evaluate_many_precomputed_u64",
        "demo_unsigned_polynomial_mod_evaluate_many_precomputed_ref_u64",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_evaluate_many");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_evaluate_many",
        "demo_natural_polynomial_mod_evaluate_many_precomputed",
        "demo_natural_polynomial_mod_evaluate_many_precomputed_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_evaluate_many");
    }
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_evaluate_many_u8",
        "demo_unsigned_polynomial_mod_power_of_2_evaluate_many_u64",
        "demo_unsigned_polynomial_mod_power_of_2_evaluate_many_precomputed_u64",
        "demo_unsigned_polynomial_mod_power_of_2_evaluate_many_precomputed_ref_u64",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_evaluate_many",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_evaluate_many",
        "demo_natural_polynomial_mod_power_of_2_evaluate_many_precomputed",
        "demo_natural_polynomial_mod_power_of_2_evaluate_many_precomputed_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_power_of_2_evaluate_many",
        );
    }
    // Products of linear factors modulo m and modulo 2^k, against
    // fmpz_mod_poly_product_roots_fmpz_vec and nmod_poly_product_roots_nmod_vec, and over the
    // integers and rationals, against fmpz_poly_product_roots_fmpz_vec and
    // fmpz_poly_product_roots_fmpq_vec.
    for demo_name in [
        "demo_unsigned_polynomial_mod_from_roots_u8",
        "demo_unsigned_polynomial_mod_from_roots_u64",
        "demo_unsigned_polynomial_mod_power_of_2_from_roots_u8",
        "demo_unsigned_polynomial_mod_power_of_2_from_roots_u64",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_from_roots");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_from_roots",
        "demo_natural_polynomial_mod_from_roots_ref",
        "demo_natural_polynomial_mod_power_of_2_from_roots",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_from_roots");
    }
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_integer_polynomial_from_roots",
        "from_roots",
    );
    for demo_name in [
        "demo_integer_polynomial_from_rational_roots",
        "demo_rational_polynomial_from_roots",
    ] {
        check_demo_against_flint(&oracle, "../malachite-q", demo_name, "from_roots");
    }
    // GCDs, extended GCDs, and LCMs modulo m and modulo 2^k, against fmpz_mod_poly's Euclidean
    // functions, which report non-invertible leading coefficients as Malachite's checked functions
    // do, and, for the panicking functions' prime moduli, against fmpz_mod_poly_gcd,
    // fmpz_mod_poly_xgcd, nmod_poly_gcd, and nmod_poly_xgcd.
    for demo_name in [
        "demo_unsigned_polynomial_mod_gcd_u8",
        "demo_unsigned_polynomial_mod_gcd_u64",
        "demo_unsigned_polynomial_mod_gcd_ref_ref_u32",
        "demo_unsigned_polynomial_mod_gcd_assign_u16",
        "demo_unsigned_polynomial_checked_mod_gcd_u8",
        "demo_unsigned_polynomial_checked_mod_gcd_u64",
        "demo_unsigned_polynomial_checked_mod_gcd_ref_ref_u128",
        "demo_unsigned_polynomial_mod_extended_gcd_u8",
        "demo_unsigned_polynomial_mod_extended_gcd_u64",
        "demo_unsigned_polynomial_mod_extended_gcd_ref_ref_u32",
        "demo_unsigned_polynomial_checked_mod_extended_gcd_u8",
        "demo_unsigned_polynomial_checked_mod_extended_gcd_u64",
        "demo_unsigned_polynomial_checked_mod_extended_gcd_ref_ref_u128",
        "demo_unsigned_polynomial_mod_lcm_u8",
        "demo_unsigned_polynomial_mod_lcm_u64",
        "demo_unsigned_polynomial_mod_lcm_ref_ref_u32",
        "demo_unsigned_polynomial_mod_lcm_assign_u16",
        "demo_unsigned_polynomial_checked_mod_lcm_u8",
        "demo_unsigned_polynomial_checked_mod_lcm_u64",
        "demo_unsigned_polynomial_checked_mod_lcm_ref_ref_u128",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "mod_gcd");
    }
    for demo_name in [
        "demo_natural_polynomial_mod_gcd",
        "demo_natural_polynomial_mod_gcd_ref_ref",
        "demo_natural_polynomial_mod_gcd_assign",
        "demo_natural_polynomial_checked_mod_gcd",
        "demo_natural_polynomial_checked_mod_gcd_ref_ref",
        "demo_natural_polynomial_mod_extended_gcd",
        "demo_natural_polynomial_mod_extended_gcd_ref_ref",
        "demo_natural_polynomial_checked_mod_extended_gcd",
        "demo_natural_polynomial_checked_mod_extended_gcd_ref_ref",
        "demo_natural_polynomial_mod_lcm",
        "demo_natural_polynomial_mod_lcm_ref_ref",
        "demo_natural_polynomial_mod_lcm_assign",
        "demo_natural_polynomial_checked_mod_lcm",
        "demo_natural_polynomial_checked_mod_lcm_ref_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_gcd");
    }
    for demo_name in [
        "demo_unsigned_polynomial_checked_mod_power_of_2_gcd_u8",
        "demo_unsigned_polynomial_checked_mod_power_of_2_gcd_u64",
        "demo_unsigned_polynomial_checked_mod_power_of_2_gcd_ref_ref_u128",
        "demo_unsigned_polynomial_checked_mod_power_of_2_extended_gcd_u8",
        "demo_unsigned_polynomial_checked_mod_power_of_2_extended_gcd_u64",
        "demo_unsigned_polynomial_checked_mod_power_of_2_extended_gcd_ref_ref_u128",
        "demo_unsigned_polynomial_checked_mod_power_of_2_lcm_u8",
        "demo_unsigned_polynomial_checked_mod_power_of_2_lcm_u64",
        "demo_unsigned_polynomial_checked_mod_power_of_2_lcm_ref_ref_u128",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "mod_power_of_2_gcd",
        );
    }
    for demo_name in [
        "demo_natural_polynomial_checked_mod_power_of_2_gcd",
        "demo_natural_polynomial_checked_mod_power_of_2_gcd_ref_ref",
        "demo_natural_polynomial_checked_mod_power_of_2_extended_gcd",
        "demo_natural_polynomial_checked_mod_power_of_2_extended_gcd_ref_ref",
        "demo_natural_polynomial_checked_mod_power_of_2_lcm",
        "demo_natural_polynomial_checked_mod_power_of_2_lcm_ref_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "mod_power_of_2_gcd");
    }
    // GCDs and LCMs over the integers, against fmpz_poly_gcd and fmpz_poly_lcm, and GCDs, extended
    // GCDs, and LCMs over the rationals, against fmpq_poly_gcd, fmpq_poly_xgcd, and fmpq_poly_lcm.
    for demo_name in [
        "demo_integer_polynomial_gcd",
        "demo_integer_polynomial_gcd_ref_ref",
        "demo_integer_polynomial_gcd_assign",
        "demo_integer_polynomial_lcm",
        "demo_integer_polynomial_lcm_ref_ref",
        "demo_integer_polynomial_lcm_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "polynomial_gcd");
    }
    for demo_name in [
        "demo_rational_polynomial_gcd",
        "demo_rational_polynomial_gcd_ref_ref",
        "demo_rational_polynomial_gcd_assign",
        "demo_rational_polynomial_extended_gcd",
        "demo_rational_polynomial_extended_gcd_ref_ref",
        "demo_rational_polynomial_lcm",
        "demo_rational_polynomial_lcm_ref_ref",
        "demo_rational_polynomial_lcm_assign",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-q",
            demo_name,
            "rational_polynomial_gcd",
        );
    }
    // The generated cases from compose_properties in malachite-q's RationalPolynomial tests: all
    // six forms, long polynomials, and linear inner polynomials.
    for demo_name in [
        "demo_rational_polynomial_compose",
        "demo_rational_polynomial_compose_val_ref",
        "demo_rational_polynomial_compose_ref_val",
        "demo_rational_polynomial_compose_ref_ref",
        "demo_rational_polynomial_compose_assign",
        "demo_rational_polynomial_compose_assign_ref",
        "demo_rational_polynomial_compose_long",
        "demo_rational_polynomial_compose_linear",
    ] {
        check_demo_against_flint(&oracle, "../malachite-q", demo_name, "fmpq_poly_compose");
    }
    // The generated cases from taylor_shift_properties in malachite-q's RationalPolynomial tests:
    // by value, by reference, and in place, with long polynomials, and with integer shifts.
    for demo_name in [
        "demo_rational_polynomial_taylor_shift",
        "demo_rational_polynomial_taylor_shift_ref",
        "demo_rational_polynomial_taylor_shift_assign",
        "demo_rational_polynomial_taylor_shift_long",
        "demo_rational_polynomial_taylor_shift_integer_shift",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-q",
            demo_name,
            "fmpq_poly_taylor_shift",
        );
    }
    // The generated cases from taylor_shift_properties in malachite-nz's IntegerPolynomial and
    // NaturalPolynomial tests: by value, by reference, and in place, with long polynomials, and
    // with shifts between -3 and 3, so that the special shifts 0, 1, and -1 are common.
    for demo_name in [
        "demo_integer_polynomial_taylor_shift",
        "demo_integer_polynomial_taylor_shift_ref",
        "demo_integer_polynomial_taylor_shift_assign",
        "demo_integer_polynomial_taylor_shift_long",
        "demo_integer_polynomial_taylor_shift_small_shift",
        "demo_natural_polynomial_taylor_shift",
        "demo_natural_polynomial_taylor_shift_ref",
        "demo_natural_polynomial_taylor_shift_assign",
        "demo_natural_polynomial_taylor_shift_long",
        "demo_natural_polynomial_taylor_shift_small_shift",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_taylor_shift",
        );
    }
    // The generated cases from mod_div_properties and mod_power_of_2_div_properties in
    // malachite-base's UnsignedVector tests and malachite-nz's NaturalVector tests: (vector,
    // divisor, modulus or power of 2) triples, by value and by reference, and the same with only
    // invertible divisors, the case FLINT's function handles.
    for demo_name in [
        "demo_unsigned_vector_mod_div",
        "demo_unsigned_vector_mod_div_ref",
        "demo_unsigned_vector_mod_div_invertible_divisor",
        "demo_unsigned_vector_mod_power_of_2_div",
        "demo_unsigned_vector_mod_power_of_2_div_ref",
        "demo_unsigned_vector_mod_power_of_2_div_odd_divisor",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "_fmpz_mod_vec_scalar_div_fmpz_mod",
        );
    }
    for demo_name in [
        "demo_natural_vector_mod_div",
        "demo_natural_vector_mod_div_ref",
        "demo_natural_vector_mod_div_invertible_divisor",
        "demo_natural_vector_mod_power_of_2_div",
        "demo_natural_vector_mod_power_of_2_div_ref",
        "demo_natural_vector_mod_power_of_2_div_odd_divisor",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "_fmpz_mod_vec_scalar_div_fmpz_mod",
        );
    }
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_rising_factorial",
        "fmpz_rfac",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_integer_rising_factorial",
        "fmpz_rfac",
    );
    for demo_name in [
        "demo_natural_product_of_unsigneds",
        "demo_natural_product_of_unsigneds_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "_fmpz_ui_vec_prod");
    }
    for demo_name in [
        "demo_integer_vector_content_chained",
        "demo_integer_vector_content_chained_ref_ref",
        "demo_natural_vector_content_chained",
        "demo_natural_vector_content_chained_val_ref",
        "demo_natural_vector_content_chained_ref_val",
        "demo_natural_vector_content_chained_ref_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "_fmpz_vec_content_chained",
        );
    }
    for demo_name in [
        "demo_natural_vector_to_element_lcm",
        "demo_natural_vector_into_element_lcm",
        "demo_integer_vector_to_element_lcm",
        "demo_integer_vector_into_element_lcm",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "_fmpz_vec_lcm");
    }
    // `BigExponentFloat`'s basic functions (FLINT's `arf_t`).
    for (demo_name, flint_mode) in [
        ("demo_big_exponent_float_is_nan_debug", "arf_classification"),
        (
            "demo_big_exponent_float_is_finite_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_is_infinite_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_is_zero_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_is_normal_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_is_sign_positive_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_is_sign_negative_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_classify_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_into_non_nan_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_to_non_nan_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_into_finite_debug",
            "arf_classification",
        ),
        (
            "demo_big_exponent_float_to_finite_debug",
            "arf_classification",
        ),
        ("demo_big_exponent_float_get_exponent_debug", "arf_get"),
        ("demo_big_exponent_float_get_prec_debug", "arf_get"),
        ("demo_big_exponent_float_to_significand_debug", "arf_get"),
        ("demo_big_exponent_float_into_significand_debug", "arf_get"),
        ("demo_big_exponent_float_significand_ref_debug", "arf_get"),
        ("demo_big_exponent_float_complexity_debug", "arf_get"),
        ("demo_big_exponent_float_significant_bits_debug", "arf_get"),
        (
            "demo_big_exponent_float_round_to_prec_round_debug",
            "arf_set_round",
        ),
        (
            "demo_big_exponent_float_round_to_prec_round_ref_debug",
            "arf_set_round",
        ),
        (
            "demo_big_exponent_float_round_to_prec_round_assign_debug",
            "arf_set_round",
        ),
        (
            "demo_big_exponent_float_round_to_prec_debug",
            "arf_set_round",
        ),
        (
            "demo_big_exponent_float_round_to_prec_ref_debug",
            "arf_set_round",
        ),
        (
            "demo_big_exponent_float_round_to_prec_assign_debug",
            "arf_set_round",
        ),
        ("demo_big_exponent_float_to_lower_hex_string", "arf_hex"),
        ("demo_big_exponent_float_to_upper_hex_string", "arf_hex"),
        ("demo_big_exponent_float_debug", "arf_hex"),
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, flint_mode);
    }
    // `BigExponentFloat`'s conversions (FLINT's `arf_t`).
    for (demo_name, flint_mode) in [
        ("demo_big_exponent_float_from_natural_debug", "arf_set_fmpz"),
        (
            "demo_big_exponent_float_from_natural_prec_round_debug",
            "arf_set_fmpz",
        ),
        (
            "demo_big_exponent_float_from_natural_prec_debug",
            "arf_set_fmpz",
        ),
        ("demo_big_exponent_float_from_integer_debug", "arf_set_fmpz"),
        (
            "demo_big_exponent_float_from_integer_prec_round_debug",
            "arf_set_fmpz",
        ),
        (
            "demo_big_exponent_float_from_integer_prec_debug",
            "arf_set_fmpz",
        ),
        ("demo_big_exponent_float_from_u64_debug", "arf_set_fmpz"),
        ("demo_big_exponent_float_from_i64_debug", "arf_set_fmpz"),
        (
            "demo_big_exponent_float_const_from_unsigned_debug",
            "arf_set_fmpz",
        ),
        (
            "demo_big_exponent_float_const_from_signed_debug",
            "arf_set_fmpz",
        ),
        (
            "demo_big_exponent_float_from_unsigned_prec_round_debug",
            "arf_set_fmpz",
        ),
        (
            "demo_big_exponent_float_from_signed_prec_round_debug",
            "arf_set_fmpz",
        ),
        ("demo_big_exponent_float_from_f64_debug", "arf_set_d"),
        (
            "demo_big_exponent_float_from_primitive_float_prec_round_debug",
            "arf_set_d",
        ),
        (
            "demo_big_exponent_float_from_rational_prec_round_debug",
            "arf_fmpq",
        ),
        (
            "demo_big_exponent_float_from_rational_prec_debug",
            "arf_fmpq",
        ),
        (
            "demo_big_exponent_float_try_from_rational_debug",
            "arf_fmpq",
        ),
        (
            "demo_big_exponent_float_convertible_from_rational",
            "arf_fmpq",
        ),
        (
            "demo_big_exponent_float_natural_rounding_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_natural_try_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_natural_convertible_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_integer_rounding_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_integer_try_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_integer_convertible_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_rational_try_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_rational_convertible_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_gaussian_integer_try_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_gaussian_integer_convertible_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_gaussian_rational_try_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_gaussian_rational_convertible_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_u64_rounding_from_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_i64_rounding_from_debug",
            "arf_get_fmpz",
        ),
        ("demo_big_exponent_float_u64_try_from_debug", "arf_get_fmpz"),
        ("demo_big_exponent_float_i64_try_from_debug", "arf_get_fmpz"),
        (
            "demo_big_exponent_float_u64_convertible_from_debug",
            "arf_get_fmpz",
        ),
        ("demo_big_exponent_float_is_integer_debug", "arf_get_fmpz"),
        ("demo_big_exponent_float_is_real_debug", "arf_get_fmpz"),
        (
            "demo_big_exponent_float_is_gaussian_integer_debug",
            "arf_get_fmpz",
        ),
        (
            "demo_big_exponent_float_f64_rounding_from_debug",
            "arf_get_d",
        ),
        ("demo_big_exponent_float_f64_try_from_debug", "arf_get_d"),
        (
            "demo_big_exponent_float_f64_convertible_from_debug",
            "arf_get_d",
        ),
        (
            "demo_big_exponent_float_raw_mantissa_and_exponent_debug",
            "arf_mantissa",
        ),
        (
            "demo_big_exponent_float_integer_mantissa_and_exponent_debug",
            "arf_mantissa",
        ),
        (
            "demo_big_exponent_float_from_integer_mantissa_and_exponent_debug",
            "arf_mantissa",
        ),
        (
            "demo_big_exponent_float_sci_mantissa_and_exponent_debug",
            "arf_mantissa",
        ),
        (
            "demo_big_exponent_float_sci_mantissa_and_exponent_round_debug",
            "arf_mantissa",
        ),
        ("demo_big_exponent_float_to_string_base", "arf_string"),
        ("demo_big_exponent_float_to_string_base_upper", "arf_string"),
        ("demo_big_exponent_float_to_binary_string", "arf_string"),
        ("demo_big_exponent_float_to_octal_string", "arf_string"),
        (
            "demo_big_exponent_float_from_string_base_debug",
            "arf_string",
        ),
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, flint_mode);
    }
    // `BigExponentFloat`'s comparisons.
    for (demo_name, flint_mode) in [
        ("demo_big_exponent_float_eq_debug", "arf_cmp"),
        ("demo_big_exponent_float_eq_abs_debug", "arf_cmp"),
        ("demo_big_exponent_float_eq_abs_float_debug", "arf_cmp"),
        (
            "demo_big_exponent_float_eq_abs_gaussian_integer_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_eq_abs_gaussian_rational_debug",
            "arf_cmp",
        ),
        ("demo_big_exponent_float_eq_abs_integer_debug", "arf_cmp"),
        ("demo_big_exponent_float_eq_abs_natural_debug", "arf_cmp"),
        (
            "demo_big_exponent_float_eq_abs_primitive_float_debug_f32",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_eq_abs_primitive_float_debug_f64",
            "arf_cmp",
        ),
        ("demo_big_exponent_float_eq_abs_rational_debug", "arf_cmp"),
        (
            "demo_big_exponent_float_eq_abs_signed_debug_i128",
            "arf_cmp",
        ),
        ("demo_big_exponent_float_eq_abs_signed_debug_i64", "arf_cmp"),
        (
            "demo_big_exponent_float_eq_abs_unsigned_debug_u64",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_eq_abs_unsigned_debug_u8",
            "arf_cmp",
        ),
        ("demo_big_exponent_float_eq_float_debug", "arf_cmp"),
        (
            "demo_big_exponent_float_eq_gaussian_integer_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_eq_gaussian_rational_debug",
            "arf_cmp",
        ),
        ("demo_big_exponent_float_eq_integer_debug", "arf_cmp"),
        ("demo_big_exponent_float_eq_natural_debug", "arf_cmp"),
        (
            "demo_big_exponent_float_eq_primitive_float_debug_f32",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_eq_primitive_float_debug_f64",
            "arf_cmp",
        ),
        ("demo_big_exponent_float_eq_rational_debug", "arf_cmp"),
        ("demo_big_exponent_float_eq_signed_debug_i128", "arf_cmp"),
        ("demo_big_exponent_float_eq_signed_debug_i64", "arf_cmp"),
        ("demo_big_exponent_float_eq_unsigned_debug_u64", "arf_cmp"),
        ("demo_big_exponent_float_eq_unsigned_debug_u8", "arf_cmp"),
        ("demo_big_exponent_float_partial_cmp_debug", "arf_cmp"),
        ("demo_big_exponent_float_partial_cmp_abs_debug", "arf_cmp"),
        (
            "demo_big_exponent_float_partial_cmp_abs_float_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_gaussian_integer_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_gaussian_rational_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_integer_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_natural_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_primitive_float_debug_f32",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_primitive_float_debug_f64",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_rational_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_signed_debug_i128",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_signed_debug_i64",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_unsigned_debug_u64",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_abs_unsigned_debug_u8",
            "arf_cmp",
        ),
        ("demo_big_exponent_float_partial_cmp_float_debug", "arf_cmp"),
        (
            "demo_big_exponent_float_partial_cmp_integer_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_natural_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_primitive_float_debug_f32",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_primitive_float_debug_f64",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_rational_debug",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_signed_debug_i128",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_signed_debug_i64",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_unsigned_debug_u64",
            "arf_cmp",
        ),
        (
            "demo_big_exponent_float_partial_cmp_unsigned_debug_u8",
            "arf_cmp",
        ),
        ("demo_float_eq_abs_big_exponent_float_debug", "arf_cmp"),
        ("demo_float_eq_big_exponent_float_debug", "arf_cmp"),
        (
            "demo_float_partial_cmp_abs_big_exponent_float_debug",
            "arf_cmp",
        ),
        ("demo_float_partial_cmp_big_exponent_float_debug", "arf_cmp"),
        (
            "demo_gaussian_integer_eq_abs_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_gaussian_integer_eq_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_gaussian_integer_partial_cmp_abs_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_gaussian_rational_eq_abs_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_gaussian_rational_eq_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_gaussian_rational_partial_cmp_abs_big_exponent_float_debug",
            "arf_cmp",
        ),
        ("demo_integer_eq_abs_big_exponent_float_debug", "arf_cmp"),
        ("demo_integer_eq_big_exponent_float_debug", "arf_cmp"),
        (
            "demo_integer_partial_cmp_abs_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_integer_partial_cmp_big_exponent_float_debug",
            "arf_cmp",
        ),
        ("demo_natural_eq_abs_big_exponent_float_debug", "arf_cmp"),
        ("demo_natural_eq_big_exponent_float_debug", "arf_cmp"),
        (
            "demo_natural_partial_cmp_abs_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_natural_partial_cmp_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_primitive_float_eq_abs_big_exponent_float_debug_f32",
            "arf_cmp",
        ),
        (
            "demo_primitive_float_eq_abs_big_exponent_float_debug_f64",
            "arf_cmp",
        ),
        (
            "demo_primitive_float_eq_big_exponent_float_debug_f32",
            "arf_cmp",
        ),
        (
            "demo_primitive_float_eq_big_exponent_float_debug_f64",
            "arf_cmp",
        ),
        (
            "demo_primitive_float_partial_cmp_abs_big_exponent_float_debug_f32",
            "arf_cmp",
        ),
        (
            "demo_primitive_float_partial_cmp_abs_big_exponent_float_debug_f64",
            "arf_cmp",
        ),
        (
            "demo_primitive_float_partial_cmp_big_exponent_float_debug_f32",
            "arf_cmp",
        ),
        (
            "demo_primitive_float_partial_cmp_big_exponent_float_debug_f64",
            "arf_cmp",
        ),
        ("demo_rational_eq_abs_big_exponent_float_debug", "arf_cmp"),
        ("demo_rational_eq_big_exponent_float_debug", "arf_cmp"),
        (
            "demo_rational_partial_cmp_abs_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_rational_partial_cmp_big_exponent_float_debug",
            "arf_cmp",
        ),
        (
            "demo_signed_eq_abs_big_exponent_float_debug_i128",
            "arf_cmp",
        ),
        ("demo_signed_eq_abs_big_exponent_float_debug_i64", "arf_cmp"),
        ("demo_signed_eq_big_exponent_float_debug_i128", "arf_cmp"),
        ("demo_signed_eq_big_exponent_float_debug_i64", "arf_cmp"),
        (
            "demo_signed_partial_cmp_abs_big_exponent_float_debug_i128",
            "arf_cmp",
        ),
        (
            "demo_signed_partial_cmp_abs_big_exponent_float_debug_i64",
            "arf_cmp",
        ),
        (
            "demo_signed_partial_cmp_big_exponent_float_debug_i128",
            "arf_cmp",
        ),
        (
            "demo_signed_partial_cmp_big_exponent_float_debug_i64",
            "arf_cmp",
        ),
        (
            "demo_unsigned_eq_abs_big_exponent_float_debug_u64",
            "arf_cmp",
        ),
        (
            "demo_unsigned_eq_abs_big_exponent_float_debug_u8",
            "arf_cmp",
        ),
        ("demo_unsigned_eq_big_exponent_float_debug_u64", "arf_cmp"),
        ("demo_unsigned_eq_big_exponent_float_debug_u8", "arf_cmp"),
        (
            "demo_unsigned_partial_cmp_abs_big_exponent_float_debug_u64",
            "arf_cmp",
        ),
        (
            "demo_unsigned_partial_cmp_abs_big_exponent_float_debug_u8",
            "arf_cmp",
        ),
        (
            "demo_unsigned_partial_cmp_big_exponent_float_debug_u64",
            "arf_cmp",
        ),
        (
            "demo_unsigned_partial_cmp_big_exponent_float_debug_u8",
            "arf_cmp",
        ),
        (
            "demo_comparable_big_exponent_float_cmp_debug",
            "arf_cmp_total",
        ),
        (
            "demo_comparable_big_exponent_float_ref_cmp_debug",
            "arf_cmp_total",
        ),
        (
            "demo_comparable_big_exponent_float_ref_cmp_abs_debug",
            "arf_cmp_total",
        ),
        (
            "demo_comparable_big_exponent_float_ref_eq_debug",
            "arf_cmp_total",
        ),
        ("demo_big_exponent_float_max_debug", "arf_min_max"),
        ("demo_big_exponent_float_max_prec_debug", "arf_min_max"),
        (
            "demo_big_exponent_float_max_prec_round_debug",
            "arf_min_max",
        ),
        (
            "demo_big_exponent_float_max_rational_prec_debug",
            "arf_min_max",
        ),
        (
            "demo_big_exponent_float_max_rational_prec_round_debug",
            "arf_min_max",
        ),
        ("demo_big_exponent_float_min_debug", "arf_min_max"),
        ("demo_big_exponent_float_min_prec_debug", "arf_min_max"),
        (
            "demo_big_exponent_float_min_prec_round_debug",
            "arf_min_max",
        ),
        (
            "demo_big_exponent_float_min_rational_prec_debug",
            "arf_min_max",
        ),
        (
            "demo_big_exponent_float_min_rational_prec_round_debug",
            "arf_min_max",
        ),
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, flint_mode);
    }
    // `BigExponentFloat`'s arithmetic (FLINT's `arf_t`).
    for demo_name in [
        "demo_big_exponent_float_abs_debug",
        "demo_big_exponent_float_neg_debug",
        "demo_big_exponent_float_sign_debug",
        "demo_big_exponent_float_shl_unsigned_debug_u8",
        "demo_big_exponent_float_shl_unsigned_debug_u16",
        "demo_big_exponent_float_shl_unsigned_debug_u32",
        "demo_big_exponent_float_shl_unsigned_debug_u64",
        "demo_big_exponent_float_shl_unsigned_debug_u128",
        "demo_big_exponent_float_shl_unsigned_debug_usize",
        "demo_big_exponent_float_shl_signed_debug_i8",
        "demo_big_exponent_float_shl_signed_debug_i16",
        "demo_big_exponent_float_shl_signed_debug_i32",
        "demo_big_exponent_float_shl_signed_debug_i64",
        "demo_big_exponent_float_shl_signed_debug_i128",
        "demo_big_exponent_float_shl_signed_debug_isize",
        "demo_big_exponent_float_shr_unsigned_debug_u8",
        "demo_big_exponent_float_shr_unsigned_debug_u16",
        "demo_big_exponent_float_shr_unsigned_debug_u32",
        "demo_big_exponent_float_shr_unsigned_debug_u64",
        "demo_big_exponent_float_shr_unsigned_debug_u128",
        "demo_big_exponent_float_shr_unsigned_debug_usize",
        "demo_big_exponent_float_shr_signed_debug_i8",
        "demo_big_exponent_float_shr_signed_debug_i16",
        "demo_big_exponent_float_shr_signed_debug_i32",
        "demo_big_exponent_float_shr_signed_debug_i64",
        "demo_big_exponent_float_shr_signed_debug_i128",
        "demo_big_exponent_float_shr_signed_debug_isize",
        "demo_big_exponent_float_add_debug",
        "demo_big_exponent_float_add_prec_round_debug",
        "demo_big_exponent_float_add_prec_debug",
        "demo_big_exponent_float_sub_debug",
        "demo_big_exponent_float_sub_prec_round_debug",
        "demo_big_exponent_float_sub_prec_debug",
        "demo_big_exponent_float_mul_debug",
        "demo_big_exponent_float_mul_prec_round_debug",
        "demo_big_exponent_float_mul_prec_debug",
        "demo_big_exponent_float_square_debug",
        "demo_big_exponent_float_square_prec_round_debug",
        "demo_big_exponent_float_square_prec_debug",
        "demo_big_exponent_float_div_prec_round_debug",
        "demo_big_exponent_float_div_prec_debug",
        "demo_big_exponent_float_reciprocal_prec_round_debug",
        "demo_big_exponent_float_reciprocal_prec_debug",
        "demo_big_exponent_float_sqrt_prec_round_debug",
        "demo_big_exponent_float_sqrt_prec_debug",
        "demo_big_exponent_float_add_mul_debug",
        "demo_big_exponent_float_add_mul_prec_round_debug",
        "demo_big_exponent_float_add_mul_prec_debug",
        "demo_big_exponent_float_sub_mul_debug",
        "demo_big_exponent_float_sub_mul_prec_round_debug",
        "demo_big_exponent_float_sub_mul_prec_debug",
        "demo_big_exponent_float_mul_add_mul_debug",
        "demo_big_exponent_float_mul_add_mul_prec_round_debug",
        "demo_big_exponent_float_mul_add_mul_prec_debug",
        "demo_big_exponent_float_mul_sub_mul_debug",
        "demo_big_exponent_float_mul_sub_mul_prec_round_debug",
        "demo_big_exponent_float_mul_sub_mul_prec_debug",
        "demo_big_exponent_float_sum_debug",
        "demo_big_exponent_float_sum_prec_round_debug",
        "demo_big_exponent_float_sum_prec_debug",
        "demo_big_exponent_float_product_debug",
        "demo_big_exponent_float_product_prec_round_debug",
        "demo_big_exponent_float_product_prec_debug",
        "demo_big_exponent_float_dot_debug",
        "demo_big_exponent_float_dot_prec_round_debug",
        "demo_big_exponent_float_dot_prec_debug",
        "demo_big_exponent_float_add_rational_prec_round_debug",
        "demo_big_exponent_float_add_rational_prec_debug",
        "demo_big_exponent_float_sub_rational_prec_round_debug",
        "demo_big_exponent_float_sub_rational_prec_debug",
        "demo_big_exponent_float_mul_rational_prec_round_debug",
        "demo_big_exponent_float_mul_rational_prec_debug",
        "demo_big_exponent_float_div_rational_prec_round_debug",
        "demo_big_exponent_float_div_rational_prec_debug",
        "demo_big_exponent_float_rational_div_big_exponent_float_prec_round_debug",
        "demo_big_exponent_float_rational_div_big_exponent_float_prec_debug",
        "demo_big_exponent_float_reciprocal_sqrt_prec_round_debug",
        "demo_big_exponent_float_reciprocal_sqrt_prec_debug",
        "demo_big_exponent_float_cbrt_prec_round_debug",
        "demo_big_exponent_float_cbrt_prec_debug",
        "demo_big_exponent_float_root_u_prec_round_debug",
        "demo_big_exponent_float_root_u_prec_debug",
        "demo_big_exponent_float_root_s_prec_round_debug",
        "demo_big_exponent_float_root_s_prec_debug",
        "demo_big_exponent_float_pow_u_prec_round_debug",
        "demo_big_exponent_float_pow_u_prec_debug",
        "demo_big_exponent_float_pow_s_prec_round_debug",
        "demo_big_exponent_float_pow_s_prec_debug",
        "demo_big_exponent_float_pow_integer_prec_round_debug",
        "demo_big_exponent_float_pow_integer_prec_debug",
        "demo_big_exponent_float_pow_debug",
        "demo_big_exponent_float_hypot_prec_round_debug",
        "demo_big_exponent_float_hypot_prec_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_arithmetic");
    }
    // `BigExponentFloat`'s averages, positive differences, remainders, rounding to integers,
    // fractional parts, and unit functions (MPFR and FLINT's `arf_t`).
    for demo_name in [
        "demo_big_exponent_float_average_prec_round_debug",
        "demo_big_exponent_float_average_prec_debug",
        "demo_big_exponent_float_positive_difference_prec_round_debug",
        "demo_big_exponent_float_positive_difference_prec_debug",
        "demo_big_exponent_float_rem_prec_round_debug",
        "demo_big_exponent_float_rem_prec_debug",
        "demo_big_exponent_float_ieee_remainder_prec_round_debug",
        "demo_big_exponent_float_ieee_remainder_prec_debug",
        "demo_big_exponent_float_rem_and_quotient_bits_prec_round_debug",
        "demo_big_exponent_float_rem_and_quotient_bits_prec_debug",
        "demo_big_exponent_float_average_debug",
        "demo_big_exponent_float_positive_difference_debug",
        "demo_big_exponent_float_rem_debug",
        "demo_big_exponent_float_ieee_remainder_debug",
        "demo_big_exponent_float_rem_and_quotient_bits_debug",
        "demo_big_exponent_float_round_to_integer_prec_round_debug",
        "demo_big_exponent_float_round_to_integer_prec_debug",
        "demo_big_exponent_float_round_to_integer_ties_away_prec_debug",
        "demo_big_exponent_float_round_to_integer_round_debug",
        "demo_big_exponent_float_round_to_integer_debug",
        "demo_big_exponent_float_round_to_integer_ties_away_debug",
        "demo_big_exponent_float_round_to_integer_then_prec_round_debug",
        "demo_big_exponent_float_round_to_integer_ties_away_then_prec_round_debug",
        "demo_big_exponent_float_fractional_part_prec_round_debug",
        "demo_big_exponent_float_fractional_part_prec_debug",
        "demo_big_exponent_float_fractional_part_debug",
        "demo_big_exponent_float_integer_and_fractional_parts_prec_round_debug",
        "demo_big_exponent_float_integer_and_fractional_parts_debug",
        "demo_big_exponent_float_conjugate_debug",
        "demo_big_exponent_float_abs_squared_debug",
        "demo_big_exponent_float_is_unit_debug",
        "demo_big_exponent_float_canonicalize_unit_debug",
        "demo_big_exponent_float_canonicalize_gaussian_unit_debug",
        "demo_big_exponent_float_canonical_unit_i_pow_debug",
        "demo_big_exponent_float_ieee_remainder_and_quotient_bits_debug",
        "demo_big_exponent_float_ieee_remainder_and_quotient_bits_prec_debug",
        "demo_big_exponent_float_ieee_remainder_and_quotient_bits_prec_round_debug",
        "demo_big_exponent_float_rem_unsigned_debug",
        "demo_big_exponent_float_rem_unsigned_prec_debug",
        "demo_big_exponent_float_rem_unsigned_prec_round_debug",
        "demo_big_exponent_float_power_of_2_u64_debug",
        "demo_big_exponent_float_power_of_2_i64_debug",
        "demo_big_exponent_float_is_power_of_2_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_misc");
    }
    // `BigExponentFloat`'s positive differences and remainders mixed with a `Rational`.
    for demo_name in [
        "demo_big_exponent_float_ieee_remainder_rational_and_quotient_bits_prec_debug",
        "demo_big_exponent_float_ieee_remainder_rational_and_quotient_bits_prec_round_debug",
        "demo_big_exponent_float_ieee_remainder_rational_prec_debug",
        "demo_big_exponent_float_ieee_remainder_rational_prec_round_debug",
        "demo_big_exponent_float_positive_difference_rational_prec_debug",
        "demo_big_exponent_float_positive_difference_rational_prec_round_debug",
        "demo_big_exponent_float_rational_ieee_remainder_big_exponent_float_and_quotient_bits_prec_debug",
        "demo_big_exponent_float_rational_ieee_remainder_big_exponent_float_and_quotient_bits_prec_round_debug",
        "demo_big_exponent_float_rational_ieee_remainder_big_exponent_float_prec_debug",
        "demo_big_exponent_float_rational_ieee_remainder_big_exponent_float_prec_round_debug",
        "demo_big_exponent_float_rational_positive_difference_big_exponent_float_prec_debug",
        "demo_big_exponent_float_rational_positive_difference_big_exponent_float_prec_round_debug",
        "demo_big_exponent_float_rational_rem_big_exponent_float_and_quotient_bits_prec_debug",
        "demo_big_exponent_float_rational_rem_big_exponent_float_and_quotient_bits_prec_round_debug",
        "demo_big_exponent_float_rational_rem_big_exponent_float_prec_debug",
        "demo_big_exponent_float_rational_rem_big_exponent_float_prec_round_debug",
        "demo_big_exponent_float_rem_rational_and_quotient_bits_prec_debug",
        "demo_big_exponent_float_rem_rational_and_quotient_bits_prec_round_debug",
        "demo_big_exponent_float_rem_rational_prec_debug",
        "demo_big_exponent_float_rem_rational_prec_round_debug",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-float",
            demo_name,
            "arf_misc_rational",
        );
    }
    // `BigExponentFloat`'s exponential functions, checked with FLINT's arb ball arithmetic.
    for demo_name in [
        "demo_big_exponent_float_exp_prec_round_debug",
        "demo_big_exponent_float_exp_prec_debug",
        "demo_big_exponent_float_exp_x_minus_1_prec_round_debug",
        "demo_big_exponent_float_exp_x_minus_1_prec_debug",
        "demo_big_exponent_float_power_of_2_of_big_exponent_float_prec_round_debug",
        "demo_big_exponent_float_power_of_2_of_big_exponent_float_prec_debug",
        "demo_big_exponent_float_power_of_2_x_minus_1_prec_round_debug",
        "demo_big_exponent_float_power_of_2_x_minus_1_prec_debug",
        "demo_big_exponent_float_power_of_10_of_big_exponent_float_prec_round_debug",
        "demo_big_exponent_float_power_of_10_of_big_exponent_float_prec_debug",
        "demo_big_exponent_float_power_of_10_x_minus_1_prec_round_debug",
        "demo_big_exponent_float_power_of_10_x_minus_1_prec_debug",
        "demo_big_exponent_float_exp_rational_prec_round_debug",
        "demo_big_exponent_float_exp_rational_prec_debug",
        "demo_big_exponent_float_exp_x_minus_1_rational_prec_round_debug",
        "demo_big_exponent_float_exp_x_minus_1_rational_prec_debug",
        "demo_big_exponent_float_power_of_2_rational_prec_round_debug",
        "demo_big_exponent_float_power_of_2_rational_prec_debug",
        "demo_big_exponent_float_power_of_2_x_minus_1_rational_prec_round_debug",
        "demo_big_exponent_float_power_of_2_x_minus_1_rational_prec_debug",
        "demo_big_exponent_float_power_of_10_rational_prec_round_debug",
        "demo_big_exponent_float_power_of_10_rational_prec_debug",
        "demo_big_exponent_float_power_of_10_x_minus_1_rational_prec_round_debug",
        "demo_big_exponent_float_power_of_10_x_minus_1_rational_prec_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_exponential");
    }
    // `BigExponentFloat`'s gamma functions, checked with FLINT's arb ball arithmetic.
    for demo_name in [
        "demo_big_exponent_float_gamma_prec_round_debug",
        "demo_big_exponent_float_gamma_prec_debug",
        "demo_big_exponent_float_gamma_rational_prec_round_debug",
        "demo_big_exponent_float_gamma_rational_prec_debug",
        "demo_big_exponent_float_reciprocal_gamma_prec_round_debug",
        "demo_big_exponent_float_reciprocal_gamma_prec_debug",
        "demo_big_exponent_float_reciprocal_gamma_rational_prec_round_debug",
        "demo_big_exponent_float_reciprocal_gamma_rational_prec_debug",
        "demo_big_exponent_float_ln_abs_gamma_prec_round_debug",
        "demo_big_exponent_float_ln_abs_gamma_prec_debug",
        "demo_big_exponent_float_ln_abs_gamma_rational_prec_round_debug",
        "demo_big_exponent_float_ln_abs_gamma_rational_prec_debug",
        "demo_big_exponent_float_ln_gamma_prec_round_debug",
        "demo_big_exponent_float_ln_gamma_prec_debug",
        "demo_big_exponent_float_ln_gamma_rational_prec_round_debug",
        "demo_big_exponent_float_ln_gamma_rational_prec_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_gamma");
    }
    // `BigExponentFloat`'s forward trigonometric functions, checked with FLINT's arb ball
    // arithmetic.
    for demo_name in [
        "demo_big_exponent_float_cos_pi_prec_debug",
        "demo_big_exponent_float_cos_pi_prec_round_debug",
        "demo_big_exponent_float_cos_pi_rational_prec_debug",
        "demo_big_exponent_float_cos_pi_rational_prec_round_debug",
        "demo_big_exponent_float_cos_prec_debug",
        "demo_big_exponent_float_cos_prec_round_debug",
        "demo_big_exponent_float_cos_rational_prec_debug",
        "demo_big_exponent_float_cos_rational_prec_round_debug",
        "demo_big_exponent_float_cos_with_period_prec_debug",
        "demo_big_exponent_float_cos_with_period_prec_round_debug",
        "demo_big_exponent_float_cos_with_period_rational_prec_debug",
        "demo_big_exponent_float_cos_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_cot_pi_prec_debug",
        "demo_big_exponent_float_cot_pi_prec_round_debug",
        "demo_big_exponent_float_cot_pi_rational_prec_debug",
        "demo_big_exponent_float_cot_pi_rational_prec_round_debug",
        "demo_big_exponent_float_cot_prec_debug",
        "demo_big_exponent_float_cot_prec_round_debug",
        "demo_big_exponent_float_cot_rational_prec_debug",
        "demo_big_exponent_float_cot_rational_prec_round_debug",
        "demo_big_exponent_float_cot_with_period_prec_debug",
        "demo_big_exponent_float_cot_with_period_prec_round_debug",
        "demo_big_exponent_float_cot_with_period_rational_prec_debug",
        "demo_big_exponent_float_cot_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_csc_pi_prec_debug",
        "demo_big_exponent_float_csc_pi_prec_round_debug",
        "demo_big_exponent_float_csc_pi_rational_prec_debug",
        "demo_big_exponent_float_csc_pi_rational_prec_round_debug",
        "demo_big_exponent_float_csc_prec_debug",
        "demo_big_exponent_float_csc_prec_round_debug",
        "demo_big_exponent_float_csc_rational_prec_debug",
        "demo_big_exponent_float_csc_rational_prec_round_debug",
        "demo_big_exponent_float_csc_with_period_prec_debug",
        "demo_big_exponent_float_csc_with_period_prec_round_debug",
        "demo_big_exponent_float_csc_with_period_rational_prec_debug",
        "demo_big_exponent_float_csc_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_sec_pi_prec_debug",
        "demo_big_exponent_float_sec_pi_prec_round_debug",
        "demo_big_exponent_float_sec_pi_rational_prec_debug",
        "demo_big_exponent_float_sec_pi_rational_prec_round_debug",
        "demo_big_exponent_float_sec_prec_debug",
        "demo_big_exponent_float_sec_prec_round_debug",
        "demo_big_exponent_float_sec_rational_prec_debug",
        "demo_big_exponent_float_sec_rational_prec_round_debug",
        "demo_big_exponent_float_sec_with_period_prec_debug",
        "demo_big_exponent_float_sec_with_period_prec_round_debug",
        "demo_big_exponent_float_sec_with_period_rational_prec_debug",
        "demo_big_exponent_float_sec_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_sin_cos_pi_prec_debug",
        "demo_big_exponent_float_sin_cos_pi_prec_round_debug",
        "demo_big_exponent_float_sin_cos_pi_rational_prec_debug",
        "demo_big_exponent_float_sin_cos_pi_rational_prec_round_debug",
        "demo_big_exponent_float_sin_cos_prec_debug",
        "demo_big_exponent_float_sin_cos_prec_round_debug",
        "demo_big_exponent_float_sin_cos_rational_prec_debug",
        "demo_big_exponent_float_sin_cos_rational_prec_round_debug",
        "demo_big_exponent_float_sin_cos_with_period_prec_debug",
        "demo_big_exponent_float_sin_cos_with_period_prec_round_debug",
        "demo_big_exponent_float_sin_cos_with_period_rational_prec_debug",
        "demo_big_exponent_float_sin_cos_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_sin_pi_prec_debug",
        "demo_big_exponent_float_sin_pi_prec_round_debug",
        "demo_big_exponent_float_sin_pi_rational_prec_debug",
        "demo_big_exponent_float_sin_pi_rational_prec_round_debug",
        "demo_big_exponent_float_sin_prec_debug",
        "demo_big_exponent_float_sin_prec_round_debug",
        "demo_big_exponent_float_sin_rational_prec_debug",
        "demo_big_exponent_float_sin_rational_prec_round_debug",
        "demo_big_exponent_float_sin_with_period_prec_debug",
        "demo_big_exponent_float_sin_with_period_prec_round_debug",
        "demo_big_exponent_float_sin_with_period_rational_prec_debug",
        "demo_big_exponent_float_sin_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_tan_pi_prec_debug",
        "demo_big_exponent_float_tan_pi_prec_round_debug",
        "demo_big_exponent_float_tan_pi_rational_prec_debug",
        "demo_big_exponent_float_tan_pi_rational_prec_round_debug",
        "demo_big_exponent_float_tan_prec_debug",
        "demo_big_exponent_float_tan_prec_round_debug",
        "demo_big_exponent_float_tan_rational_prec_debug",
        "demo_big_exponent_float_tan_rational_prec_round_debug",
        "demo_big_exponent_float_tan_with_period_prec_debug",
        "demo_big_exponent_float_tan_with_period_prec_round_debug",
        "demo_big_exponent_float_tan_with_period_rational_prec_debug",
        "demo_big_exponent_float_tan_with_period_rational_prec_round_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_trig");
    }
    // `BigExponentFloat`'s inverse trigonometric functions, checked with FLINT's arb ball
    // arithmetic.
    for demo_name in [
        "demo_big_exponent_float_acos_pi_prec_debug",
        "demo_big_exponent_float_acos_pi_prec_round_debug",
        "demo_big_exponent_float_acos_pi_rational_prec_debug",
        "demo_big_exponent_float_acos_pi_rational_prec_round_debug",
        "demo_big_exponent_float_acos_prec_debug",
        "demo_big_exponent_float_acos_prec_round_debug",
        "demo_big_exponent_float_acos_rational_prec_debug",
        "demo_big_exponent_float_acos_rational_prec_round_debug",
        "demo_big_exponent_float_acos_with_period_prec_debug",
        "demo_big_exponent_float_acos_with_period_prec_round_debug",
        "demo_big_exponent_float_acos_with_period_rational_prec_debug",
        "demo_big_exponent_float_acos_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_acot_pi_prec_debug",
        "demo_big_exponent_float_acot_pi_prec_round_debug",
        "demo_big_exponent_float_acot_pi_rational_prec_debug",
        "demo_big_exponent_float_acot_pi_rational_prec_round_debug",
        "demo_big_exponent_float_acot_prec_debug",
        "demo_big_exponent_float_acot_prec_round_debug",
        "demo_big_exponent_float_acot_rational_prec_debug",
        "demo_big_exponent_float_acot_rational_prec_round_debug",
        "demo_big_exponent_float_acot_with_period_prec_debug",
        "demo_big_exponent_float_acot_with_period_prec_round_debug",
        "demo_big_exponent_float_acot_with_period_rational_prec_debug",
        "demo_big_exponent_float_acot_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_acsc_pi_prec_debug",
        "demo_big_exponent_float_acsc_pi_prec_round_debug",
        "demo_big_exponent_float_acsc_pi_rational_prec_debug",
        "demo_big_exponent_float_acsc_pi_rational_prec_round_debug",
        "demo_big_exponent_float_acsc_prec_debug",
        "demo_big_exponent_float_acsc_prec_round_debug",
        "demo_big_exponent_float_acsc_rational_prec_debug",
        "demo_big_exponent_float_acsc_rational_prec_round_debug",
        "demo_big_exponent_float_acsc_with_period_prec_debug",
        "demo_big_exponent_float_acsc_with_period_prec_round_debug",
        "demo_big_exponent_float_acsc_with_period_rational_prec_debug",
        "demo_big_exponent_float_acsc_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_asec_pi_prec_debug",
        "demo_big_exponent_float_asec_pi_prec_round_debug",
        "demo_big_exponent_float_asec_pi_rational_prec_debug",
        "demo_big_exponent_float_asec_pi_rational_prec_round_debug",
        "demo_big_exponent_float_asec_prec_debug",
        "demo_big_exponent_float_asec_prec_round_debug",
        "demo_big_exponent_float_asec_rational_prec_debug",
        "demo_big_exponent_float_asec_rational_prec_round_debug",
        "demo_big_exponent_float_asec_with_period_prec_debug",
        "demo_big_exponent_float_asec_with_period_prec_round_debug",
        "demo_big_exponent_float_asec_with_period_rational_prec_debug",
        "demo_big_exponent_float_asec_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_asin_pi_prec_debug",
        "demo_big_exponent_float_asin_pi_prec_round_debug",
        "demo_big_exponent_float_asin_pi_rational_prec_debug",
        "demo_big_exponent_float_asin_pi_rational_prec_round_debug",
        "demo_big_exponent_float_asin_prec_debug",
        "demo_big_exponent_float_asin_prec_round_debug",
        "demo_big_exponent_float_asin_rational_prec_debug",
        "demo_big_exponent_float_asin_rational_prec_round_debug",
        "demo_big_exponent_float_asin_with_period_prec_debug",
        "demo_big_exponent_float_asin_with_period_prec_round_debug",
        "demo_big_exponent_float_asin_with_period_rational_prec_debug",
        "demo_big_exponent_float_asin_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_atan2_pi_prec_debug",
        "demo_big_exponent_float_atan2_pi_prec_round_debug",
        "demo_big_exponent_float_atan2_pi_rational_prec_debug",
        "demo_big_exponent_float_atan2_pi_rational_prec_round_debug",
        "demo_big_exponent_float_atan2_prec_debug",
        "demo_big_exponent_float_atan2_prec_round_debug",
        "demo_big_exponent_float_atan2_rational_prec_debug",
        "demo_big_exponent_float_atan2_rational_prec_round_debug",
        "demo_big_exponent_float_atan2_with_period_prec_debug",
        "demo_big_exponent_float_atan2_with_period_prec_round_debug",
        "demo_big_exponent_float_atan2_with_period_rational_prec_debug",
        "demo_big_exponent_float_atan2_with_period_rational_prec_round_debug",
        "demo_big_exponent_float_atan_pi_prec_debug",
        "demo_big_exponent_float_atan_pi_prec_round_debug",
        "demo_big_exponent_float_atan_pi_rational_prec_debug",
        "demo_big_exponent_float_atan_pi_rational_prec_round_debug",
        "demo_big_exponent_float_atan_prec_debug",
        "demo_big_exponent_float_atan_prec_round_debug",
        "demo_big_exponent_float_atan_rational_prec_debug",
        "demo_big_exponent_float_atan_rational_prec_round_debug",
        "demo_big_exponent_float_atan_with_period_prec_debug",
        "demo_big_exponent_float_atan_with_period_prec_round_debug",
        "demo_big_exponent_float_atan_with_period_rational_prec_debug",
        "demo_big_exponent_float_atan_with_period_rational_prec_round_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_atrig");
    }
    // `BigExponentFloat`'s forward hyperbolic functions, checked with FLINT's arb ball arithmetic.
    for demo_name in [
        "demo_big_exponent_float_cosh_prec_debug",
        "demo_big_exponent_float_cosh_prec_round_debug",
        "demo_big_exponent_float_cosh_rational_prec_debug",
        "demo_big_exponent_float_cosh_rational_prec_round_debug",
        "demo_big_exponent_float_coth_prec_debug",
        "demo_big_exponent_float_coth_prec_round_debug",
        "demo_big_exponent_float_coth_rational_prec_debug",
        "demo_big_exponent_float_coth_rational_prec_round_debug",
        "demo_big_exponent_float_csch_prec_debug",
        "demo_big_exponent_float_csch_prec_round_debug",
        "demo_big_exponent_float_csch_rational_prec_debug",
        "demo_big_exponent_float_csch_rational_prec_round_debug",
        "demo_big_exponent_float_sech_prec_debug",
        "demo_big_exponent_float_sech_prec_round_debug",
        "demo_big_exponent_float_sech_rational_prec_debug",
        "demo_big_exponent_float_sech_rational_prec_round_debug",
        "demo_big_exponent_float_sinh_cosh_prec_debug",
        "demo_big_exponent_float_sinh_cosh_prec_round_debug",
        "demo_big_exponent_float_sinh_cosh_rational_prec_debug",
        "demo_big_exponent_float_sinh_cosh_rational_prec_round_debug",
        "demo_big_exponent_float_sinh_prec_debug",
        "demo_big_exponent_float_sinh_prec_round_debug",
        "demo_big_exponent_float_sinh_rational_prec_debug",
        "demo_big_exponent_float_sinh_rational_prec_round_debug",
        "demo_big_exponent_float_tanh_prec_debug",
        "demo_big_exponent_float_tanh_prec_round_debug",
        "demo_big_exponent_float_tanh_rational_prec_debug",
        "demo_big_exponent_float_tanh_rational_prec_round_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_hyp");
    }
    // `BigExponentFloat`'s inverse hyperbolic functions, checked with FLINT's arb ball arithmetic.
    for demo_name in [
        "demo_big_exponent_float_acosh_prec_debug",
        "demo_big_exponent_float_acosh_prec_round_debug",
        "demo_big_exponent_float_acosh_rational_prec_debug",
        "demo_big_exponent_float_acosh_rational_prec_round_debug",
        "demo_big_exponent_float_acoth_prec_debug",
        "demo_big_exponent_float_acoth_prec_round_debug",
        "demo_big_exponent_float_acoth_rational_prec_debug",
        "demo_big_exponent_float_acoth_rational_prec_round_debug",
        "demo_big_exponent_float_acsch_prec_debug",
        "demo_big_exponent_float_acsch_prec_round_debug",
        "demo_big_exponent_float_acsch_rational_prec_debug",
        "demo_big_exponent_float_acsch_rational_prec_round_debug",
        "demo_big_exponent_float_asech_prec_debug",
        "demo_big_exponent_float_asech_prec_round_debug",
        "demo_big_exponent_float_asech_rational_prec_debug",
        "demo_big_exponent_float_asech_rational_prec_round_debug",
        "demo_big_exponent_float_asinh_prec_debug",
        "demo_big_exponent_float_asinh_prec_round_debug",
        "demo_big_exponent_float_asinh_rational_prec_debug",
        "demo_big_exponent_float_asinh_rational_prec_round_debug",
        "demo_big_exponent_float_atanh_prec_debug",
        "demo_big_exponent_float_atanh_prec_round_debug",
        "demo_big_exponent_float_atanh_rational_prec_debug",
        "demo_big_exponent_float_atanh_rational_prec_round_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_ihyp");
    }
    // `BigExponentFloat`'s roots of `Rational`s, checked with exact integer arithmetic.
    for demo_name in [
        "demo_big_exponent_float_cbrt_rational_prec_debug",
        "demo_big_exponent_float_cbrt_rational_prec_round_debug",
        "demo_big_exponent_float_reciprocal_sqrt_rational_prec_debug",
        "demo_big_exponent_float_reciprocal_sqrt_rational_prec_round_debug",
        "demo_big_exponent_float_root_s_rational_prec_debug",
        "demo_big_exponent_float_root_s_rational_prec_round_debug",
        "demo_big_exponent_float_root_u_rational_prec_debug",
        "demo_big_exponent_float_root_u_rational_prec_round_debug",
        "demo_big_exponent_float_sqrt_rational_prec_debug",
        "demo_big_exponent_float_sqrt_rational_prec_round_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_qroot");
    }
    // `BigExponentFloat`'s fused operations with a `Rational` term, checked with exact arithmetic.
    for demo_name in [
        "demo_big_exponent_float_add_mul_rational_prec_debug",
        "demo_big_exponent_float_add_mul_rational_prec_round_debug",
        "demo_big_exponent_float_mul_add_mul_rational_prec_debug",
        "demo_big_exponent_float_mul_add_mul_rational_prec_round_debug",
        "demo_big_exponent_float_mul_sub_mul_rational_prec_debug",
        "demo_big_exponent_float_mul_sub_mul_rational_prec_round_debug",
        "demo_big_exponent_float_sub_mul_rational_prec_debug",
        "demo_big_exponent_float_sub_mul_rational_prec_round_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_qfused");
    }
    // `BigExponentFloat`'s general powers, checked with arb ball arithmetic and exact powers.
    for demo_name in [
        "demo_big_exponent_float_pow_prec_debug",
        "demo_big_exponent_float_pow_prec_round_debug",
        "demo_big_exponent_float_pow_rational_prec_debug",
        "demo_big_exponent_float_pow_rational_prec_round_debug",
        "demo_big_exponent_float_powr_prec_debug",
        "demo_big_exponent_float_powr_prec_round_debug",
        "demo_big_exponent_float_rational_pow_prec_debug",
        "demo_big_exponent_float_rational_pow_prec_round_debug",
        "demo_big_exponent_float_rational_pow_rational_prec_debug",
        "demo_big_exponent_float_rational_pow_rational_prec_round_debug",
        "demo_big_exponent_float_unsigned_pow_prec_debug",
        "demo_big_exponent_float_unsigned_pow_prec_round_debug",
        "demo_big_exponent_float_unsigned_pow_rational_prec_debug",
        "demo_big_exponent_float_unsigned_pow_rational_prec_round_debug",
        "demo_big_exponent_float_unsigned_pow_unsigned_prec_debug",
        "demo_big_exponent_float_unsigned_pow_unsigned_prec_round_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_pow");
    }
    // `BigExponentFloat`'s AGM, checked with FLINT's arb ball arithmetic.
    for demo_name in [
        "demo_big_exponent_float_agm_prec_round_debug",
        "demo_big_exponent_float_agm_prec_round_in_domain_debug",
        "demo_big_exponent_float_agm_prec_debug",
        "demo_big_exponent_float_agm_rational_prec_round_debug",
        "demo_big_exponent_float_agm_rational_prec_debug",
        "demo_big_exponent_float_agm_big_exponent_float_rational_prec_round_debug",
        "demo_big_exponent_float_agm_big_exponent_float_rational_prec_round_in_domain_debug",
        "demo_big_exponent_float_agm_big_exponent_float_rational_prec_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_agm");
    }
    // `BigExponentFloat`'s logarithms, checked with FLINT's arb ball arithmetic.
    for demo_name in [
        "demo_big_exponent_float_ln_prec_round_debug",
        "demo_big_exponent_float_ln_prec_debug",
        "demo_big_exponent_float_ln_1_plus_x_prec_round_debug",
        "demo_big_exponent_float_ln_1_plus_x_prec_debug",
        "demo_big_exponent_float_log_base_2_prec_round_debug",
        "demo_big_exponent_float_log_base_2_prec_debug",
        "demo_big_exponent_float_log_base_2_1_plus_x_prec_round_debug",
        "demo_big_exponent_float_log_base_2_1_plus_x_prec_debug",
        "demo_big_exponent_float_log_base_10_prec_round_debug",
        "demo_big_exponent_float_log_base_10_prec_debug",
        "demo_big_exponent_float_log_base_10_1_plus_x_prec_round_debug",
        "demo_big_exponent_float_log_base_10_1_plus_x_prec_debug",
        "demo_big_exponent_float_log_base_power_of_2_prec_round_debug",
        "demo_big_exponent_float_log_base_power_of_2_prec_debug",
        "demo_big_exponent_float_log_base_power_of_2_1_plus_x_prec_round_debug",
        "demo_big_exponent_float_log_base_power_of_2_1_plus_x_prec_debug",
        "demo_big_exponent_float_ln_rational_prec_round_debug",
        "demo_big_exponent_float_ln_rational_prec_debug",
        "demo_big_exponent_float_log_base_2_rational_prec_round_debug",
        "demo_big_exponent_float_log_base_2_rational_prec_debug",
        "demo_big_exponent_float_log_base_10_rational_prec_round_debug",
        "demo_big_exponent_float_log_base_10_rational_prec_debug",
        "demo_big_exponent_float_log_base_power_of_2_rational_prec_round_debug",
        "demo_big_exponent_float_log_base_power_of_2_rational_prec_debug",
        "demo_big_exponent_float_ln_unsigned_prec_round_debug",
        "demo_big_exponent_float_ln_unsigned_prec_debug",
    ] {
        check_demo_against_flint(&oracle, "../malachite-float", demo_name, "arf_logarithm");
    }
    // `BigExponentFloat`'s general-base logarithms and `compound`, checked with FLINT's arb ball
    // arithmetic.
    for demo_name in [
        "demo_big_exponent_float_log_base_prec_round_debug",
        "demo_big_exponent_float_log_base_prec_debug",
        "demo_big_exponent_float_log_base_prec_round_in_domain_debug",
        "demo_big_exponent_float_log_base_rational_prec_round_debug",
        "demo_big_exponent_float_log_base_rational_prec_debug",
        "demo_big_exponent_float_log_base_rational_prec_round_in_domain_debug",
        "demo_big_exponent_float_log_base_1_plus_x_prec_round_debug",
        "demo_big_exponent_float_log_base_1_plus_x_prec_debug",
        "demo_big_exponent_float_log_base_1_plus_x_prec_round_in_domain_debug",
        "demo_big_exponent_float_log_base_big_exponent_float_base_prec_round_debug",
        "demo_big_exponent_float_log_base_big_exponent_float_base_prec_debug",
        "demo_big_exponent_float_log_base_big_exponent_float_base_prec_round_in_domain_debug",
        "demo_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_debug",
        "demo_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_debug",
        "demo_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_in_domain_debug",
        "demo_big_exponent_float_log_base_rational_base_prec_round_debug",
        "demo_big_exponent_float_log_base_rational_base_prec_debug",
        "demo_big_exponent_float_log_base_rational_base_prec_round_in_domain_debug",
        "demo_big_exponent_float_log_base_rational_base_1_plus_x_prec_round_debug",
        "demo_big_exponent_float_log_base_rational_base_1_plus_x_prec_debug",
        "demo_big_exponent_float_log_base_rational_base_1_plus_x_prec_round_in_domain_debug",
        "demo_big_exponent_float_log_base_rational_big_exponent_float_base_prec_round_debug",
        "demo_big_exponent_float_log_base_rational_big_exponent_float_base_prec_debug",
        "demo_big_exponent_float_log_base_rational_big_exponent_float_base_prec_round_in_domain_debug",
        "demo_big_exponent_float_log_base_rational_rational_base_prec_round_debug",
        "demo_big_exponent_float_log_base_rational_rational_base_prec_debug",
        "demo_big_exponent_float_log_base_rational_rational_base_prec_round_in_domain_debug",
        "demo_big_exponent_float_compound_prec_round_debug",
        "demo_big_exponent_float_compound_prec_debug",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-float",
            demo_name,
            "arf_logarithm_general",
        );
    }
    // `BigExponentFloat`'s string conversions in bases that are not powers of 2, checked with exact
    // FLINT arithmetic and arb ball arithmetic.
    for demo_name in [
        "demo_big_exponent_float_to_string",
        "demo_big_exponent_float_to_string_base_non_power_of_2",
        "demo_big_exponent_float_to_string_base_upper_non_power_of_2",
        "demo_big_exponent_float_to_sci_with_options",
        "demo_big_exponent_float_from_sci_string_with_options_prec",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-float",
            demo_name,
            "arf_string_general",
        );
    }
    // Malachite's internal `Mag` (FLINT's `mag_t`).
    for (demo_name, flint_mode) in [
        ("demo_mag_from_u64", "mag_set_ui"),
        ("demo_mag_from_u64_lower", "mag_set_ui_lower"),
        ("demo_mag_from_natural", "mag_set_fmpz"),
        ("demo_mag_ceiling", "mag_get_fmpz"),
        ("demo_mag_cmp", "mag_cmp"),
        ("demo_mag_max", "mag_cmp"),
        ("demo_mag_min", "mag_cmp"),
        ("demo_mag_mul", "mag_mul"),
        ("demo_mag_mul_u64", "mag_mul_ui"),
        ("demo_mag_add_mul_assign", "mag_fast_addmul"),
        ("demo_mag_div_u64", "mag_div_ui"),
        ("demo_mag_sqrt", "mag_sqrt"),
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, flint_mode);
    }
    for demo_name in [
        "demo_unsigned_vector_content_chained",
        "demo_unsigned_vector_content_chained_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "_fmpz_vec_content_chained",
        );
    }
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_extended_gcd_partial",
        "fmpz_xgcd_partial",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_to_height",
        "fmpq_height",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_into_height",
        "fmpq_height",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_height_significant_bits",
        "fmpq_height_bits",
    );
    check_demo_against_flint(&oracle, "../malachite-q", "demo_rational_gcd", "fmpq_gcd");
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_extended_gcd",
        "fmpq_gcd_cofactors",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_farey_neighbors",
        "fmpq_farey_neighbors",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-q",
        "demo_rational_harmonic_number",
        "fmpq_harmonic",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_dedekind_sum",
        "fmpq_dedekind_sum",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_bell_number",
        "arith_bell_number",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_bell_numbers_prefix",
        "arith_bell_number_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_bernoulli_number_denominator",
        "arith_bernoulli_number_denom",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-q",
        "demo_rational_bernoulli_number",
        "arith_bernoulli_number",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-q",
        "demo_bernoulli_numbers_prefix",
        "arith_bernoulli_number_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-q",
        "demo_even_bernoulli_numbers_prefix",
        "arith_bernoulli_number_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-q",
        "demo_rational_polynomial_bernoulli_polynomial",
        "arith_bernoulli_polynomial",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_integer_euler_number",
        "arith_euler_number",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_integer_euler_numbers_prefix",
        "arith_euler_number_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-q",
        "demo_rational_polynomial_euler_polynomial",
        "arith_euler_polynomial",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_landau_function_prefix",
        "arith_landau_function_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_polynomial_rising_factorial_polynomial",
        "arith_stirling_number_1u_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_polynomial_rising_factorial_polynomial_truncated",
        "arith_stirling_number_1u_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_polynomial_touchard_polynomial",
        "arith_stirling_number_2_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_polynomial_touchard_polynomial_truncated",
        "arith_stirling_number_2_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_stirling_number_of_the_second_kind",
        "arith_stirling_number_2",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_unsigned_stirling_number_of_the_first_kind",
        "arith_stirling_number_1u",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_integer_stirling_number_of_the_first_kind",
        "arith_stirling_number_1",
    );
    for (demo, mode) in [
        (
            "demo_natural_matrix_unsigned_stirling_matrix_of_the_first_kind",
            "arith_stirling_matrix_1u",
        ),
        (
            "demo_integer_matrix_stirling_matrix_of_the_first_kind",
            "arith_stirling_matrix_1",
        ),
        (
            "demo_natural_matrix_stirling_matrix_of_the_second_kind",
            "arith_stirling_matrix_2",
        ),
    ] {
        check_demo_against_flint_no_special_with_limit(
            &oracle,
            "../malachite-nz",
            demo,
            mode,
            1000,
        );
    }
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_integer_polynomial_falling_factorial_polynomial",
        "arith_stirling_number_1_vec",
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_integer_polynomial_falling_factorial_polynomial_truncated",
        "arith_stirling_number_1_vec",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_exhaustive_by_height",
        "fmpq_next_minimal",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_exhaustive_signed_by_height",
        "fmpq_next_signed_minimal",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_reconstruct",
        "fmpq_reconstruct",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_reconstruct_ref",
        "fmpq_reconstruct",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_reconstruct_with_bounds",
        "fmpq_reconstruct_2",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_reconstruct_with_bounds_ref",
        "fmpq_reconstruct_2",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_reconstruct_tier_rows",
        "fmpq_reconstruct",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-q",
        "demo_rational_reconstruct_tier_rows",
        "fmpq_reconstruct_2",
    );

    // Edge rows for the multi-modulus CRT quirks: a single modulus of 1 is usable, but a 1 or a

    // Every case from test_balanced_mod in malachite-nz's IntegerPolynomial tests, including the
    // The generated cases from balanced_mod_properties: the (polynomial, nonzero modulus) pairs, by
    // value, by reference, and in place, and every polynomial against the moduli 1, -1, and 2.
    for demo_name in [
        "demo_integer_polynomial_balanced_mod",
        "demo_integer_polynomial_balanced_mod_ref",
        "demo_integer_polynomial_balanced_mod_assign",
        "demo_integer_polynomial_balanced_mod_small_moduli",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_scalar_smod_fmpz",
        );
    }

    // The generated cases from balanced_mod_properties in malachite-nz's IntegerVector tests: the
    // (vector, nonzero modulus) pairs, by value, by reference, and in place, and every vector
    // against the moduli 1, -1, and 2.
    for demo_name in [
        "demo_integer_vector_balanced_mod",
        "demo_integer_vector_balanced_mod_ref",
        "demo_integer_vector_balanced_mod_assign",
        "demo_integer_vector_balanced_mod_small_moduli",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "_fmpz_vec_scalar_smod_fmpz",
        );
    }

    // Every case from test_mod_op in malachite-nz's IntegerPolynomial tests, and the The generated
    // cases from mod_op_properties, and the u128 ones from mod_op_unsigned_properties.
    for demo_name in [
        "demo_integer_polynomial_mod_op",
        "demo_integer_polynomial_mod_op_ref",
        "demo_integer_polynomial_mod_op_power_of_2_moduli",
        "demo_integer_polynomial_mod_op_unsigned_u128",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_scalar_mod_fmpz",
        );
    }

    // The cases from test_mod_op_unsigned whose modulus fits in a word. The generated cases from
    // mod_op_unsigned_properties, for every word-sized type.
    for demo_name in [
        "demo_integer_polynomial_mod_op_unsigned_u8",
        "demo_integer_polynomial_mod_op_unsigned_u16",
        "demo_integer_polynomial_mod_op_unsigned_u32",
        "demo_integer_polynomial_mod_op_unsigned_u64",
        "demo_integer_polynomial_mod_op_unsigned_usize",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_get_nmod_poly",
        );
    }

    // Every case from test_rem, test_rem_lowers_the_degree, test_rem_unsigned, and test_mod_op The
    // generated cases from rem_properties and rem_unsigned_properties, in every form.
    for demo_name in [
        "demo_natural_polynomial_rem",
        "demo_natural_polynomial_rem_ref",
        "demo_natural_polynomial_rem_assign",
        "demo_natural_polynomial_mod_op",
        "demo_natural_polynomial_mod_assign",
        "demo_natural_polynomial_rem_special_moduli",
        "demo_natural_polynomial_rem_unsigned_u8",
        "demo_natural_polynomial_rem_unsigned_u16",
        "demo_natural_polynomial_rem_unsigned_u32",
        "demo_natural_polynomial_rem_unsigned_u64",
        "demo_natural_polynomial_rem_unsigned_u128",
        "demo_natural_polynomial_rem_unsigned_usize",
        "demo_natural_polynomial_rem_unsigned_ref_u8",
        "demo_natural_polynomial_rem_unsigned_ref_u16",
        "demo_natural_polynomial_rem_unsigned_ref_u32",
        "demo_natural_polynomial_rem_unsigned_ref_u64",
        "demo_natural_polynomial_rem_unsigned_ref_u128",
        "demo_natural_polynomial_rem_unsigned_ref_usize",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_mod_poly_set_fmpz_poly",
        );
    }

    for demo_name in [
        "demo_u8_primitive_root_prime",
        "demo_u16_primitive_root_prime",
        "demo_u32_primitive_root_prime",
        "demo_u64_primitive_root_prime",
        "demo_usize_primitive_root_prime",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "n_primitive_root_prime",
        );
    }

    for demo_name in [
        "demo_u8_is_prime",
        "demo_u8_is_prime_primes",
        "demo_u16_is_prime",
        "demo_u16_is_prime_primes",
        "demo_u32_is_prime",
        "demo_u32_is_prime_primes",
        "demo_u64_is_prime",
        "demo_u64_is_prime_primes",
        "demo_usize_is_prime",
        "demo_usize_is_prime_primes",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "n_is_prime");
    }

    for demo_name in [
        "demo_u8_factor",
        "demo_u16_factor",
        "demo_u32_factor",
        "demo_u64_factor",
        "demo_usize_factor",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "n_factor");
    }
    check_demo_against_flint(
        &oracle,
        "../malachite-base",
        "demo_u64_factor_pollard_brent_single",
        "n_factor_pollard_brent_single",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-base",
        "demo_u64_factor_squfof",
        "n_factor_SQUFOF",
    );
    for (demo_name, flint_mode) in [
        ("demo_u128_factor", "fmpz_factor"),
        ("demo_u128_factor_pollard_brent", "n_ll_factor_rho"),
        ("demo_u128_factor_ecm", "n_ll_factor_ecm"),
        ("demo_u64_factor_ecm", "n_factor_ecm"),
        ("demo_u128_factor_squfof", "n_ll_factor_SQUFOF"),
        ("demo_u128_qsieve_parameters", "qsieve_parameters"),
        ("demo_u128_qsieve_polynomials", "qsieve_polynomials"),
        ("demo_u128_qsieve_relations", "qsieve_relations"),
        ("demo_u128_qsieve_factor", "qsieve_factor"),
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, flint_mode);
    }
    // The stages of the Natural quadratic sieve, whose random modes draw n with a mean of 200 bits.
    // Collecting relations and factoring take much longer than the earlier stages, so fewer lines
    // are checked.
    for (demo_name, flint_mode, limit) in [
        ("demo_natural_qsieve_parameters", "qsieve_parameters", 3000),
        (
            "demo_natural_qsieve_polynomials",
            "qsieve_polynomials",
            3000,
        ),
        ("demo_natural_qsieve_sieve", "qsieve_sieve", 3000),
        ("demo_natural_qsieve_relations", "qsieve_relations", 300),
        ("demo_natural_qsieve_factor", "qsieve_factor", 100),
    ] {
        check_demo_against_flint_random_modes_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            limit,
        );
    }
    // Partial factoring of Naturals by trial division, against fmpz_factor_trial and
    // fmpz_factor_trial_range, comparing FLINT's factor lists in order.
    for (demo_name, flint_mode) in [
        ("demo_natural_factor_trial", "fmpz_factor_trial"),
        ("demo_natural_factor_trial_range", "fmpz_factor_trial_range"),
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, flint_mode);
    }
    // Pollard-Brent rho with given starting values, against fmpz_factor_pollard_brent_single, and
    // with random ones, against fmpz_factor_pollard_brent with a freshly initialized random state
    // per line.
    for (demo_name, flint_mode) in [
        (
            "demo_natural_factor_pollard_brent_single",
            "fmpz_factor_pollard_brent_single",
        ),
        (
            "demo_natural_factor_pollard_brent",
            "fmpz_factor_pollard_brent",
        ),
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, flint_mode);
    }
    // Factor refinement, against fmpz_factor_refine.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_factor_refine",
        "fmpz_factor_refine",
    );
    // ECM, against fmpz_factor_ecm with a freshly initialized random state per line.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_natural_factor_ecm",
        "fmpz_factor_ecm",
    );
    // Partial factoring by trial division and ECM, against _fmpz_factor_smooth with adaptive 0 and
    // 1, and complete factoring, against fmpz_factor; both are fixed copies in
    // factor_smooth_fixed.c.
    for (demo_name, flint_mode, limit) in [
        ("demo_natural_factor_smooth", "fmpz_factor_smooth", 1000),
        (
            "demo_natural_factor_smooth_adaptive",
            "fmpz_factor_smooth",
            1000,
        ),
        ("demo_natural_factor", "fmpz_factor", 1000),
    ] {
        check_demo_against_flint_random_modes_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            limit,
        );
    }
    // Euler's totient function, the Möbius function, squarefreeness, and the divisor function, of
    // the primitive unsigneds, against the fmpz functions (which call the word-sized ones below
    // 2^64).
    for (op, flint_mode) in [
        ("totient", "fmpz_euler_phi"),
        ("moebius_mu", "fmpz_moebius_mu"),
        ("is_squarefree", "fmpz_is_squarefree"),
        ("divisor_sigma", "fmpz_divisor_sigma"),
        ("checked_divisor_sigma", "fmpz_divisor_sigma"),
    ] {
        for t in ["u8", "u16", "u32", "u64", "u128", "usize"] {
            check_demo_against_flint(
                &oracle,
                "../malachite-base",
                &format!("demo_{op}_{t}"),
                flint_mode,
            );
        }
    }
    // The same functions of Naturals, directly and from a factorization.
    for (demo_name, flint_mode) in [
        ("demo_natural_totient", "fmpz_euler_phi"),
        ("demo_natural_factors_totient", "fmpz_euler_phi"),
        ("demo_natural_moebius_mu", "fmpz_moebius_mu"),
        ("demo_natural_factors_moebius_mu", "fmpz_moebius_mu"),
        ("demo_natural_is_squarefree", "fmpz_is_squarefree"),
        ("demo_natural_factors_is_squarefree", "fmpz_is_squarefree"),
        ("demo_natural_divisor_sigma", "fmpz_divisor_sigma"),
        ("demo_natural_factors_divisor_sigma", "fmpz_divisor_sigma"),
    ] {
        check_demo_against_flint_random_modes_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            1000,
        );
    }
    // Divisors, the Ramanujan tau function, and sums of squares, of the primitive unsigneds,
    // against arith_divisors, arith_ramanujan_tau, and arith_sum_of_squares.
    // The tau and sum-of-squares demos use small inputs, from a generator without a special_random
    // mode.
    for (op, flint_mode, special) in [
        ("divisors", "arith_divisors", true),
        ("unordered_divisors", "arith_divisors", true),
        ("checked_ramanujan_tau", "arith_ramanujan_tau", false),
        (
            "checked_sum_of_squares_count",
            "arith_sum_of_squares",
            false,
        ),
    ] {
        for t in ["u8", "u16", "u32", "u64", "u128", "usize"] {
            let demo_name = format!("demo_{op}_{t}");
            if special {
                check_demo_against_flint(&oracle, "../malachite-base", &demo_name, flint_mode);
            } else {
                check_demo_against_flint_no_special(
                    &oracle,
                    "../malachite-base",
                    &demo_name,
                    flint_mode,
                );
            }
        }
    }
    // The same functions of Naturals, directly and from a factorization, and the series. The
    // divisor demos use the factoring inputs, of enlarged random sizes; the others use small inputs,
    // from a generator without a special_random mode.
    for demo_name in [
        "demo_natural_divisors",
        "demo_natural_unordered_divisors",
        "demo_natural_factors_divisors",
        "demo_natural_factors_unordered_divisors",
    ] {
        check_demo_against_flint_random_modes_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            "arith_divisors",
            1000,
        );
    }
    for (demo_name, flint_mode) in [
        ("demo_natural_ramanujan_tau", "arith_ramanujan_tau"),
        ("demo_natural_factors_ramanujan_tau", "arith_ramanujan_tau"),
        ("demo_natural_sum_of_squares_count", "arith_sum_of_squares"),
        (
            "demo_integer_polynomial_ramanujan_tau_series",
            "arith_ramanujan_tau_series",
        ),
        (
            "demo_natural_polynomial_sum_of_squares_count_series",
            "arith_sum_of_squares_vec",
        ),
    ] {
        check_demo_against_flint_no_special_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            1000,
        );
    }
    // Discrete logarithms, against n_discrete_log_bsgs for moduli of up to 40 bits (whose throw
    // when there is no logarithm is caught), fmpz_mod_discrete_log_pohlig_hellman for prime moduli,
    // and FLINT's factorization for the order of the base otherwise.
    for t in ["u8", "u16", "u32", "u64", "u128", "usize"] {
        for op in ["", "_prime_modulus", "_precomputed"] {
            check_demo_against_flint(
                &oracle,
                "../malachite-base",
                &format!("demo_mod_discrete_log{op}_{t}"),
                "mod_discrete_log",
            );
        }
    }
    for demo_name in [
        "demo_natural_mod_discrete_log",
        "demo_natural_mod_discrete_log_ref_ref_ref",
        "demo_natural_mod_discrete_log_precomputed",
    ] {
        check_demo_against_flint_random_modes_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            "mod_discrete_log",
            1000,
        );
    }
    // Random primes, which must be prime (proven) or probable primes, by fmpz_is_prime and
    // fmpz_is_probabprime. The mean-bits demos do not depend on the generator mode, so they run in
    // one mode.
    for t in ["u8", "u16", "u32", "u64", "u128", "usize"] {
        for (op, flint_mode) in [
            ("random_unsigned_primes_with_bits", "fmpz_is_prime"),
            (
                "random_unsigned_probable_primes_with_bits",
                "fmpz_is_probabprime",
            ),
        ] {
            check_demo_against_flint(
                &oracle,
                "../malachite-base",
                &format!("demo_{op}_{t}"),
                flint_mode,
            );
        }
        for (op, flint_mode) in [
            ("random_unsigned_primes", "fmpz_is_prime"),
            ("random_unsigned_probable_primes", "fmpz_is_probabprime"),
        ] {
            plan_demo(
                "FLINT",
                &oracle,
                "../malachite-base",
                &format!("demo_{op}_{t}"),
                flint_mode,
                &MODES[1..2],
                LIMIT,
            );
        }
    }
    for (demo_name, flint_mode) in [
        ("demo_natural_get_random_prime_with_bits", "fmpz_is_prime"),
        (
            "demo_natural_get_random_probable_prime_with_bits",
            "fmpz_is_probabprime",
        ),
    ] {
        check_demo_against_flint_no_special_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            1000,
        );
    }
    for (demo_name, flint_mode) in [
        ("demo_natural_random_primes_with_bits", "fmpz_is_prime"),
        (
            "demo_natural_random_probable_primes_with_bits",
            "fmpz_is_probabprime",
        ),
        ("demo_natural_random_primes", "fmpz_is_prime"),
        ("demo_natural_random_probable_primes", "fmpz_is_probabprime"),
    ] {
        plan_demo(
            "FLINT",
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            &MODES[1..2],
            1000,
        );
    }
    // The primality of Gaussian integers, against fmpzi_is_prime and fmpzi_is_probabprime.
    for (demo_name, flint_mode) in [
        ("demo_gaussian_integer_is_prime", "fmpzi_is_prime"),
        ("demo_gaussian_integer_is_prime_primes", "fmpzi_is_prime"),
        (
            "demo_gaussian_integer_is_probable_prime",
            "fmpzi_is_probabprime",
        ),
    ] {
        check_demo_against_flint_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            1000,
        );
    }
    // Gaussian factorizations, validated with fmpzi arithmetic and fmpzi_is_prime, since FLINT has
    // no Gaussian factorization. Each line is a full factorization, so fewer lines are checked.
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_gaussian_integer_factor",
        "gaussian_factor",
        300,
    );

    // The next prime and the next probable prime, of the primitive unsigneds below the largest
    // power of 2 of their type and of Naturals, against fmpz_nextprime with proved 1 and 0.
    for demo_name in [
        "demo_next_prime_u8",
        "demo_next_prime_u16",
        "demo_next_prime_u32",
        "demo_next_prime_u64",
        "demo_next_prime_u128",
        "demo_next_prime_usize",
        "demo_next_prime_assign_u8",
        "demo_next_prime_assign_u16",
        "demo_next_prime_assign_u32",
        "demo_next_prime_assign_u64",
        "demo_next_prime_assign_u128",
        "demo_next_prime_assign_usize",
        "demo_next_probable_prime_u8",
        "demo_next_probable_prime_u16",
        "demo_next_probable_prime_u32",
        "demo_next_probable_prime_u64",
        "demo_next_probable_prime_u128",
        "demo_next_probable_prime_usize",
        "demo_next_probable_prime_assign_u8",
        "demo_next_probable_prime_assign_u16",
        "demo_next_probable_prime_assign_u32",
        "demo_next_probable_prime_assign_u64",
        "demo_next_probable_prime_assign_u128",
        "demo_next_probable_prime_assign_usize",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "fmpz_nextprime");
    }
    for demo_name in [
        "demo_natural_next_prime",
        "demo_natural_next_prime_ref",
        "demo_natural_next_prime_assign",
        "demo_natural_next_probable_prime",
        "demo_natural_next_probable_prime_ref",
        "demo_natural_next_probable_prime_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_nextprime");
    }

    for demo_name in [
        "demo_u8_is_probable_prime",
        "demo_u16_is_probable_prime",
        "demo_u32_is_probable_prime",
        "demo_u64_is_probable_prime",
        "demo_u128_is_probable_prime",
        "demo_usize_is_probable_prime",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "fmpz_is_probabprime",
        );
    }

    for demo_name in [
        "demo_u8_is_strong_probable_prime",
        "demo_u16_is_strong_probable_prime",
        "demo_u32_is_strong_probable_prime",
        "demo_u64_is_strong_probable_prime",
        "demo_u128_is_strong_probable_prime",
        "demo_usize_is_strong_probable_prime",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "fmpz_is_strong_probabprime",
        );
    }
    for demo_name in [
        "demo_natural_is_probable_prime",
        "demo_natural_is_probable_prime_odd",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_is_probabprime");
    }
    for demo_name in [
        "demo_natural_is_strong_probable_prime",
        "demo_natural_is_strong_probable_prime_ref",
        "demo_natural_is_strong_probable_prime_odd_base_2",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_is_strong_probabprime",
        );
    }
    // The primality tests, which prove primality with the n - 1 and n + 1 tests, falling back to
    // APR-CL.
    for demo_name in ["demo_u128_is_prime", "demo_u128_is_prime_primes"] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "fmpz_is_prime");
    }
    for demo_name in [
        "demo_natural_is_prime",
        "demo_natural_is_prime_odd",
        "demo_natural_is_prime_primes",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_is_prime");
    }
    // The APR-CL test, which settles every input.
    for demo_name in [
        "demo_u128_is_prime_aprcl",
        "demo_u128_is_prime_aprcl_primes",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "fmpz_is_prime");
    }
    for demo_name in [
        "demo_natural_is_prime_aprcl",
        "demo_natural_is_prime_aprcl_primes",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_is_prime");
    }
    // Elliptic curve primality certificates: fixture certificates from FLINT's ecpp_prove,
    // unchanged and corrupted, verified, printed, and read back.
    for (demo_name, flint_mode) in [
        ("demo_ecpp_certificate_verify", "ecpp_verify"),
        ("demo_ecpp_step_verify", "ecpp_verify_step"),
        ("demo_ecpp_certificate_to_string", "ecpp_cert_get_str"),
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, flint_mode);
    }
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_certificate_from_str",
        "ecpp_cert_set_str",
    );
    // The number theory of the ECPP prover: Cornacchia's algorithm on prime and composite n, and the
    // discriminant pool, its cost estimates, and the choice of a class field tower.
    for (demo_name, flint_mode) in [
        ("demo_ecpp_cornacchia", "ecpp_cornacchia"),
        ("demo_ecpp_disc_cost_n", "ecpp_disc_cost_n"),
        ("demo_ecpp_disc_use_tower", "ecpp_disc_use_tower"),
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, flint_mode);
    }
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_disc_table",
        "ecpp_disc_table",
        300,
    );
    // The fixed-point class polynomial numerics of the ECPP prover: pi, the complex exponential,
    // and eta, j, and the Weber invariant at CM points, against FLINT's ball arithmetic.
    for (demo_name, flint_mode) in [
        ("demo_ecpp_fixed_pi", "ecpp_fixed_pi"),
        ("demo_ecpp_complex_exp", "ecpp_complex_exp"),
        ("demo_ecpp_eta", "ecpp_eta"),
        ("demo_ecpp_j", "ecpp_j"),
        ("demo_ecpp_weber_value", "ecpp_weber_value"),
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, flint_mode);
    }
    // Hilbert class polynomials, compared exactly through a summary of their coefficients.
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_hilbert_class_poly",
        "ecpp_hilbert_class_poly",
        300,
    );
    // The factor of the Hilbert class polynomial over the genus field, modulo a prime.
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_class_poly_genus",
        "ecpp_class_poly_genus",
        300,
    );
    // Binary quadratic forms: the reduced forms of a discriminant (in FLINT's order), their
    // composition and powers, and the class group series of the class field tower.
    for (demo_name, flint_mode) in [
        ("demo_ecpp_reduced_forms", "ecpp_reduced_forms"),
        ("demo_ecpp_form_compose", "ecpp_form_compose"),
        ("demo_ecpp_form_pow", "ecpp_form_pow"),
        ("demo_ecpp_class_group_series", "ecpp_class_group_series"),
    ] {
        check_demo_against_flint_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            2000,
        );
    }
    // The numerical data of the class field tower: the class polynomial of the bottom level and the
    // Hecke numerators (and Kummer data) of each level above it.
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_tower_numerics",
        "ecpp_tower_numerics",
        300,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_cbrt_mod",
        "ecpp_cbrt_mod",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_root_mod_p",
        "ecpp_root_mod_p",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_weber_to_j",
        "ecpp_weber_to_j",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_class_poly_tower",
        "ecpp_class_poly_tower",
        300,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_curve_from_j",
        "ecpp_curve_from_j",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_random_point",
        "ecpp_random_point",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_find_point",
        "ecpp_find_point",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_class_poly_root",
        "ecpp_class_poly_root",
        300,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_realise",
        "ecpp_realise",
        300,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_tune",
        "ecpp_tune",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_sqrt_mod_shared",
        "ecpp_sqrt_mod_shared",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_remainder_tree",
        "ecpp_remainder_tree",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_scan",
        "ecpp_scan",
        300,
    );
    // The prover: the outcome against FLINT's ecpp_prove, and each certificate through FLINT's
    // ecpp_verify.
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_certificate_prove",
        "ecpp_prove",
        300,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_root_radicals",
        "ecpp_root_radicals",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ecpp_poly_root",
        "ecpp_poly_root",
        1000,
    );
    check_demo_against_flint_no_special(
        &oracle,
        "../malachite-nz",
        "demo_natural_divisor_in_residue_class_lenstra",
        "fmpz_divisor_in_residue_class_lenstra",
    );

    // Every case from test_evaluate in malachite-nz's IntegerPolynomial and NaturalPolynomial
    // tests, checked against FLINT's evaluation and against each of the two algorithms it chooses
    // between. The generated cases from evaluate_properties: by value and by reference, polynomials
    // of degree at least 50 (which take the divide-and-conquer path), and each algorithm on its
    // own. The generated cases from evaluate_integer_polynomial_rational_properties.
    for (demo_name, flint_mode) in [
        (
            "demo_integer_polynomial_evaluate_rational",
            "fmpz_poly_evaluate_fmpq",
        ),
        (
            "demo_integer_polynomial_evaluate_rational_ref",
            "fmpz_poly_evaluate_fmpq",
        ),
        (
            "demo_integer_polynomial_evaluate_rational_long",
            "fmpz_poly_evaluate_fmpq",
        ),
        (
            "demo_integer_polynomial_evaluate_rational_horner",
            "fmpz_poly_evaluate_horner_fmpq",
        ),
        (
            "demo_integer_polynomial_evaluate_rational_divide_and_conquer",
            "fmpz_poly_evaluate_divconquer_fmpq",
        ),
        (
            "demo_integer_polynomial_evaluate_rational_divide_and_conquer_long",
            "fmpz_poly_evaluate_divconquer_fmpq",
        ),
    ] {
        check_demo_against_flint(&oracle, "../malachite-q", demo_name, flint_mode);
    }

    // Every case from test_evaluate_rational_polynomial in malachite-q's tests, and the generated
    for demo_name in [
        "demo_rational_polynomial_evaluate",
        "demo_rational_polynomial_evaluate_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-q",
            demo_name,
            "fmpq_poly_evaluate_fmpq",
        );
    }

    // Every case from test_evaluate_rational_polynomial_integer in malachite-q's tests, and the
    for demo_name in [
        "demo_rational_polynomial_evaluate_integer",
        "demo_rational_polynomial_evaluate_integer_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-q",
            demo_name,
            "fmpq_poly_evaluate_fmpz",
        );
    }

    // Every case from test_mod_power_of_2_evaluate in malachite-nz's NaturalPolynomial tests, and
    // the
    for demo_name in [
        "demo_natural_polynomial_mod_power_of_2_evaluate",
        "demo_natural_polynomial_mod_power_of_2_evaluate_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_mod_poly_evaluate_fmpz",
        );
    }

    // Every case from test_mod_power_of_2_evaluate in malachite-base's UnsignedPolynomial tests,
    for demo_name in [
        "demo_unsigned_polynomial_mod_power_of_2_evaluate",
        "demo_unsigned_polynomial_mod_power_of_2_evaluate_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "fmpz_mod_poly_evaluate_fmpz",
        );
    }

    // Every case from test_mod_evaluate_u64 in malachite-nz's IntegerPolynomial tests, and the
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_integer_polynomial_mod_evaluate_u64",
        "fmpz_poly_evaluate_mod",
    );

    // Every case from test_mod_evaluate in malachite-base's UnsignedPolynomial tests, and the
    for demo_name in [
        "demo_unsigned_polynomial_mod_evaluate",
        "demo_unsigned_polynomial_mod_evaluate_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            demo_name,
            "fmpz_mod_poly_evaluate_fmpz",
        );
    }

    // Every case from test_mod_evaluate in malachite-nz's NaturalPolynomial tests, and the
    // generated
    for demo_name in [
        "demo_natural_polynomial_mod_evaluate",
        "demo_natural_polynomial_mod_evaluate_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_mod_poly_evaluate_fmpz",
        );
    }

    // Every case from test_add and test_add_self in malachite-q's RationalPolynomial tests, and the
    for demo_name in [
        "demo_rational_polynomial_add",
        "demo_rational_polynomial_add_val_ref",
        "demo_rational_polynomial_add_ref_val",
        "demo_rational_polynomial_add_ref_ref",
        "demo_rational_polynomial_add_assign",
        "demo_rational_polynomial_add_assign_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-q", demo_name, "fmpq_poly_add");
    }

    // Every case from test_sub and test_sub_self in malachite-q's RationalPolynomial tests, and the
    for demo_name in [
        "demo_rational_polynomial_sub",
        "demo_rational_polynomial_sub_val_ref",
        "demo_rational_polynomial_sub_ref_val",
        "demo_rational_polynomial_sub_ref_ref",
        "demo_rational_polynomial_sub_assign",
        "demo_rational_polynomial_sub_assign_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-q", demo_name, "fmpq_poly_sub");
    }

    // Every case from test_add_truncated in malachite-nz's IntegerPolynomial tests, and the
    for demo_name in [
        "demo_integer_polynomial_add_truncated",
        "demo_integer_polynomial_add_truncated_val_ref",
        "demo_integer_polynomial_add_truncated_ref_val",
        "demo_integer_polynomial_add_truncated_ref_ref",
        "demo_integer_polynomial_add_truncated_assign",
        "demo_integer_polynomial_add_truncated_assign_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_add_series",
        );
    }

    // Every case from test_add_truncated in malachite-nz's NaturalPolynomial tests, and the
    for demo_name in [
        "demo_natural_polynomial_add_truncated",
        "demo_natural_polynomial_add_truncated_val_ref",
        "demo_natural_polynomial_add_truncated_ref_val",
        "demo_natural_polynomial_add_truncated_ref_ref",
        "demo_natural_polynomial_add_truncated_assign",
        "demo_natural_polynomial_add_truncated_assign_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_add_series",
        );
    }

    // Every case from test_sub_truncated in malachite-nz's IntegerPolynomial tests, and the
    for demo_name in [
        "demo_integer_polynomial_sub_truncated",
        "demo_integer_polynomial_sub_truncated_val_ref",
        "demo_integer_polynomial_sub_truncated_ref_val",
        "demo_integer_polynomial_sub_truncated_ref_ref",
        "demo_integer_polynomial_sub_truncated_assign",
        "demo_integer_polynomial_sub_truncated_assign_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_sub_series",
        );
    }

    // Every case from test_add_truncated and test_add_truncated_self in malachite-q's
    for demo_name in [
        "demo_rational_polynomial_add_truncated",
        "demo_rational_polynomial_add_truncated_val_ref",
        "demo_rational_polynomial_add_truncated_ref_val",
        "demo_rational_polynomial_add_truncated_ref_ref",
        "demo_rational_polynomial_add_truncated_assign",
        "demo_rational_polynomial_add_truncated_assign_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-q", demo_name, "fmpq_poly_add_series");
    }

    // Every case from test_sub_truncated and test_sub_truncated_self in malachite-q's
    for demo_name in [
        "demo_rational_polynomial_sub_truncated",
        "demo_rational_polynomial_sub_truncated_val_ref",
        "demo_rational_polynomial_sub_truncated_ref_val",
        "demo_rational_polynomial_sub_truncated_ref_ref",
        "demo_rational_polynomial_sub_truncated_assign",
        "demo_rational_polynomial_sub_truncated_assign_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-q", demo_name, "fmpq_poly_sub_series");
    }

    // Every case from test_bit_pack in malachite-nz's IntegerPolynomial tests, and the generated
    for demo_name in [
        "demo_integer_polynomial_bit_pack",
        "demo_integer_polynomial_bit_pack_ref",
        "demo_integer_polynomial_bit_pack_small_bits",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_bit_pack");
    }

    // Every case from test_bit_pack in malachite-nz's NaturalPolynomial tests, and the generated
    for demo_name in [
        "demo_natural_polynomial_bit_pack",
        "demo_natural_polynomial_bit_pack_ref",
        "demo_natural_polynomial_bit_pack_small_bits",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_bit_pack");
    }

    // Every case from test_bit_unpack in malachite-nz's NaturalPolynomial tests, and the generated
    for demo_name in [
        "demo_natural_polynomial_bit_unpack",
        "demo_natural_polynomial_bit_unpack_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_bit_unpack_unsigned",
        );
    }

    // Every case from test_bit_unpack in malachite-nz's IntegerPolynomial tests, and the generated
    for demo_name in [
        "demo_integer_polynomial_bit_unpack",
        "demo_integer_polynomial_bit_unpack_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_bit_unpack",
        );
    }

    // Every case from test_mul_to_out_classical in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_mul_classical.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_to_out_classical",
        "_fmpz_poly_mul_classical",
    );

    // Every case from test_mul_to_out_tiny_1 in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_mul.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_to_out_tiny_1",
        "_fmpz_poly_mul",
    );

    // Every case from test_mul_to_out_tiny_2 in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_mul.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_to_out_tiny_2",
        "_fmpz_poly_mul",
    );

    // Every case from test_mul_greater_to_out in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_mul.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_greater_to_out",
        "_fmpz_poly_mul",
    );

    // Every case from test_mul in malachite-nz's IntegerPolynomial tests, and the generated cases
    // from its demos, against fmpz_poly_mul.
    for demo_name in [
        "demo_integer_polynomial_mul",
        "demo_integer_polynomial_mul_val_ref",
        "demo_integer_polynomial_mul_ref_val",
        "demo_integer_polynomial_mul_ref_ref",
        "demo_integer_polynomial_mul_assign",
        "demo_integer_polynomial_mul_assign_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_mul");
    }

    // Every case from test_mul_truncated_to_out_classical in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demos, against _fmpz_poly_mullow_classical.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_truncated_to_out_classical",
        "_fmpz_poly_mullow_classical",
    );

    // Every case from test_mul_truncated_to_out_tiny_1 in malachite-nz's IntegerPolynomial tests,
    // and the generated cases from its demos, against _fmpz_poly_mullow.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_truncated_to_out_tiny_1",
        "_fmpz_poly_mullow",
    );

    // Every case from test_mul_truncated_to_out_tiny_2 in malachite-nz's IntegerPolynomial tests,
    // and the generated cases from its demos, against _fmpz_poly_mullow.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_truncated_to_out_tiny_2",
        "_fmpz_poly_mullow",
    );

    // Every case from test_mul_truncated_to_out in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_mullow.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_truncated_to_out",
        "_fmpz_poly_mullow",
    );

    // Every case from test_mul_truncated in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against fmpz_poly_mullow.
    for demo_name in [
        "demo_integer_polynomial_mul_truncated",
        "demo_integer_polynomial_mul_truncated_val_ref",
        "demo_integer_polynomial_mul_truncated_ref_val",
        "demo_integer_polynomial_mul_truncated_ref_ref",
        "demo_integer_polynomial_mul_truncated_assign",
        "demo_integer_polynomial_mul_truncated_assign_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_mullow");
    }

    // Every case from test_mul_middle in malachite-nz's IntegerPolynomial and NaturalPolynomial
    // tests, and the generated cases from their demos, against fmpz_poly_mulmid.
    for demo_name in [
        "demo_integer_polynomial_mul_middle",
        "demo_integer_polynomial_mul_middle_val_ref",
        "demo_integer_polynomial_mul_middle_ref_val",
        "demo_integer_polynomial_mul_middle_ref_ref",
        "demo_integer_polynomial_mul_middle_assign",
        "demo_integer_polynomial_mul_middle_assign_ref",
        "demo_natural_polynomial_mul_middle",
        "demo_natural_polynomial_mul_middle_val_ref",
        "demo_natural_polynomial_mul_middle_ref_val",
        "demo_natural_polynomial_mul_middle_ref_ref",
        "demo_natural_polynomial_mul_middle_assign",
        "demo_natural_polynomial_mul_middle_assign_ref",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_mulmid");
    }

    // Every case from test_inverse_truncated in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against fmpz_poly_inv_series and its algorithms.
    for demo_name in [
        "demo_integer_polynomial_inverse_truncated",
        "demo_integer_polynomial_inverse_truncated_ref",
        "demo_integer_polynomial_inverse_truncated_unit",
        "demo_integer_polynomial_inverse_truncated_unit_ref",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_inv_series",
        );
    }

    // Every case from test_div_truncated in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against fmpz_poly_div_series and its algorithms.
    for demo_name in [
        "demo_integer_polynomial_div_truncated",
        "demo_integer_polynomial_div_truncated_val_ref",
        "demo_integer_polynomial_div_truncated_ref_val",
        "demo_integer_polynomial_div_truncated_ref_ref",
        "demo_integer_polynomial_div_truncated_assign",
        "demo_integer_polynomial_div_truncated_assign_ref",
        "demo_integer_polynomial_checked_div_truncated",
        "demo_integer_polynomial_checked_div_truncated_ref_ref",
        "demo_integer_polynomial_checked_div_truncated_exact",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "fmpz_poly_div_series",
        );
    }

    // Every case from the RationalPolynomial division tests in malachite-q, and the generated cases
    // from their demos, against fmpq_poly_divrem, fmpq_poly_divides, fmpq_poly_remove,
    // fmpq_poly_inv_series, and fmpq_poly_div_series.
    for (demo_names, flint_mode) in [
        (
            &[
                "demo_rational_polynomial_div_rem",
                "demo_rational_polynomial_div_rem_ref_ref",
                "demo_rational_polynomial_div_assign_rem",
                "demo_rational_polynomial_checked_div_rem",
                "demo_rational_polynomial_div",
                "demo_rational_polynomial_div_ref_ref",
                "demo_rational_polynomial_div_assign",
                "demo_rational_polynomial_checked_div",
                "demo_rational_polynomial_rem_by_polynomial",
                "demo_rational_polynomial_rem_by_polynomial_ref_ref",
                "demo_rational_polynomial_rem_by_polynomial_assign",
                "demo_rational_polynomial_checked_rem",
            ][..],
            "fmpq_poly_divrem",
        ),
        (
            &[
                "demo_rational_polynomial_div_exact_by_polynomial",
                "demo_rational_polynomial_div_exact_by_polynomial_ref_ref",
                "demo_rational_polynomial_div_exact_by_polynomial_assign",
                "demo_rational_polynomial_checked_div_exact",
                "demo_rational_polynomial_checked_div_exact_divisible",
                "demo_rational_polynomial_divisible_by",
                "demo_rational_polynomial_divisible_by_divisible",
            ][..],
            "fmpq_poly_divides",
        ),
        (
            &[
                "demo_rational_polynomial_remove_power",
                "demo_rational_polynomial_remove_power_ref_ref",
                "demo_rational_polynomial_remove_power_assign",
            ][..],
            "fmpq_poly_remove",
        ),
        (
            &[
                "demo_rational_polynomial_inverse_truncated",
                "demo_rational_polynomial_inverse_truncated_ref",
                "demo_rational_polynomial_inverse_truncated_invertible",
            ][..],
            "fmpq_poly_inv_series",
        ),
        (
            &[
                "demo_rational_polynomial_div_truncated",
                "demo_rational_polynomial_div_truncated_ref_ref",
                "demo_rational_polynomial_div_truncated_assign",
                "demo_rational_polynomial_checked_div_truncated",
            ][..],
            "fmpq_poly_div_series",
        ),
    ] {
        for demo_name in demo_names {
            check_demo_against_flint(&oracle, "../malachite-q", demo_name, flint_mode);
        }
    }

    // Long series and polynomials, which reach the Newton and divide-and-conquer algorithms. Their
    // lines are long, so fewer are checked.
    for (demo_name, flint_mode) in [
        (
            "demo_integer_polynomial_inverse_truncated_long",
            "fmpz_poly_inv_series",
        ),
        (
            "demo_integer_polynomial_div_truncated_long",
            "fmpz_poly_div_series",
        ),
        ("demo_integer_polynomial_div_long", "fmpz_poly_divrem"),
    ] {
        check_demo_against_flint_random_modes_with_limit(
            &oracle,
            "../malachite-nz",
            demo_name,
            flint_mode,
            100,
        );
    }

    // Every case from test_mul_high_to_out_classical in malachite-nz's IntegerPolynomial tests, and
    // the generated cases from its demos, against _fmpz_poly_mulhigh_classical.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_high_to_out_classical",
        "_fmpz_poly_mulhigh_classical",
    );

    // Every case from test_mul_middle_to_out_classical in malachite-nz's IntegerPolynomial tests,
    // and the generated cases from its demos, against _fmpz_poly_mulmid_classical.
    for demo_name in [
        "demo_mul_middle_to_out_classical",
        "demo_mul_middle_to_out_classical_square",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "_fmpz_poly_mulmid_classical",
        );
    }

    // Every case from test_mul_middle_to_out_tiny_1 in malachite-nz's IntegerPolynomial tests, and
    // the generated cases from its demos, against _fmpz_poly_mulmid.
    for demo_name in [
        "demo_mul_middle_to_out_tiny_1",
        "demo_mul_middle_to_out_tiny_1_square",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "_fmpz_poly_mulmid");
    }

    // Every case from test_mul_middle_to_out_tiny_2 in malachite-nz's IntegerPolynomial tests, and
    // the generated cases from its demos, against _fmpz_poly_mulmid.
    for demo_name in [
        "demo_mul_middle_to_out_tiny_2",
        "demo_mul_middle_to_out_tiny_2_square",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "_fmpz_poly_mulmid");
    }

    // Every case from test_mul_middle_to_out in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_mulmid.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_middle_to_out",
        "_fmpz_poly_mulmid",
    );

    // Every case from test_square_to_out_classical in malachite-nz's IntegerPolynomial tests, and
    // the generated cases from its demos, against _fmpz_poly_sqr_classical.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_to_out_classical",
        "_fmpz_poly_sqr_classical",
    );

    // Every case from test_square_to_out_tiny_1 in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_sqr.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_to_out_tiny_1",
        "_fmpz_poly_sqr",
    );

    // Every case from test_square_to_out_tiny_2 in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_sqr.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_to_out_tiny_2",
        "_fmpz_poly_sqr",
    );

    // Every case from test_square_to_out in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_sqr.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_to_out",
        "_fmpz_poly_sqr",
    );

    // Every case from test_square in malachite-nz's IntegerPolynomial tests, and the generated
    // cases from its demos, against fmpz_poly_sqr.
    for demo_name in [
        "demo_integer_polynomial_square",
        "demo_integer_polynomial_square_ref",
        "demo_integer_polynomial_square_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_sqr");
    }

    // Every case from test_square_truncated_to_out_classical in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demos, against _fmpz_poly_sqrlow_classical.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_truncated_to_out_classical",
        "_fmpz_poly_sqrlow_classical",
    );

    // Every case from test_square_truncated_to_out_tiny_1 in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demos, against _fmpz_poly_sqrlow.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_truncated_to_out_tiny_1",
        "_fmpz_poly_sqrlow",
    );

    // Every case from test_square_truncated_to_out_tiny_2 in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demos, against _fmpz_poly_sqrlow.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_truncated_to_out_tiny_2",
        "_fmpz_poly_sqrlow",
    );

    // Every case from test_square_truncated_to_out in malachite-nz's IntegerPolynomial tests, and
    // the generated cases from its demos, against _fmpz_poly_sqrlow.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_truncated_to_out",
        "_fmpz_poly_sqrlow",
    );

    // Every case from test_square_truncated in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against fmpz_poly_sqrlow.
    for demo_name in [
        "demo_integer_polynomial_square_truncated",
        "demo_integer_polynomial_square_truncated_ref",
        "demo_integer_polynomial_square_truncated_assign",
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, "fmpz_poly_sqrlow");
    }

    // Every case from test_mul_to_out_karatsuba in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demo, against _fmpz_poly_mul (FLINT 3.7 has no
    // _fmpz_poly_mul_karatsuba; the mode keeps that name).
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_to_out_karatsuba",
        "_fmpz_poly_mul_karatsuba",
    );

    // Every case from test_mul_truncated_to_out_karatsuba_n in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demo, against _fmpz_poly_mullow (FLINT 3.7 has no
    // _fmpz_poly_mullow_karatsuba_n; the mode keeps that name).
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_truncated_to_out_karatsuba_n",
        "_fmpz_poly_mullow_karatsuba_n",
    );

    // Every case from test_mul_truncated_to_out_karatsuba in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demo, against _fmpz_poly_mullow (FLINT 3.7 has no
    // _fmpz_poly_mullow_karatsuba; the mode keeps that name).
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_truncated_to_out_karatsuba",
        "_fmpz_poly_mullow_karatsuba",
    );

    // Every case from test_mul_high_to_out_karatsuba_n in malachite-nz's IntegerPolynomial tests,
    // and the generated cases from its demo, against _fmpz_poly_mulhigh_classical (FLINT 3.7 has no
    // _fmpz_poly_mulhigh_karatsuba_n; the mode keeps that name).
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_high_to_out_karatsuba_n",
        "_fmpz_poly_mulhigh_karatsuba_n",
    );

    // Every case from test_mul_high_to_out in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demo, against _fmpz_poly_mulhigh.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_high_to_out",
        "_fmpz_poly_mulhigh",
    );

    // Every case from test_square_to_out_karatsuba in malachite-nz's IntegerPolynomial tests, and
    // the generated cases from its demo, against _fmpz_poly_sqr (FLINT 3.7 has no
    // _fmpz_poly_sqr_karatsuba; the mode keeps that name).
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_to_out_karatsuba",
        "_fmpz_poly_sqr_karatsuba",
    );

    // Every case from test_square_truncated_to_out_karatsuba_n in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demo, against _fmpz_poly_sqrlow (FLINT 3.7 has no
    // _fmpz_poly_sqrlow_karatsuba_n; the mode keeps that name).
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_truncated_to_out_karatsuba_n",
        "_fmpz_poly_sqrlow_karatsuba_n",
    );

    // Every case from test_square_truncated_to_out_karatsuba in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demo, against _fmpz_poly_sqrlow (FLINT 3.7 has no
    // _fmpz_poly_sqrlow_karatsuba; the mode keeps that name).
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_truncated_to_out_karatsuba",
        "_fmpz_poly_sqrlow_karatsuba",
    );

    // Every case from test_mul_to_out_kronecker in malachite-nz's IntegerPolynomial tests, and the
    // generated cases from its demos, against _fmpz_poly_mul_KS.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_to_out_kronecker",
        "_fmpz_poly_mul_KS",
    );

    // Every case from test_mul_truncated_to_out_kronecker in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demos, against _fmpz_poly_mullow_KS.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_mul_truncated_to_out_kronecker",
        "_fmpz_poly_mullow_KS",
    );

    // Every case from test_mul_middle_to_out_kronecker in malachite-nz's IntegerPolynomial tests,
    // and the generated cases from its demos, against _fmpz_poly_mulmid_KS.
    for demo_name in [
        "demo_mul_middle_to_out_kronecker",
        "demo_mul_middle_to_out_kronecker_square",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "_fmpz_poly_mulmid_KS",
        );
    }

    // Every case from test_square_to_out_kronecker in malachite-nz's IntegerPolynomial tests, and
    // the generated cases from its demos, against _fmpz_poly_sqr_KS.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_to_out_kronecker",
        "_fmpz_poly_sqr_KS",
    );

    // Every case from test_square_truncated_to_out_kronecker in malachite-nz's IntegerPolynomial
    // tests, and the generated cases from its demos, against _fmpz_poly_sqrlow_KS.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_square_truncated_to_out_kronecker",
        "_fmpz_poly_sqrlow_KS",
    );

    // Every literal case from test_mul_middle_to_out_fft in malachite-nz's IntegerPolynomial tests,
    // and the generated cases from its demos, against _fmpz_poly_mul_mid_default_mpn_ctx, including
    // whether it declines.
    for demo_name in [
        "demo_mul_middle_to_out_fft",
        "demo_mul_middle_to_out_fft_square",
        "demo_mul_middle_to_out_fft_long",
        "demo_mul_middle_to_out_fft_long_square",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            demo_name,
            "_fmpz_poly_mul_mid_default_mpn_ctx",
        );
    }

    // The generated cases from the demos of the port of FLINT's Schönhage–Strassen code in
    // malachite-nz (`natural::arithmetic::mul::schonhage_strassen`), against the FLINT functions
    // they port. Demos whose lines are long run fewer of them.
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_add_signed_limb_mod_2expp1",
        "mpn_addmod_2expp1_1",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_sum_diff",
        "flint_mpn_sumdiff_n",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_norm_mod_2expp1",
        "mpn_normmod_2expp1",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_neg_mod_2expp1_to_out",
        "mpn_negmod_2expp1",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_mul_2exp_mod_2expp1_in_place",
        "mpn_mul_2expmod_2expp1",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_mul_2exp_mod_2expp1_to_out",
        "mpn_mul_2expmod_2expp1",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_div_2exp_mod_2expp1_in_place",
        "mpn_div_2expmod_2expp1",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_div_2exp_mod_2expp1_to_out",
        "mpn_div_2expmod_2expp1",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_fft_adjust",
        "fft_adjust",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_fft_adjust_sqrt2",
        "fft_adjust_sqrt2",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_butterfly_lsh_b",
        "butterfly_lshB",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_butterfly_rsh_b",
        "butterfly_rshB",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_fft_butterfly",
        "fft_butterfly",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_ifft_butterfly",
        "ifft_butterfly",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_fft_butterfly_sqrt2",
        "fft_butterfly_sqrt2",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_ifft_butterfly_sqrt2",
        "ifft_butterfly_sqrt2",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_fft_butterfly_twiddle",
        "fft_butterfly_twiddle",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_ifft_butterfly_twiddle",
        "ifft_butterfly_twiddle",
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_radix2",
        "fft_radix2",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ifft_radix2",
        "ifft_radix2",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_truncate1",
        "fft_truncate1",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_truncate",
        "fft_truncate",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ifft_truncate1",
        "ifft_truncate1",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ifft_truncate",
        "ifft_truncate",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_truncate_sqrt2",
        "fft_truncate_sqrt2",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ifft_truncate_sqrt2",
        "ifft_truncate_sqrt2",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_negacyclic",
        "fft_negacyclic",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ifft_negacyclic",
        "ifft_negacyclic",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_radix2_twiddle",
        "fft_radix2_twiddle",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ifft_radix2_twiddle",
        "ifft_radix2_twiddle",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_truncate1_twiddle",
        "fft_truncate1_twiddle",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ifft_truncate1_twiddle",
        "ifft_truncate1_twiddle",
        3000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_mfa_truncate_sqrt2_outer",
        "fft_mfa_truncate_sqrt2_outer",
        1500,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_ifft_mfa_truncate_sqrt2_outer",
        "ifft_mfa_truncate_sqrt2_outer",
        1500,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_mfa_truncate_sqrt2_inner",
        "fft_mfa_truncate_sqrt2_inner",
        1000,
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_limbs_mul_mod_2expp1_basecase",
        "flint_mpn_mulmod_2expp1_basecase",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_fft_naive_convolution_1",
        "fft_naive_convolution_1",
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_mulmod_2expp1_negacyclic",
        "_fft_mulmod_2expp1",
        3000,
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_fft_mulmod_2expp1",
        "fft_mulmod_2expp1",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_fft_adjust_limbs",
        "fft_adjust_limbs",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_fft_split_limbs",
        "fft_split_limbs",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_fft_split_bits",
        "fft_split_bits",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_fft_combine_limbs",
        "fft_combine_limbs",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_fft_combine_bits",
        "fft_combine_bits",
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_convolution",
        "fft_convolution",
        1000,
    );
    check_demo_against_flint_with_limit(
        &oracle,
        "../malachite-nz",
        "demo_fft_convolution_matrix_fourier",
        "fft_convolution",
        200,
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_integers_to_fermat_residues",
        "_fmpz_vec_get_fft",
    );
    check_demo_against_flint(
        &oracle,
        "../malachite-nz",
        "demo_integers_from_fermat_residues",
        "_fmpz_vec_set_fft",
    );

    // The generated cases from the demos of IntegerPolynomial's slice-level Schönhage–Strassen
    // multiplication, against _fmpz_poly_*_SS.
    for (demo_name, flint_mode) in [
        ("demo_mul_to_out_schonhage_strassen", "_fmpz_poly_mul_SS"),
        (
            "demo_mul_truncated_to_out_schonhage_strassen",
            "_fmpz_poly_mullow_SS",
        ),
        (
            "demo_mul_middle_to_out_schonhage_strassen",
            "_fmpz_poly_mulmid_SS",
        ),
        (
            "demo_mul_middle_to_out_schonhage_strassen_square",
            "_fmpz_poly_mulmid_SS",
        ),
        (
            "demo_mul_middle_to_out_schonhage_strassen_wide",
            "_fmpz_poly_mulmid_SS",
        ),
        (
            "demo_mul_middle_to_out_schonhage_strassen_wide_square",
            "_fmpz_poly_mulmid_SS",
        ),
        ("demo_square_to_out_schonhage_strassen", "_fmpz_poly_sqr_SS"),
        (
            "demo_square_truncated_to_out_schonhage_strassen",
            "_fmpz_poly_sqrlow_SS",
        ),
    ] {
        check_demo_against_flint(&oracle, "../malachite-nz", demo_name, flint_mode);
    }

    // The products of IntegerMatrixes and NaturalMatrixes, against fmpz_mat_mul. The `_large_*`
    // demos enlarge the random dimensions and element sizes to reach the dispatcher's algorithms
    // for large inputs (the blocked and double-word kernels, Waksman's and Strassen's algorithms,
    // and the multimodular algorithm); their lines are long, so they print fewer.
    for matrix in ["integer_matrix", "natural_matrix"] {
        for suffix in [
            "",
            "_val_ref",
            "_ref_val",
            "_ref_ref",
            "_assign",
            "_assign_ref",
        ] {
            check_demo_against_flint(
                &oracle,
                "../malachite-nz",
                &format!("demo_{matrix}_mul{suffix}"),
                "fmpz_mat_mul",
            );
        }
        for (suffix, limit) in [
            ("_large_dimensions_small_elements", 200),
            ("_large_dimensions_double_word_elements", 200),
            ("_large_elements", 100),
            ("_large_dimensions_and_elements", 20),
        ] {
            check_demo_against_flint_random_modes_with_limit(
                &oracle,
                "../malachite-nz",
                &format!("demo_{matrix}_mul{suffix}"),
                "fmpz_mat_mul",
                limit,
            );
        }
    }

    // The modular products of UnsignedMatrixes, against nmod_mat_mul. The small-moduli demo reaches
    // the packed classical algorithm, and the large-dimension demo, whose lines are very long,
    // Strassen's algorithm.
    for demo_name in [
        "demo_unsigned_matrix_mod_mul_matrix",
        "demo_unsigned_matrix_mod_mul_matrix_assign",
        "demo_unsigned_matrix_mod_mul_matrix_small_moduli",
    ] {
        check_demo_against_flint(&oracle, "../malachite-base", demo_name, "nmod_mat_mul");
    }
    check_demo_against_flint_random_modes_with_limit(
        &oracle,
        "../malachite-base",
        "demo_unsigned_matrix_mod_mul_matrix_large_dimensions",
        "nmod_mat_mul",
        5,
    );

    // The Howell and strong echelon forms of UnsignedMatrixes and NaturalMatrixes, against
    // nmod_mat_howell_form, nmod_mat_strong_echelon_form, fmpz_mat_howell_form_mod, and
    // fmpz_mat_strong_echelon_form_mod. The NaturalMatrix demos' moduli are products of powers of
    // small primes, so most have more than 64 bits and every case has zero divisors.
    for (crate_dir, matrix, flint_prefix) in [
        ("../malachite-base", "unsigned_matrix", "nmod_mat"),
        ("../malachite-nz", "natural_matrix", "fmpz_mod_mat"),
    ] {
        for (op, flint_op) in [
            ("mod_howell_form", "howell_form"),
            ("mod_strong_echelon_form", "strong_echelon_form"),
        ] {
            for suffix in ["", "_ref", "_assign"] {
                check_demo_against_flint(
                    &oracle,
                    crate_dir,
                    &format!("demo_{matrix}_{op}{suffix}"),
                    &format!("{flint_prefix}_{flint_op}"),
                );
            }
        }
    }
    // The LU decompositions, ranks, and determinants of UnsignedMatrixes, against nmod_mat_lu,
    // nmod_mat_rank, and nmod_mat_det. LU decomposition chooses its pivots as FLINT does, so the
    // permutation and both factors must match exactly. The large-dimension demos exercise the
    // delayed-reduction and recursive algorithms, and the determinant's LU and Howell methods.
    for (op, flint_mode) in [
        ("mod_lu_decomposition", "nmod_mat_lu"),
        ("mod_rank", "nmod_mat_rank"),
        ("mod_determinant", "nmod_mat_det"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            &format!("demo_unsigned_matrix_{op}"),
            flint_mode,
        );
    }
    for (op, flint_mode) in [
        ("mod_lu_decomposition", "nmod_mat_lu"),
        ("mod_determinant", "nmod_mat_det"),
    ] {
        check_demo_against_flint_random_modes_with_limit(
            &oracle,
            "../malachite-base",
            &format!("demo_unsigned_matrix_{op}_large_dimensions"),
            flint_mode,
            100,
        );
    }
    // Solutions of linear systems and inverses of UnsignedMatrixes, against nmod_mat_can_solve and
    // nmod_mat_inv. Both libraries return the solution whose elements in the rows of the non-pivot
    // columns are zero, so the solutions must match exactly.
    for (op, flint_mode) in [
        ("mod_solve", "nmod_mat_can_solve"),
        ("mod_solve_solvable", "nmod_mat_can_solve"),
        ("mod_solve_vector", "nmod_mat_can_solve_vec"),
        ("mod_inverse", "nmod_mat_inv"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            &format!("demo_unsigned_matrix_{op}"),
            flint_mode,
        );
    }
    // Reduced row echelon forms and nullspaces of UnsignedMatrixes, against nmod_mat_rref,
    // nmod_mat_nullspace, and nmod_mat_left_nullspace. Both forms are unique, and the nullspace
    // bases are built from them in the same way, so the results must match exactly.
    for (op, flint_mode) in [
        ("mod_reduced_row_echelon_form", "nmod_mat_rref"),
        ("mod_reduced_row_echelon_form_ref", "nmod_mat_rref"),
        ("mod_reduced_row_echelon_form_assign", "nmod_mat_rref"),
        ("mod_nullspace", "nmod_mat_nullspace"),
        ("mod_left_nullspace", "nmod_mat_left_nullspace"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-base",
            &format!("demo_unsigned_matrix_{op}"),
            flint_mode,
        );
    }
    check_demo_against_flint_random_modes_with_limit(
        &oracle,
        "../malachite-base",
        "demo_unsigned_matrix_mod_reduced_row_echelon_form_large_dimensions",
        "nmod_mat_rref",
        100,
    );
    // Triangular solving with NaturalMatrixes, against fmpz_mod_mat_solve_tril and
    // fmpz_mod_mat_solve_triu.
    for (op, flint_mode) in [
        ("mod_solve_lower_triangular", "fmpz_mod_mat_solve_tril"),
        (
            "mod_solve_lower_triangular_unit_diagonal",
            "fmpz_mod_mat_solve_tril",
        ),
        ("mod_solve_upper_triangular", "fmpz_mod_mat_solve_triu"),
        (
            "mod_solve_upper_triangular_unit_diagonal",
            "fmpz_mod_mat_solve_triu",
        ),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_natural_matrix_{op}"),
            flint_mode,
        );
    }
    // LU decompositions, ranks, and determinants of NaturalMatrixes, against fmpz_mod_mat_lu,
    // fmpz_mod_mat_rank, and fmpz_mod_mat_det. The LU and rank demos' moduli are prime, half of
    // them with more than 64 bits; the determinant demo's moduli are mostly composite, so that LU
    // decomposition often meets a pivot that is not invertible and Berkowitz's algorithm is used.
    for (op, flint_mode) in [
        ("mod_lu_decomposition", "fmpz_mod_mat_lu"),
        ("mod_rank", "fmpz_mod_mat_rank"),
        ("mod_determinant", "fmpz_mod_mat_det"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_natural_matrix_{op}"),
            flint_mode,
        );
    }
    // Solutions of linear systems, inverses, reduced row echelon forms, and nullspaces of
    // NaturalMatrixes, against fmpz_mod_mat_can_solve, fmpz_mod_mat_inv, fmpz_mod_mat_rref, and
    // fmpz_mod_mat_nullspace.
    for (op, flint_mode) in [
        ("mod_solve", "fmpz_mod_mat_can_solve"),
        ("mod_solve_solvable", "fmpz_mod_mat_can_solve"),
        ("mod_solve_vector", "fmpz_mod_mat_can_solve_vec"),
        ("mod_inverse", "fmpz_mod_mat_inv"),
        ("mod_reduced_row_echelon_form", "fmpz_mod_mat_rref"),
        ("mod_nullspace", "fmpz_mod_mat_nullspace"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_natural_matrix_{op}"),
            flint_mode,
        );
    }
    // The `_large_dimensions` demos enlarge the random dimensions to reach the recursive LU
    // decomposition and triangular solving; their lines are long, so they print fewer.
    for (op, flint_mode) in [
        ("mod_reduced_row_echelon_form", "fmpz_mod_mat_rref"),
        ("mod_nullspace", "fmpz_mod_mat_nullspace"),
    ] {
        check_demo_against_flint_with_limit(
            &oracle,
            "../malachite-nz",
            &format!("demo_natural_matrix_{op}_large_dimensions"),
            flint_mode,
            300,
        );
    }
    // Hadamard bounds for IntegerMatrixes, against fmpz_mat_det_bound,
    // fmpz_mat_det_bound_submatrix, and fmpz_mat_solve_bound.
    for (op, flint_mode) in [
        ("determinant_bound", "fmpz_mat_det_bound"),
        (
            "submatrix_determinant_bound",
            "fmpz_mat_det_bound_submatrix",
        ),
        ("solve_bounds", "fmpz_mat_solve_bound"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_integer_matrix_{op}"),
            flint_mode,
        );
    }
    // Fraction-free LU decompositions, determinants, and fraction-free reduced row echelon form
    // checks for IntegerMatrixes, against fmpz_mat_fflu, fmpz_mat_det_bareiss,
    // fmpz_mat_det_cofactor, and fmpz_mat_is_in_rref_with_rank. The `_low_rank` demo multiplies
    // matrices to get many of less than full rank.
    for (op, flint_mode) in [
        ("fraction_free_lu_decomposition", "fmpz_mat_fflu"),
        ("fraction_free_lu_decomposition_low_rank", "fmpz_mat_fflu"),
        ("determinant_bareiss", "fmpz_mat_det_bareiss"),
        ("determinant_cofactor", "fmpz_mat_det_cofactor"),
        (
            "is_in_reduced_row_echelon_form_with_rank",
            "fmpz_mat_is_in_rref_with_rank",
        ),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_integer_matrix_{op}"),
            flint_mode,
        );
    }
    // Solutions of linear systems with IntegerMatrixes, against fmpz_mat_solve_fflu,
    // fmpz_mat_solve_cramer, and fmpz_mat_solve_fflu_precomp. The `_low_rank` demos make many
    // systems singular.
    for (op, flint_mode) in [
        ("solve_fflu", "fmpz_mat_solve_fflu"),
        ("solve_fflu_low_rank", "fmpz_mat_solve_fflu"),
        ("solve_cramer", "fmpz_mat_solve_cramer"),
        ("solve_fflu_precomp", "fmpz_mat_solve_fflu_precomp"),
        ("solve_fflu_precomp_low_rank", "fmpz_mat_solve_fflu_precomp"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_integer_matrix_{op}"),
            flint_mode,
        );
    }
    // Solutions of linear systems with IntegerMatrixes by the public `Solve`, Dixon's p-adic
    // lifting, the multimodular algorithms, and fraction-free LU decomposition for any shape,
    // inverses, and rank certificates from LU decompositions modulo small primes, against
    // fmpz_mat_solve (falling back to fmpz_mat_can_solve), fmpz_mat_solve_dixon_den,
    // fmpz_mat_solve_multi_mod_den, fmpz_mat_can_solve_fflu, fmpz_mat_can_solve_multi_mod_den,
    // fmpz_mat_can_solve, fmpz_mat_inv, and fmpz_mat_rref_upper_certify_lu_mod_p. The `_low_rank`
    // demos make many systems singular.
    for (op, flint_mode) in [
        ("solve", "fmpz_mat_solve"),
        ("solve_low_rank", "fmpz_mat_solve"),
        ("solve_dixon_den", "fmpz_mat_solve_dixon_den"),
        ("solve_dixon_den_low_rank", "fmpz_mat_solve_dixon_den"),
        ("solve_multi_mod_den", "fmpz_mat_solve_multi_mod_den"),
        (
            "solve_multi_mod_den_low_rank",
            "fmpz_mat_solve_multi_mod_den",
        ),
        ("can_solve_fflu", "fmpz_mat_can_solve_fflu"),
        ("can_solve_fflu_low_rank", "fmpz_mat_can_solve_fflu"),
        (
            "can_solve_multi_mod_den",
            "fmpz_mat_can_solve_multi_mod_den",
        ),
        (
            "can_solve_multi_mod_den_low_rank",
            "fmpz_mat_can_solve_multi_mod_den",
        ),
        ("can_solve", "fmpz_mat_can_solve"),
        ("can_solve_low_rank", "fmpz_mat_can_solve"),
        ("inverse", "fmpz_mat_inv"),
        ("inverse_low_rank", "fmpz_mat_inv"),
        (
            "rref_upper_certify_lu_mod_p",
            "fmpz_mat_rref_upper_certify_lu_mod_p",
        ),
        (
            "rref_upper_certify_lu_mod_p_low_rank",
            "fmpz_mat_rref_upper_certify_lu_mod_p",
        ),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_integer_matrix_{op}"),
            flint_mode,
        );
    }
    // Solutions of linear systems with RationalMatrixes and inverses, against fmpq_mat_solve and
    // its fraction-free, Dixon, and multimodular forms, fmpq_mat_can_solve and its fraction-free,
    // multimodular, and Dixon forms, fmpq_mat_inv, and, for the public `Solve`, fmpq_mat_solve
    // falling back to fmpq_mat_can_solve. The `_low_rank` demos make many systems singular.
    for (op, flint_mode) in [
        ("solve_fraction_free", "fmpq_mat_solve_fraction_free"),
        ("solve_dixon", "fmpq_mat_solve_dixon"),
        ("solve_multi_mod", "fmpq_mat_solve_multi_mod"),
        ("solve_nonsingular", "fmpq_mat_solve"),
        (
            "can_solve_fraction_free",
            "fmpq_mat_can_solve_fraction_free",
        ),
        ("can_solve_multi_mod", "fmpq_mat_can_solve_multi_mod"),
        ("can_solve_dixon", "fmpq_mat_can_solve_dixon"),
        ("can_solve", "fmpq_mat_can_solve"),
        ("solve", "fmpq_mat_solve_or_can_solve"),
        ("inverse", "fmpq_mat_inv"),
    ] {
        for suffix in ["", "_low_rank"] {
            check_demo_against_flint(
                &oracle,
                "../malachite-q",
                &format!("demo_rational_matrix_{op}{suffix}"),
                flint_mode,
            );
        }
    }
    // Determinants of IntegerMatrixes and RationalMatrixes, against fmpz_mat_det,
    // fmpz_mat_det_modular (proved or not), fmpz_mat_det_modular_accelerated, fmpz_mat_det_divisor,
    // and fmpq_mat_det. The `_low_rank` demos make many matrices singular.
    for (crate_dir, demo, flint_mode) in [
        (
            "../malachite-nz",
            "integer_matrix_determinant",
            "fmpz_mat_det",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_low_rank",
            "fmpz_mat_det",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_modular",
            "fmpz_mat_det_modular",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_modular_low_rank",
            "fmpz_mat_det_modular",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_modular_unproved",
            "fmpz_mat_det_modular",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_modular_accelerated",
            "fmpz_mat_det_modular_accelerated",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_modular_accelerated_low_rank",
            "fmpz_mat_det_modular_accelerated",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_divisor",
            "fmpz_mat_det_divisor",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_divisor_low_rank",
            "fmpz_mat_det_divisor",
        ),
        (
            "../malachite-q",
            "rational_matrix_determinant",
            "fmpq_mat_det",
        ),
        (
            "../malachite-q",
            "rational_matrix_determinant_low_rank",
            "fmpq_mat_det",
        ),
    ] {
        check_demo_against_flint(&oracle, crate_dir, &format!("demo_{demo}"), flint_mode);
    }
    // Permanents of IntegerMatrixes, NaturalMatrixes, and RationalMatrixes, against
    // fmpz_mat_permanent and fmpq_mat_permanent; the demos' matrices have dimension at most 8.
    // Determinant signs against the signs of fmpz_mat_det and fmpq_mat_det, and determinants modulo
    // powers of 2 against fmpz_mod_mat_det, and permanents modulo powers of 2 and modulo any number
    // against fmpz_mat_permanent reduced modulo the modulus.
    for (crate_dir, demo, flint_mode) in [
        (
            "../malachite-nz",
            "integer_matrix_permanent",
            "fmpz_mat_permanent",
        ),
        (
            "../malachite-nz",
            "integer_matrix_permanent_dense",
            "fmpz_mat_permanent",
        ),
        (
            "../malachite-nz",
            "integer_matrix_permanent_cofactor",
            "fmpz_mat_permanent",
        ),
        (
            "../malachite-nz",
            "integer_matrix_permanent_glynn",
            "fmpz_mat_permanent",
        ),
        (
            "../malachite-nz",
            "natural_matrix_permanent",
            "fmpz_mat_permanent",
        ),
        (
            "../malachite-q",
            "rational_matrix_permanent",
            "fmpq_mat_permanent",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_sign",
            "fmpz_mat_det_sign",
        ),
        (
            "../malachite-nz",
            "integer_matrix_determinant_sign_low_rank",
            "fmpz_mat_det_sign",
        ),
        (
            "../malachite-nz",
            "natural_matrix_determinant_sign",
            "fmpz_mat_det_sign",
        ),
        (
            "../malachite-q",
            "rational_matrix_determinant_sign",
            "fmpq_mat_det_sign",
        ),
        (
            "../malachite-q",
            "rational_matrix_determinant_sign_low_rank",
            "fmpq_mat_det_sign",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_power_of_2_determinant",
            "fmpz_mod_mat_det_power_of_2",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_power_of_2_determinant",
            "fmpz_mod_mat_det_power_of_2",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_power_of_2_permanent",
            "fmpz_mat_permanent_power_of_2",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_power_of_2_permanent",
            "fmpz_mat_permanent_power_of_2",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_permanent",
            "fmpz_mat_permanent_mod",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_permanent",
            "fmpz_mat_permanent_mod",
        ),
        (
            "../malachite-nz",
            "integer_matrix_similarity_transform",
            "fmpz_mat_similarity",
        ),
        (
            "../malachite-nz",
            "integer_matrix_characteristic_polynomial",
            "fmpz_mat_charpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_characteristic_polynomial",
            "fmpz_mat_charpoly",
        ),
        (
            "../malachite-nz",
            "integer_matrix_characteristic_polynomial_bound",
            "fmpz_mat_charpoly_bound",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_column_partition",
            "fmpz_mat_col_partition",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_checked_column_partition",
            "fmpz_mat_col_partition_checked",
        ),
        (
            "../malachite-nz",
            "natural_matrix_column_partition",
            "fmpz_mat_col_partition",
        ),
        (
            "../malachite-nz",
            "natural_matrix_checked_column_partition",
            "fmpz_mat_col_partition_checked",
        ),
        (
            "../malachite-nz",
            "integer_matrix_column_partition",
            "fmpz_mat_col_partition",
        ),
        (
            "../malachite-nz",
            "integer_matrix_checked_column_partition",
            "fmpz_mat_col_partition_checked",
        ),
        ("../malachite-nz", "integer_matrix_lll_reduce", "fmpz_lll"),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_val",
            "fmpz_lll",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_assign",
            "fmpz_lll",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_low_rank",
            "fmpz_lll",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_and_transform",
            "fmpz_lll_transform",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_and_transform_val",
            "fmpz_lll_transform",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_and_transform_low_rank",
            "fmpz_lll_transform",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_original_assign",
            "fmpz_mat_lll_original",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_storjohann_assign",
            "fmpz_mat_lll_storjohann",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_storjohann_ulll_assign",
            "fmpz_lll_storjohann_ulll",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_lll_reduced",
            "fmpz_lll_is_reduced",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_lll_reduced_of_reduced",
            "fmpz_lll_is_reduced",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_lll_reduced_d",
            "fmpz_lll_is_reduced_d",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_lll_reduced_d_of_reduced",
            "fmpz_lll_is_reduced_d",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_lll_reduced_mpf",
            "fmpz_lll_is_reduced_mpfr",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_lll_reduced_mpf_of_reduced",
            "fmpz_lll_is_reduced_mpfr",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_with_removal",
            "fmpz_lll_with_removal",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_with_removal_val",
            "fmpz_lll_with_removal",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_with_removal_and_transform",
            "fmpz_lll_with_removal_transform",
        ),
        (
            "../malachite-nz",
            "integer_matrix_lll_reduce_with_removal_and_transform_val",
            "fmpz_lll_with_removal_transform",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_lll_reduced_with_removal",
            "fmpz_mat_is_reduced_with_removal",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_lll_reduced_with_removal_of_reduced",
            "fmpz_mat_is_reduced_with_removal",
        ),
        ("../malachite-nz", "integer_matrix_gram", "fmpz_mat_gram"),
        (
            "../malachite-nz",
            "integer_matrix_gram_ref",
            "fmpz_mat_gram",
        ),
        ("../malachite-nz", "natural_matrix_gram", "fmpz_mat_gram"),
        (
            "../malachite-nz",
            "natural_matrix_gram_ref",
            "fmpz_mat_gram",
        ),
        (
            "../malachite-nz",
            "integer_matrix_is_hadamard",
            "fmpz_mat_is_hadamard",
        ),
        (
            "../malachite-nz",
            "integer_matrix_solve_p_adic",
            "fmpz_mat_solve_dixon",
        ),
        (
            "../malachite-nz",
            "integer_matrix_minimal_polynomial",
            "fmpz_mat_minpoly",
        ),
        (
            "../malachite-nz",
            "integer_matrix_minimal_polynomial_ref",
            "fmpz_mat_minpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_minimal_polynomial",
            "fmpz_mat_minpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_minimal_polynomial_ref",
            "fmpz_mat_minpoly",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_minimal_polynomial",
            "fmpz_mod_mat_minpoly",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_minimal_polynomial_ref",
            "fmpz_mod_mat_minpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_minimal_polynomial",
            "fmpz_mod_mat_minpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_minimal_polynomial_ref",
            "fmpz_mod_mat_minpoly",
        ),
        (
            "../malachite-q",
            "rational_matrix_characteristic_polynomial",
            "fmpq_mat_charpoly",
        ),
        (
            "../malachite-q",
            "rational_matrix_characteristic_polynomial_ref",
            "fmpq_mat_charpoly",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_power_of_2_characteristic_polynomial",
            "fmpz_mod_mat_charpoly_power_of_2",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_power_of_2_characteristic_polynomial_ref",
            "fmpz_mod_mat_charpoly_power_of_2",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_power_of_2_characteristic_polynomial",
            "fmpz_mod_mat_charpoly_power_of_2",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_power_of_2_characteristic_polynomial_ref",
            "fmpz_mod_mat_charpoly_power_of_2",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_characteristic_polynomial",
            "fmpz_mod_mat_charpoly",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_characteristic_polynomial_ref",
            "fmpz_mod_mat_charpoly",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_characteristic_polynomial_large_dimensions",
            "fmpz_mod_mat_charpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_characteristic_polynomial",
            "fmpz_mod_mat_charpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_characteristic_polynomial_ref",
            "fmpz_mod_mat_charpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_characteristic_polynomial_large_moduli",
            "fmpz_mod_mat_charpoly",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_characteristic_polynomial_large_dimensions",
            "fmpz_mod_mat_charpoly",
        ),
        (
            "../malachite-q",
            "rational_matrix_similarity_transform",
            "fmpq_mat_similarity",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_similarity_transform_u64",
            "nmod_mat_similarity",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_similarity_transform",
            "fmpz_mod_mat_similarity",
        ),
        (
            "../malachite-base",
            "unsigned_matrix_mod_power_of_2_similarity_transform_u64",
            "fmpz_mod_mat_similarity_power_of_2",
        ),
        (
            "../malachite-nz",
            "natural_matrix_mod_power_of_2_similarity_transform",
            "fmpz_mod_mat_similarity_power_of_2",
        ),
    ] {
        check_demo_against_flint(&oracle, crate_dir, &format!("demo_{demo}"), flint_mode);
    }
    // Hadamard matrices: the demos take orders from a generator with no special_random mode.
    for (demo_name, flint_mode) in [
        ("demo_integer_matrix_hadamard", "fmpz_mat_hadamard"),
        (
            "demo_integer_matrix_is_hadamard_of_hadamard",
            "fmpz_mat_is_hadamard",
        ),
    ] {
        check_demo_against_flint_no_special(&oracle, "../malachite-nz", demo_name, flint_mode);
    }
    // Minimal polynomials of RationalMatrixes: the oracle checks each line by clearing the
    // denominators, factoring the scaled polynomial, and evaluating its factors at a matrix with
    // elements of O(n^2 b) bits, so the random modes would take tens of minutes per stage.
    for demo_name in [
        "demo_rational_matrix_minimal_polynomial",
        "demo_rational_matrix_minimal_polynomial_ref",
    ] {
        check_demo_against_flint_with_limit(
            &oracle,
            "../malachite-q",
            demo_name,
            "fmpq_mat_minpoly",
            FMPQ_MAT_MINPOLY_LIMIT,
        );
    }
    // Hermite normal forms of IntegerMatrixes, against fmpz_mat_hnf and its classical, xgcd,
    // minors, Pernet-Stein, and modular forms, fmpz_mat_hnf_transform and its minors and naive
    // forms (U is not unique for matrices with more rows than columns, and matches FLINT's because
    // the extended GCDs do), and fmpz_mat_is_in_hnf. The `_low_rank` demos make many matrices rank
    // deficient. Also the extended GCD used throughout, against fmpz_xgcd.
    for (demo, flint_mode) in [
        ("integer_matrix_hermite_normal_form", "fmpz_mat_hnf"),
        (
            "integer_matrix_hermite_normal_form_low_rank",
            "fmpz_mat_hnf",
        ),
        ("integer_matrix_hnf_classical", "fmpz_mat_hnf_classical"),
        (
            "integer_matrix_hnf_classical_low_rank",
            "fmpz_mat_hnf_classical",
        ),
        ("integer_matrix_hnf_xgcd", "fmpz_mat_hnf_xgcd"),
        ("integer_matrix_hnf_xgcd_low_rank", "fmpz_mat_hnf_xgcd"),
        ("integer_matrix_hnf_minors", "fmpz_mat_hnf_minors"),
        ("integer_matrix_hnf_modular", "fmpz_mat_hnf_modular"),
        (
            "integer_matrix_hnf_modular_eldiv",
            "fmpz_mat_hnf_modular_eldiv",
        ),
        (
            "integer_matrix_hnf_pernet_stein",
            "fmpz_mat_hnf_pernet_stein",
        ),
        (
            "integer_matrix_hnf_pernet_stein_low_rank",
            "fmpz_mat_hnf_pernet_stein",
        ),
        (
            "integer_matrix_hermite_normal_form_and_transform",
            "fmpz_mat_hnf_transform",
        ),
        (
            "integer_matrix_hermite_normal_form_and_transform_low_rank",
            "fmpz_mat_hnf_transform",
        ),
        (
            "integer_matrix_hnf_minors_transform",
            "fmpz_mat_hnf_minors_transform",
        ),
        (
            "integer_matrix_hnf_transform_naive",
            "fmpz_mat_hnf_transform_naive",
        ),
        (
            "integer_matrix_is_in_hermite_normal_form",
            "fmpz_mat_is_in_hnf",
        ),
        (
            "integer_matrix_is_in_hermite_normal_form_of_form",
            "fmpz_mat_is_in_hnf",
        ),
        ("extended_gcd_reduced_cofactor", "fmpz_xgcd"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_{demo}"),
            flint_mode,
        );
    }
    // Smith normal forms of IntegerMatrixes, against fmpz_mat_snf and its diagonal, Kannan-Bachem,
    // and Iliopoulos forms (the iterative Hermite one, static in FLINT, against fmpz_mat_snf, since
    // the form is unique), fmpz_mat_snf_transform (U and V are not unique, and match FLINT's),
    // fmpz_mat_is_in_snf, and fmpz_mat_elementary_divisors. The `_low_rank` demos make many
    // matrices rank deficient. Also Integer's extended GCD, which the transforms use, against
    // fmpz_xgcd_canonical_bezout.
    for (demo, flint_mode) in [
        ("integer_matrix_smith_normal_form", "fmpz_mat_snf"),
        ("integer_matrix_smith_normal_form_low_rank", "fmpz_mat_snf"),
        ("integer_matrix_snf_diagonal", "fmpz_mat_snf_diagonal"),
        (
            "integer_matrix_snf_iterative_hermite",
            "fmpz_mat_snf_iterative_hermite",
        ),
        (
            "integer_matrix_snf_iterative_hermite_low_rank",
            "fmpz_mat_snf_iterative_hermite",
        ),
        (
            "integer_matrix_snf_kannan_bachem",
            "fmpz_mat_snf_kannan_bachem",
        ),
        (
            "integer_matrix_snf_kannan_bachem_low_rank",
            "fmpz_mat_snf_kannan_bachem",
        ),
        ("integer_matrix_snf_iliopoulos", "fmpz_mat_snf_iliopoulos"),
        (
            "integer_matrix_smith_normal_form_and_transforms",
            "fmpz_mat_snf_transform",
        ),
        (
            "integer_matrix_smith_normal_form_and_transforms_low_rank",
            "fmpz_mat_snf_transform",
        ),
        (
            "integer_matrix_is_in_smith_normal_form",
            "fmpz_mat_is_in_snf",
        ),
        (
            "integer_matrix_is_in_smith_normal_form_of_form",
            "fmpz_mat_is_in_snf",
        ),
        (
            "integer_matrix_elementary_divisors",
            "fmpz_mat_elementary_divisors",
        ),
        (
            "integer_matrix_elementary_divisors_low_rank",
            "fmpz_mat_elementary_divisors",
        ),
        ("integer_extended_gcd", "fmpz_xgcd_canonical_bezout"),
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-nz",
            &format!("demo_{demo}"),
            flint_mode,
        );
    }
    // Rational reconstruction of RationalMatrixes, against fmpq_mat_set_fmpz_mat_mod_fmpz. The
    // `_round_trip` demo reconstructs the residues of generated rational matrices modulo a modulus
    // large enough to recover them.
    for demo in [
        "demo_rational_matrix_reconstruct",
        "demo_rational_matrix_reconstruct_round_trip",
    ] {
        check_demo_against_flint(
            &oracle,
            "../malachite-q",
            demo,
            "fmpq_mat_set_fmpz_mat_mod_fmpz",
        );
    }
}
