use super::{entry, reused};

const INTERPRETER: &str = "3.15.2 (main) [GCC 14.2.0] /usr/local/bin/python3.15 1024 7";
const SOURCE: &str = "# requirement: EXP-02\n# expect: runs\nprint(1 + 2)\n";

#[test]
fn a_count_is_reused_for_the_same_interpreter_and_text() {
    assert_eq!(
        reused(&entry(66_202, INTERPRETER, SOURCE), INTERPRETER, SOURCE),
        Some(66_202)
    );
}

#[test]
fn a_count_is_not_reused_once_the_interpreter_or_a_byte_of_the_text_changes() {
    let kept = entry(66_202, INTERPRETER, SOURCE);
    let other = INTERPRETER.replace("1024", "1025");
    assert_eq!(reused(&kept, &other, SOURCE), None);
    assert_eq!(reused(&kept, INTERPRETER, &SOURCE.replace('2', "3")), None);
    assert_eq!(reused(&kept, INTERPRETER, &format!("{SOURCE}\n")), None);
}

#[test]
fn a_missing_or_damaged_count_is_counted_again() {
    let cases = [
        String::new(),
        "66202".to_owned(),
        format!("66202\n{INTERPRETER}"),
        format!("many\n{INTERPRETER}\n{SOURCE}"),
    ];
    for kept in cases {
        assert_eq!(reused(&kept, INTERPRETER, SOURCE), None, "{kept:?}");
    }
}
