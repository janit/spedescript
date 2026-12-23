use spedescript::{parse, run_source, RunError};

const INCLUDE: &str = "#include \"spedescriptlib.hpp\"\n";

fn error_of(body: &str) -> (usize, String) {
    let error = parse(&format!("{INCLUDE}{body}")).expect_err(body);
    (error.line, error.message)
}

fn output_of(body: &str) -> (String, i32) {
    run_source(&format!("{INCLUDE}{body}"), "", Some(100_000))
        .expect(body)
        .expect(body)
}

#[test]
fn the_include_comes_first_and_only_once() {
    assert!(parse("suottaapi olla\neheheh\n").is_err());
    assert!(parse(&format!("suottaapi olla\neheheh\n{INCLUDE}")).is_err());
    assert!(parse(&format!("{INCLUDE}{INCLUDE}suottaapi olla\neheheh\n")).is_err());
    assert!(parse(&format!(
        "// eka\n\n{INCLUDE}suottaapi olla // main\neheheh\n"
    ))
    .is_ok());
    assert!(parse(&format!("#define x 1\n{INCLUDE}suottaapi olla\neheheh\n")).is_err());
}

#[test]
fn numbers_the_compiler_would_read_differently_are_refused() {
    assert_eq!(error_of("suottaapi luku olla_vuan (010)\n").0, 2);
    assert!(parse(&format!(
        "{INCLUDE}suottaapi luku olla_vuan (0)\nsuottaapi olla\neheheh"
    ))
    .is_ok());
    error_of("suottaapi luku olla_vuan (9223372036854775808)\n");
    error_of("suottaapi luku olla_vuan (-9223372036854775808)\n");
    error_of("suottaapi luku olla_vuan (2x)\n");
    error_of("suottaapi luku olla_vuan (1.5)\n");
}

#[test]
fn names_the_compiler_owns_are_refused() {
    for name in [
        "int",
        "main",
        "break",
        "std",
        "olla",
        "ynnee",
        "kuulemma",
        "_a",
        "a__b",
        "kymppitonni",
        "tupla_uuno",
        "hapy_endko",
    ] {
        error_of(&format!("suottaapi {name} olla_vuan (1)\n"));
    }
    assert!(parse(&format!(
        "{INCLUDE}suottaapi x olla_vuan (1)\nsuottaapi olla\neheheh"
    ))
    .is_ok());
    let (line, message) = error_of("suottaapi a olla_vuan (1)\nsuottaapi a olla_vuan (2)\n");
    assert_eq!(line, 3);
    assert!(message.contains("jo olemassa"));
}

#[test]
fn types_are_checked_before_anything_runs() {
    error_of("suottaapi a olla_vuan (\"teksti\")\n");
    error_of("suattaapi a olla_vuan (0)\n");
    error_of("suattaapi a olla_vuan (\"\")\nsuottaapi olla\n  a olla_vuan (1)\neheheh\n");
    error_of("suottaapi a olla_vuan (0)\nsuottaapi olla\n  a olla_vuan (kuulemma)\neheheh\n");
    error_of("suottaapi olla\n  nimittain (\"a\")\n  eheheh\neheheh\n");
    error_of("suottaapi olla\n  aina_vuan (\"a\")\n  eheheh\neheheh\n");
    error_of("suottaapi olla\n  tokasta (sama_se (1, \"1\"))\neheheh\n");
    error_of("suottaapi olla\n  tokasta (vahentee (\"a\", 1))\neheheh\n");
    error_of("suottaapi olla\n  tokasta (pituus (5))\neheheh\n");
    error_of("suottaapi olla\n  tokasta (ynnee (1))\neheheh\n");
    error_of("suottaapi olla\n  muistaakseni (\"a\") olla_vuan (1)\neheheh\n");
    error_of("suottaapi olla\n  tokasta (simo)\neheheh\n");
    error_of("suottaapi a olla_vuan (b)\nsuottaapi b olla_vuan (1)\nsuottaapi olla\neheheh\n");
}

