use std::panic::panic_any;

use typy_diagnostics::Code;
use typy_ir::{FunctionBuilder, Module, Terminator, Ty};

use super::{guarded, verified};

#[test]
fn a_panic_in_a_phase_is_an_internal_error_with_its_message() {
    let detail = "a detail";
    let cases: [(&dyn Fn() -> Vec<typy_diagnostics::Diagnostic>, &str); 3] = [
        (&|| panic!("a phase failed"), "a phase failed"),
        (
            &|| panic!("a phase failed: {detail}"),
            "a phase failed: a detail",
        ),
        (&|| panic_any(7_u8), "a panic without a message"),
    ];
    for (phases, message) in cases {
        let diagnostics = guarded(phases);
        let [internal] = diagnostics.as_slice() else {
            panic!("{diagnostics:?}")
        };
        assert_eq!(internal.code(), Code::INTERNAL);
        assert_eq!(
            internal.message(),
            format!("internal error: {message}; please report it")
        );
    }
}

#[test]
#[should_panic(expected = "TyIR's verifier refuses the module: function @__main__")]
fn a_module_the_verifier_refuses_is_an_internal_error() {
    let mut other = FunctionBuilder::new("other", Ty::None);
    let foreign = other.const_int(0_u64.into());
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    main.release(foreign);
    let mut module = Module::new();
    module.add_function(main.finish(Terminator::Return(None)));
    let _ = verified(module);
}
