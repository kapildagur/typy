use super::union_of;
use typy_ir::Ty;

#[test]
fn one_type_is_itself_and_more_are_a_union_in_order() {
    assert_eq!(union_of([&Ty::Str, &Ty::Str]), Ty::Str);
    let mixed = Ty::Union(vec![Ty::Bool, Ty::Int]);
    assert_eq!(
        union_of([&mixed, &Ty::Float]),
        Ty::Union(vec![Ty::Int, Ty::Float, Ty::Bool])
    );
}