#[test]
fn blocks_have_to_be_put_together_properly() {
    assert!(error_of("suottaapi olla\n  helvata (1)\neheheh\n")
        .1
        .contains("break"));
    error_of("suottaapi olla\n  antaa_olla\neheheh\n");
    error_of("suottaapi olla\n  nimittain (1)\n    tokasta (1)\n  eheheh\neheheh\n");
    error_of("suottaapi olla\n  nimittain (1)\n    suattaapi_olla_etta (1)\n    suattaapi_olla_etta (1)\n  eheheh\neheheh\n");
    error_of("suottaapi olla\n  nimittain (1)\n    vuan_suattaapi_olla\n    vuan_suattaapi_olla\n  eheheh\neheheh\n");
    error_of("suottaapi olla\n  aina_vuan (1)\n    suattaapi_olla_etta (1)\n  eheheh\neheheh\n");
    error_of("suottaapi olla\n  suottaapi a olla_vuan (1)\neheheh\n");
    error_of("suottaapi olla\n  aina_vuan (1)\neheheh\n");
    error_of("suottaapi olla\neheheh\neheheh\n");
    error_of("suottaapi a olla_vuan (1)\n");
    error_of("suottaapi olla\n  tokasta (\"auki)\neheheh\n");
    error_of("suottaapi olla\n  tokasta (\"\\q\")\neheheh\n");
    let deep = format!(
        "suottaapi olla\n  tokasta ({}1{})\neheheh\n",
        "ynnee (1, ".repeat(5000),
        ")".repeat(5000)
    );
    error_of(&deep);
    let nested = format!(
        "suottaapi olla\n{}{}eheheh\n",
        "aina_vuan (0)\n".repeat(5000),
        "eheheh\n".repeat(5000)
    );
    error_of(&nested);
}

#[test]
fn every_runtime_accident_is_a_voe_rahma() {
    assert_eq!(
        output_of("suottaapi olla\n  voe_rahma\n  tokasta (1)\neheheh\n"),
        ("Voe rähmä\n".to_string(), 1)
    );
    assert_eq!(
        output_of("suottaapi olla\n  tokasta (jakkaa (1, 0))\neheheh\n"),
        ("Voe rähmä\n".to_string(), 1)
    );
    assert_eq!(output_of("suottaapi olla\neheheh\n"), (String::new(), 0));
}

#[test]
fn a_program_that_never_ends_runs_out_of_steps() {
    let source = format!("{INCLUDE}suottaapi olla\n  aina_vuan (1)\n  eheheh\neheheh\n");
    assert!(matches!(
        run_source(&source, "", Some(1000)).unwrap(),
        Err(RunError::StepLimit)
    ));
}

#[test]
fn hearsay_at_the_end_of_input_is_empty() {
    let source = format!(
        "{INCLUDE}suottaapi olla\n  tokasta (ynnee (ynnee (kuulemma, \"|\"), ynnee (kuulemma, \"|\")))\neheheh\n"
    );
    assert_eq!(
        run_source(&source, "yks", None).unwrap().unwrap().0,
        "yks||"
    );
}

#[test]
fn the_same_seed_draws_the_same_lottery_numbers() {
    let source = format!(
        "{INCLUDE}suottaapi olla\n  tokasta (lottovoittaja (kymppitonni))\n  tokasta (lottovoittaja (kymppitonni))\neheheh\n"
    );
    let program = parse(&source).unwrap();
    let draw = |seed: u64| {
        let mut output = Vec::new();
        spedescript::run_seeded(&program, &mut "".as_bytes(), &mut output, None, seed).unwrap();
        output
    };
    assert_eq!(draw(1976), draw(1976));
    assert_ne!(draw(1976), draw(1977));
}

#[test]
fn a_happy_end_stops_everything_with_zero() {
    assert_eq!(
        output_of("suottaapi olla\n  tokasta (\"loppu\")\n  hapy_endko\n  voe_rahma\neheheh\n"),
        ("loppu".to_string(), 0)
    );
}
