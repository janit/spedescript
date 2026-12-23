use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PROGRAMS: &[(&str, &str, i32)] = &[
    ("test.cpp", "esimerkit/test.tulos", 0),
    ("esimerkit/aivopieru.cpp", "esimerkit/aivopieru.tulos", 0),
    ("esimerkit/alkuluvut.cpp", "esimerkit/alkuluvut.tulos", 0),
    ("esimerkit/fibonacci.cpp", "esimerkit/fibonacci.tulos", 0),
    ("esimerkit/kuulemma.cpp", "esimerkit/kuulemma.tulos", 0),
    (
        "esimerkit/uunoturhapuro.cpp",
        "esimerkit/uunoturhapuro.tulos",
        0,
    ),
    ("esimerkit/muisti.cpp", "esimerkit/muisti.tulos", 0),
    (
        "esimerkit/vikkelyyskoe.cpp",
        "esimerkit/vikkelyyskoe.tulos",
        0,
    ),
    (
        "esimerkit/kymppitonni.cpp",
        "esimerkit/kymppitonni.tulos",
        0,
    ),
    ("tests/reunat/spede.cpp", "tests/reunat/spede.tulos", 0),
    (
        "tests/reunat/eivoittoa.cpp",
        "tests/reunat/eivoittoa.tulos",
        1,
    ),
    (
        "tests/reunat/jiannosnollalla.cpp",
        "tests/reunat/jiannosnollalla.tulos",
        1,
    ),
    ("tests/reunat/kulku.cpp", "tests/reunat/kulku.tulos", 1),
    (
        "tests/reunat/laskenta.cpp",
        "tests/reunat/laskenta.tulos",
        0,
    ),
    (
        "tests/reunat/nollalla.cpp",
        "tests/reunat/nollalla.tulos",
        1,
    ),
    ("tests/reunat/syote.cpp", "tests/reunat/syote.tulos", 0),
    ("tests/reunat/tekstit.cpp", "tests/reunat/tekstit.tulos", 0),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn input_for(program: &str) -> Vec<u8> {
    let own = root().join(program).with_extension("syote");
    fs::read(own).unwrap_or_else(|_| "Härski Hartikainen\n".as_bytes().to_vec())
}

fn run_with_input(command: &mut Command, input: &[u8]) -> (Vec<u8>, i32) {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("program starts");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input)
        .expect("input is written");
    let output = child.wait_with_output().expect("program finishes");
    (output.stdout, output.status.code().unwrap_or(-1))
}

#[test]
fn the_interpreter_gives_the_recorded_output() {
    for (program, expected, code) in PROGRAMS {
        let (output, exit) = run_with_input(
            Command::new(env!("CARGO_BIN_EXE_spede")).arg(root().join(program)),
            &input_for(program),
        );
        let expected = fs::read(root().join(expected)).expect("recorded output exists");
        assert_eq!(
            String::from_utf8_lossy(&output),
            String::from_utf8_lossy(&expected),
            "{program}"
        );
        assert_eq!(exit, *code, "{program}");
    }
}

#[test]
fn the_compiler_agrees_with_the_interpreter() {
    let compiler = std::env::var("CXX").unwrap_or_else(|_| "c++".to_string());
    if Command::new(&compiler).arg("--version").output().is_err() {
        eprintln!("{compiler} puuttuu, vertailu jäi väliin");
        return;
    }
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for (program, expected, code) in PROGRAMS {
        let binary = directory.join(program.replace(['/', '.'], "_"));
        let compiled = Command::new(&compiler)
            .args(["-std=c++11", "-w", "-I"])
            .arg(root())
            .arg(root().join(program))
            .arg("-o")
            .arg(&binary)
            .status()
            .expect("compiler runs");
        assert!(compiled.success(), "{program} ei käänny");
        let (output, exit) = run_with_input(&mut Command::new(&binary), &input_for(program));
        let expected = fs::read(root().join(expected)).expect("recorded output exists");
        assert_eq!(
            String::from_utf8_lossy(&output),
            String::from_utf8_lossy(&expected),
            "{program}"
        );
        assert_eq!(exit, *code, "{program}");
    }
}
