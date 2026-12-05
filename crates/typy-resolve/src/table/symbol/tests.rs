use super::Symbol;
use crate::table::{Flags, Scope};

/// A question a symbol answers, such as `Symbol::is_parameter`.
type Question = fn(&Symbol) -> bool;

/// Each flag with the question of a symbol that answers for it.
const QUESTIONS: [(Flags, Question); 11] = [
    (Flags::DEF_GLOBAL, Symbol::is_declared_global),
    (Flags::DEF_LOCAL, Symbol::is_assigned),
    (Flags::DEF_PARAM, Symbol::is_parameter),
    (Flags::DEF_NONLOCAL, Symbol::is_nonlocal),
    (Flags::USE, Symbol::is_referenced),
    (Flags::DEF_FREE_CLASS, Symbol::is_free_in_class),
    (Flags::DEF_IMPORT, Symbol::is_imported),
    (Flags::DEF_ANNOT, Symbol::is_annotated),
    (Flags::DEF_COMP_ITER, Symbol::is_comprehension_variable),
    (Flags::DEF_TYPE_PARAM, Symbol::is_type_parameter),
    (Flags::DEF_COMP_CELL, Symbol::is_comprehension_cell),
];

#[test]
fn a_symbol_gives_back_its_name_and_scope() {
    let symbol = Symbol::new("_C__x".to_owned(), Flags::USE, Scope::Cell);
    assert_eq!(symbol.name(), "_C__x");
    assert_eq!(symbol.scope(), Scope::Cell);
}

#[test]
fn each_question_answers_for_its_own_flag_and_no_other() {
    for (flag, _) in QUESTIONS {
        let symbol = Symbol::new("x".to_owned(), flag, Scope::Local);
        for (other, question) in QUESTIONS {
            assert_eq!(
                question(&symbol),
                other == flag,
                "{other} of a symbol with {flag}"
            );
        }
    }
}

#[test]
fn a_symbol_with_no_flag_answers_no_to_every_question() {
    let symbol = Symbol::new(".0".to_owned(), Flags::empty(), Scope::Local);
    assert!(QUESTIONS.iter().all(|(_, question)| !question(&symbol)));
}

#[test]
fn a_symbol_answers_yes_to_each_of_its_flags() {
    let symbol = Symbol::new(
        "x".to_owned(),
        Flags::DEF_LOCAL | Flags::USE | Flags::DEF_ANNOT,
        Scope::Cell,
    );
    assert!(symbol.is_assigned() && symbol.is_referenced() && symbol.is_annotated());
    assert!(!symbol.is_parameter());
}
