//! The checks of unions: each union type of two members or more, apart, each of a word
//! or none, as the code generator lays a union out as a tag and one word, and each
//! `union.wrap` of a member into a union.

use super::Checker;
use crate::types::{Ty, Value};

/// Returns what is wrong with the union `ty`, or `None` for another type or a union of
/// two or more members apart, each of one word or none, as the code generator lays a
/// union out as a tag and one word.
pub(super) fn malformed(ty: &Ty) -> Option<String> {
    let Ty::Union(members) = ty else {
        return None;
    };
    if members.len() < 2 {
        return Some(format!("{ty} has fewer than two members"));
    }
    for (index, member) in members.iter().enumerate() {
        if members[..index].contains(member) {
            return Some(format!("{ty} has {member} twice"));
        }
        if matches!(member, Ty::Str | Ty::Union(_)) {
            return Some(format!(
                "{ty} has {member}, which takes more than a word; planned for 0.6"
            ));
        }
    }
    None
}

impl Checker<'_> {
    /// Checks `result = union.wrap value into ty`: `ty` a union, `result` of it, and
    /// `value` defined before and of one of its members.
    pub(super) fn wrap(&mut self, result: Value, value: Value, ty: &Ty) {
        self.typed("union.wrap", result, ty);
        let member = self.function.ty(value).clone();
        let Ty::Union(members) = ty else {
            self.report(format!("union.wrap makes {ty}, which is no union"));
            self.define(result);
            return;
        };
        if self.used(value) && !members.contains(&member) {
            self.report(format!(
                "union.wrap takes a member of {ty} for {value}, and {value} is {member}"
            ));
        }
        self.define(result);
    }
}
