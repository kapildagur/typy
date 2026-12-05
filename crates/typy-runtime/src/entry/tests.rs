use super::{typy_finish, typy_start};
use crate::io::write;
use crate::tests::serial;

#[test]
fn a_program_starts_and_finishes_with_its_output_flushed_and_status_0() {
    let _state = serial();
    typy_start();
    write(b"done\n");
    assert_eq!(typy_finish(), 0);
}
