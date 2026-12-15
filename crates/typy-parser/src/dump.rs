//! A syntax tree as text, the dump `tests/oracle/cpython_ast.py` writes of CPython's
//! `ast`, so the tree of a source can be compared with CPython's line by line
//! (ADR-0027): `typy build --emit ast` writes it (CLI-04).

#[path = "generated/dump.rs"]
#[rustfmt::skip]
mod generated;

use std::fmt::Write as _;

use crate::ast;
use typy_lexer::{Number, Source, Span};

/// A value the dump writes: a node, a list, or a field's scalar.
pub(crate) trait Dump {
    /// Writes the value, whose line's start is written, and the lines under it.
    fn dump(&self, out: &mut Dumper<'_>);
}

/// The dump being written, with the source that places its nodes.
pub(crate) struct Dumper<'text> {
    source: std::marker::PhantomData<&'text str>,
    line_starts: Vec<u32>,
    indent: usize,
    out: String,
}

impl<'text> Dumper<'text> {
    /// Returns a dumper for the tree of `source`.
    pub(crate) fn new(source: &Source<'text>) -> Self {
        let text = source.text();
        let bytes = text.as_bytes();
        let mut line_starts = vec![source.start()];
        for (index, &byte) in bytes.iter().enumerate() {
            if byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n')) {
                line_starts.push(u32::try_from(index + 1).expect("a source within the limits"));
            }
        }
        Self {
            source: std::marker::PhantomData,
            line_starts,
            indent: 0,
            out: String::new(),
        }
    }

    /// Returns the dump of `tree`.
    pub(crate) fn write(mut self, tree: &impl Dump) -> String {
        tree.dump(&mut self);
        self.out
    }

    /// Returns the line, from 1, and the byte column of `offset`.
    pub(crate) fn place(&self, offset: u32) -> (usize, u32) {
        let line = self
            .line_starts
            .partition_point(|&start| start <= offset)
            .max(1);
        (line, offset - self.line_starts[line - 1])
    }

    /// Writes a node's head: its class and its place, if it has one.
    pub(crate) fn node(&mut self, name: &str, span: Option<Span>) {
        self.out.push_str(name);
        if let Some(span) = span {
            let (line, column) = self.place(span.start());
            let (end_line, end_column) = self.place(span.end());
            write!(self.out, " @{line}:{column}-{end_line}:{end_column}").expect("a String");
        }
        self.out.push('\n');
    }

    /// Writes a field of the node just written.
    pub(crate) fn field(&mut self, name: &str, value: &dyn Dump) {
        self.pad(self.indent + 1);
        self.out.push_str(name);
        self.out.push_str(": ");
        self.indent += 1;
        value.dump(self);
        self.indent -= 1;
    }

    /// Writes a scalar and ends its line.
    pub(crate) fn word(&mut self, word: &str) {
        self.out.push_str(word);
        self.out.push('\n');
    }

    fn pad(&mut self, indent: usize) {
        for _ in 0..indent {
            self.out.push_str("  ");
        }
    }

    fn list<T: Dump>(&mut self, items: &[T]) {
        if items.is_empty() {
            self.word("[]");
            return;
        }
        self.word("[");
        for item in items {
            self.pad(self.indent + 1);
            self.indent += 1;
            item.dump(self);
            self.indent -= 1;
        }
        self.pad(self.indent);
        self.word("]");
    }
}

/// Returns `code_points` quoted, each outside printable ASCII, a quote and a backslash
/// written as `\u{hex}`.
pub(crate) fn quoted(code_points: impl Iterator<Item = u32>) -> String {
    let mut text = String::from("'");
    for code_point in code_points {
        match char::from_u32(code_point) {
            Some(character @ ' '..='~') if character != '\'' && character != '\\' => {
                text.push(character);
            }
            _ => write!(text, "\\u{{{code_point:x}}}").expect("a String"),
        }
    }
    text.push('\'');
    text
}

impl<T: Dump> Dump for Vec<T> {
    fn dump(&self, out: &mut Dumper<'_>) {
        out.list(self);
    }
}

impl<T: Dump> Dump for Option<T> {
    fn dump(&self, out: &mut Dumper<'_>) {
        match self {
            Some(value) => value.dump(out),
            None => out.word("None"),
        }
    }
}

impl<T: Dump> Dump for Box<T> {
    fn dump(&self, out: &mut Dumper<'_>) {
        T::dump(self, out);
    }
}

impl Dump for String {
    fn dump(&self, out: &mut Dumper<'_>) {
        out.word(&quoted(self.chars().map(u32::from)));
    }
}

impl Dump for i32 {
    fn dump(&self, out: &mut Dumper<'_>) {
        out.word(&self.to_string());
    }
}

impl Dump for ast::ConstantValue {
    fn dump(&self, out: &mut Dumper<'_>) {
        let word = match self {
            Self::None => "None".to_owned(),
            Self::True => "True".to_owned(),
            Self::False => "False".to_owned(),
            Self::Ellipsis => "Ellipsis".to_owned(),
            Self::Number(Number::Integer(integer)) => format!("int:{integer}"),
            Self::Number(Number::Float(float)) => format!("float:{:016x}", float.to_bits()),
            Self::Number(Number::Imaginary(float)) => format!("complex:{:016x}", float.to_bits()),
            Self::Text(text) => format!("str:{}", quoted(text.code_points())),
            Self::Bytes(bytes) => bytes.iter().fold(String::from("bytes:"), |mut text, byte| {
                write!(text, "{byte:02x}").expect("a String");
                text
            }),
        };
        out.word(&word);
    }
}

/// Returns the dump of `module`, the tree of `source`.
#[must_use]
pub fn dump(module: &ast::ModModule, source: &Source<'_>) -> String {
    Dumper::new(source).write(module)
}
