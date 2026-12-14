use std::path::{Path, PathBuf};

use super::{Member, Surface, Usage};

/// Returns the surface the table `text` gives, at `int.txt`, or what is wrong with it.
fn parsed(text: &str) -> Result<Surface, Vec<String>> {
    Surface::parse(Path::new("int.txt"), text)
}

#[test]
fn a_table_gives_each_member_and_how_the_suite_uses_it() {
    let text = "# The members of int.\n\
                __add__ runs expressions/addition/inline.py\n\
                __sub__ planned print(7 - 3)\n\
                __invert__ refused TY2002 print(~True)\n";
    let surface = parsed(text).expect("a table");
    assert_eq!(surface.class, "int");
    assert_eq!(surface.path, PathBuf::from("int.txt"));
    assert_eq!(
        surface.members,
        [
            Member {
                name: "__add__".to_owned(),
                usage: Usage::Runs(PathBuf::from("expressions/addition/inline.py")),
            },
            Member {
                name: "__sub__".to_owned(),
                usage: Usage::Planned("print(7 - 3)".to_owned()),
            },
            Member {
                name: "__invert__".to_owned(),
                usage: Usage::Refused {
                    code: "TY2002".to_owned(),
                    line: "print(~True)".to_owned(),
                },
            },
        ]
    );
    assert_eq!(surface.running(), 1);
}

#[test]
fn a_row_of_another_shape_is_reported_with_its_line() {
    for row in [
        "__add__",
        "__add__ runs",
        "__add__ supported print(7 + 3)",
        "__add__ refused TY2002",
        "",
    ] {
        assert_eq!(
            parsed(&format!("__sub__ planned print(7 - 3)\n{row}\n")),
            Err(vec![format!(
                "int.txt:2: {row:?} is not MEMBER runs PROGRAM, MEMBER planned LINE or \
                 MEMBER refused CODE LINE"
            )]),
            "{row:?}"
        );
    }
}

#[test]
fn a_member_listed_twice_is_reported() {
    let text = "__sub__ planned print(7 - 3)\n__sub__ planned print(9 - 1)\n";
    assert_eq!(
        parsed(text),
        Err(vec!["int.txt:2: '__sub__' is listed twice".to_owned()])
    );
}
