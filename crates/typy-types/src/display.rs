//! A type written as Python writes it in an annotation, as the checker's messages and
//! the typed tree's text show it.

#[cfg(test)]
mod tests;

use crate::ids::TypeId;
use crate::signature::{Parameter, ParameterKind, Signature};
use crate::types::{Type, TypeTable};

impl TypeTable {
    /// Returns `id` written as Python writes the type: `int`, `None` for an instance of
    /// `NoneType`, `int | str`, `type[int]` for a class, `def (x: int) -> str` for a
    /// function, `Never`, and `<error>` for the type of a refused expression.
    #[must_use]
    pub fn display(&self, id: TypeId) -> String {
        match self.get(id) {
            &Type::Instance(class) => match self.class(class).name() {
                "NoneType" => "None".to_owned(),
                name => name.to_owned(),
            },
            Type::Union(members) => {
                let members: Vec<String> =
                    members.iter().map(|&member| self.display(member)).collect();
                members.join(" | ")
            }
            Type::Function(signature) => format!("def {}", self.display_signature(signature)),
            &Type::ClassObject(class) => format!("type[{}]", self.class(class).name()),
            Type::Never => "Never".to_owned(),
            Type::Error => "<error>".to_owned(),
        }
    }

    /// Returns `signature` written as Python writes a `def`'s parameters and result, with
    /// `/` after positional-only parameters, `*` before keyword-only ones when no `*args`
    /// stands there, and `= ...` for a default.
    #[must_use]
    pub fn display_signature(&self, signature: &Signature) -> String {
        let mut parts: Vec<String> = Vec::new();
        let parameters = signature.parameters();
        for (index, parameter) in parameters.iter().enumerate() {
            let kind = parameter.kind();
            let previous = index.checked_sub(1).map(|before| parameters[before].kind());
            if kind == ParameterKind::KeywordOnly
                && !matches!(
                    previous,
                    Some(ParameterKind::KeywordOnly | ParameterKind::VarPositional)
                )
            {
                parts.push("*".to_owned());
            }
            let star = if kind == ParameterKind::VarPositional {
                "*"
            } else {
                ""
            };
            let default = if parameter.has_default() {
                " = ..."
            } else {
                ""
            };
            parts.push(format!(
                "{star}{}: {}{default}",
                parameter.name(),
                self.display(parameter.ty())
            ));
            let next = parameters.get(index + 1).map(Parameter::kind);
            if kind == ParameterKind::PositionalOnly && next != Some(ParameterKind::PositionalOnly)
            {
                parts.push("/".to_owned());
            }
        }
        format!(
            "({}) -> {}",
            parts.join(", "),
            self.display(signature.returns())
        )
    }
}
