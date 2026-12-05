use std::path::Path;

use typy_codegen::Mode;

use super::{Request, Stage};

#[test]
fn a_request_is_in_debug_mode_with_no_home_until_given() {
    let request = Request::new(Path::new("hello.py"), Stage::Program);
    assert_eq!(
        (
            request.source(),
            request.stage(),
            request.mode(),
            request.home()
        ),
        (Path::new("hello.py"), Stage::Program, Mode::Debug, None)
    );
    let given = request
        .with_mode(Mode::Release)
        .with_home(Path::new("/opt/typy"));
    assert_eq!(
        (given.mode(), given.home()),
        (Mode::Release, Some(Path::new("/opt/typy")))
    );
}

#[test]
fn the_output_is_named_after_the_source_with_the_stage_s_suffix_in_the_current_folder() {
    let cases = [
        (Stage::Program, "hello"),
        (Stage::TypedAst, "hello.typed-ast"),
        (Stage::Tyir, "hello.tyir"),
        (Stage::LlvmIr, "hello.ll"),
        (Stage::Assembly, "hello.s"),
        (Stage::Object, "hello.o"),
    ];
    for (stage, output) in cases {
        let request = Request::new(Path::new("src/hello.py"), stage);
        assert_eq!(request.output().as_deref(), Some(Path::new(output)));
    }
}

#[test]
fn an_output_given_is_used_and_checking_has_none() {
    let request =
        Request::new(Path::new("hello.py"), Stage::LlvmIr).with_output(Path::new("out/x"));
    assert_eq!(request.output().as_deref(), Some(Path::new("out/x")));
    let check = Request::new(Path::new("hello.py"), Stage::Check).with_output(Path::new("x"));
    assert_eq!(check.output(), None);
}
