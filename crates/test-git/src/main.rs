#![allow(unexpected_cfgs)]

#[cfg(verus_keep_ghost)]
#[path = "lib.rs"]
pub mod fixture;

#[cfg(not(verus_keep_ghost))]
// verus-boundary a7da64291a4f9d9926c37c59c449ce1e101cac6248aa347b4ff3370cf95b864a The process entry delegates directly to chrono_test_git::main.
fn main() {
    chrono_test_git::main();
}
