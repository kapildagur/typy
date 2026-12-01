//! Private name mangling: how CPython reads a name that starts with `__` inside a class
//! (RES-03, LR 6.2.2.1), as its `_Py_Mangle` writes it.

#[cfg(test)]
mod tests;

use std::borrow::Cow;

/// Returns `name` as CPython reads it inside the class `class_name`: `_Class__name` for a
/// private name, one that starts with `__` and neither ends with `__` nor holds a dot,
/// and any other name as it is. The class name loses its leading underscores, so a class
/// named only with underscores mangles nothing.
///
/// A dot is in the name of a module a package holds, such as `__p.q` in `import __p.q`,
/// which CPython imports as it is written.
#[must_use]
pub fn mangle<'name>(class_name: &str, name: &'name str) -> Cow<'name, str> {
    if !name.starts_with("__") || name.ends_with("__") || name.contains('.') {
        return Cow::Borrowed(name);
    }
    let class_name = class_name.trim_start_matches('_');
    if class_name.is_empty() {
        return Cow::Borrowed(name);
    }
    Cow::Owned(format!("_{class_name}{name}"))
}
