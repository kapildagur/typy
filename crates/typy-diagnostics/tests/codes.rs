//! Every code ever given keeps its meaning: the registry holds each line of `codes.txt`,
//! a code and its summary, and nothing else (DIA-09).

use typy_diagnostics::Code;

#[test]
fn every_code_ever_given_keeps_its_meaning() {
    let given: Vec<String> = include_str!("codes.txt")
        .lines()
        .map(str::to_owned)
        .collect();
    let registry: Vec<String> = Code::all()
        .map(|code| format!("{code} {}", code.summary()))
        .collect();
    assert_eq!(registry, given);
}
