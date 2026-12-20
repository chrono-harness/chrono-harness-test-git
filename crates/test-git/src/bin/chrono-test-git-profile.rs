#![allow(unexpected_cfgs)]

#[cfg(verus_keep_ghost)]
#[path = "../profile_failure.rs"]
pub mod fixture;

#[cfg(not(verus_keep_ghost))]
// verus-boundary 93cbb7decd5305b2fa399208d524c3a7fdf43b20f5d2b94366cc7499cd0f0033 The process entry forwards the native IO result of chrono_test_git::profile::main.
fn main() -> std::io::Result<()> {
    chrono_test_git::profile::main()
}
