use std::fs;
use std::path::{Path, PathBuf};

use super::{Expect, Program, discover};

/// Returns the program of `text` at `p.py`, or what is wrong with it.
fn parsed(text: &str) -> Result<Program, String> {
    Program::parse(Path::new("p.py"), text)
}

#[test]
fn the_first_lines_give_the_requirements_and_what_is_expected() {
    let runs = parsed(
        "# requirement: EXP-01, EXP-02\n# requirement: DAT-01\n# expect: runs\nprint(1)\n# expect: refused TY2004\n",
    );
    assert_eq!(
        runs,
        Ok(Program {
            path: PathBuf::from("p.py"),
            requirements: vec![
                "EXP-01".to_owned(),
                "EXP-02".to_owned(),
                "DAT-01".to_owned()
            ],
            expect: Expect::Runs,
        })
    );
    let refused = parsed("# requirement: TYP-12\n# expect: refused TY2004\n").expect("valid");
    assert_eq!(refused.expect, Expect::Refused("TY2004".to_owned()));
    assert_eq!(refused.figures_path(), Path::new("p.figures"));
}

#[test]
fn first_lines_that_are_wrong_or_missing_are_reported() {
    let cases = [
        (
            "# requirement EXP-01\n",
            "p.py: \"requirement EXP-01\" is not KEY: VALUE",
        ),
        (
            "# expect: crashes\n",
            "p.py: \"expect: crashes\" is not a known line",
        ),
        (
            "# expect: runs\n",
            "p.py: the first lines give no requirement or no expect",
        ),
        (
            "# requirement: EXP-01\nprint(1)\n",
            "p.py: the first lines give no requirement or no expect",
        ),
    ];
    for (text, problem) in cases {
        assert_eq!(parsed(text), Err(problem.to_owned()), "{text:?}");
    }
}

#[test]
fn every_python_file_under_the_root_is_found_in_order() {
    let folder = tempfile::tempdir().expect("a folder");
    let nested = folder.path().join("values/int");
    fs::create_dir_all(&nested).expect("folders");
    for path in [
        nested.join("b.py"),
        nested.join("a.py"),
        folder.path().join("z.py"),
        nested.join("a.figures"),
    ] {
        fs::write(path, "").expect("a file");
    }
    let found: Vec<PathBuf> = discover(folder.path())
        .into_iter()
        .map(|path| {
            path.strip_prefix(folder.path())
                .expect("under the root")
                .to_path_buf()
        })
        .collect();
    assert_eq!(
        found,
        ["values/int/a.py", "values/int/b.py", "z.py"].map(PathBuf::from)
    );
}
