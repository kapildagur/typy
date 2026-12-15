use std::ffi::OsString;

use clap::{ColorChoice, CommandFactory, Parser};
use typy_driver::{Mode, Stage};

use super::{Cli, Command, Emit, colour};

#[test]
fn the_command_line_is_well_formed() {
    Cli::command().debug_assert();
}

#[test]
fn colour_is_on_only_for_two_terminals_without_no_color() {
    let empty = Some(OsString::new());
    let set = Some(OsString::from("1"));
    let cases = [
        (true, true, None, ColorChoice::Always),
        (true, true, empty, ColorChoice::Always),
        (true, true, set, ColorChoice::Never),
        (true, false, None, ColorChoice::Never),
        (false, true, None, ColorChoice::Never),
    ];
    for (output, errors, no_color, expected) in cases {
        assert_eq!(
            colour(output, errors, no_color.clone()),
            expected,
            "{output} {errors} {no_color:?}"
        );
    }
}

#[test]
fn each_mode_flag_gives_its_mode() {
    let cases = [
        (&["typy", "run", "a.py"][..], Mode::Debug),
        (&["typy", "run", "--release", "a.py"][..], Mode::Release),
        (
            &["typy", "run", "--release-small", "a.py"][..],
            Mode::ReleaseSmall,
        ),
    ];
    for (arguments, mode) in cases {
        let Command::Run(run) = Cli::try_parse_from(arguments).expect("valid").command else {
            panic!("{arguments:?}")
        };
        assert_eq!(run.mode.mode(), mode);
    }
}

#[test]
fn each_emitted_stage_is_the_driver_s() {
    let cases = [
        (Emit::Tokens, Stage::Tokens),
        (Emit::Ast, Stage::Ast),
        (Emit::TypedAst, Stage::TypedAst),
        (Emit::Tyir, Stage::Tyir),
        (Emit::LlvmIr, Stage::LlvmIr),
        (Emit::Asm, Stage::Assembly),
        (Emit::Obj, Stage::Object),
    ];
    for (emit, stage) in cases {
        assert_eq!(emit.stage(), stage);
    }
}
