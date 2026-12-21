use vstd::prelude::*;

verus! {
pub struct Bindings {
    pub bound: &'static str,
    pub ambient: &'static str,
    pub trace: &'static str,
    pub mode: &'static str,
    pub registration: bool,
}

pub open spec fn uses_bindings(b: Bindings, bound: Seq<char>, ambient: Seq<char>,
                               trace: Seq<char>, mode: Seq<char>, registration: bool) -> bool {
    b.bound@ == bound && b.ambient@ == ambient && b.trace@ == trace
        && b.mode@ == mode && b.registration == registration
}

pub fn profile_bindings(as_git: bool, name: &str) -> (choice: Result<Bindings, i32>)
    ensures
        choice.is_ok() == (!as_git && (name@ == "event"@ || name@ == "scoped"@ || name@ == "registration"@)),
        match choice {
            Err(code) => code == if as_git { 83i32 } else { 84i32 },
            Ok(b) => if name@ == "event"@ {
                uses_bindings(b, "BOUND_EVENT_VALUE"@, "CHRONO_EVENT_AMBIENT"@, "EVENT_TRACE"@, "EVENT_GIT_MODE"@, false)
            } else if name@ == "scoped"@ {
                uses_bindings(b, "BOUND_SCOPED_VALUE"@, "SCOPED_AMBIENT"@, "SCOPED_TRACE"@, "SCOPED_GIT_MODE"@, false)
            } else if name@ == "registration"@ {
                uses_bindings(b, "BOUND_FACTS_VALUE"@, "CHRONO_AMBIENT_PROBE"@, "CHRONO_FACTS_TRACE"@, "FACTS_GIT_MODE"@, true)
            } else { false },
        },
{
    if as_git {
        Err(83)
    } else if name == "event" {
        Ok(Bindings { bound: "BOUND_EVENT_VALUE", ambient: "CHRONO_EVENT_AMBIENT", trace: "EVENT_TRACE", mode: "EVENT_GIT_MODE", registration: false })
    } else if name == "scoped" {
        Ok(Bindings { bound: "BOUND_SCOPED_VALUE", ambient: "SCOPED_AMBIENT", trace: "SCOPED_TRACE", mode: "SCOPED_GIT_MODE", registration: false })
    } else if name == "registration" {
        Ok(Bindings { bound: "BOUND_FACTS_VALUE", ambient: "CHRONO_AMBIENT_PROBE", trace: "CHRONO_FACTS_TRACE", mode: "FACTS_GIT_MODE", registration: true })
    } else {
        Err(84)
    }
}

/// Admission precedes trace creation in each registered Git profile.
pub fn environment_exit(bound: &str, ambient_bytes: usize) -> (exit: Option<i32>)
    ensures exit == if bound@ != "declared"@ { Some(81i32) }
                    else if ambient_bytes != 0 { Some(82i32) }
                    else { None },
{
    if bound != "declared" {
        Some(81)
    } else if ambient_bytes > 0 {
        Some(82)
    } else {
        None
    }
}
}

#[cfg(not(verus_keep_ghost))]
use std::{
    env,
    ffi::OsStr,
    fs::OpenOptions,
    io::{self, BufRead, Write},
    os::unix::ffi::OsStrExt,
    path::Path,
    process::{self},
};

#[cfg(not(verus_keep_ghost))]
// verus-boundary a82777b34b0b0f7670d663494a1fd32a264bedd678ed5975b19e2054c1b9e4de Write the diagnostic to native stderr and terminate with the selected exit code.
fn failure(bytes: &[u8], code: i32) -> ! {
    io::stderr().write_all(bytes).unwrap();
    process::exit(code);
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary 4540bcd04f686dff4218dec721613aaceed228f07352203a679c68afa918ba6f Supply OS arguments and environment to profile_bindings and environment_exit, perform trace and response IO, and provide output and replacement to finish_drift.
pub fn main() -> io::Result<()> {
    let mut arguments = env::args_os();
    let program = arguments.next().unwrap();
    let as_git = Path::new(&program).file_name() == Some(OsStr::new("git"));
    let requested = env::var("CHRONO_TEST_GIT_PROFILE").unwrap_or_default();
    let bindings = match profile_bindings(as_git, &requested) {
        Ok(bindings) => bindings,
        Err(83) => failure(b"ambient-git\n", 83),
        Err(code) => failure(b"unknown registered Git fixture profile\n", code),
    };
    let bound_value = env::var(bindings.bound).unwrap_or_default();
    let ambient_bytes = env::var_os(bindings.ambient).map_or(0, |value| value.as_bytes().len());
    if let Some(code) = environment_exit(&bound_value, ambient_bytes) {
        process::exit(code);
    }
    let arguments: Vec<_> = arguments.collect();
    let mut trace = OpenOptions::new()
        .create(true)
        .append(true)
        .open(env::var_os(bindings.trace).expect("registered trace path"))?;
    for (index, argument) in arguments.iter().enumerate() {
        if index != 0 {
            trace.write_all(b" ")?;
        }
        trace.write_all(argument.as_bytes())?;
    }
    trace.write_all(b"\n")?;
    drop(trace);

    let mode = env::var(bindings.mode).expect("registered Git fixture mode");
    use crate::profile_failure::{
        Action, Response, observe_arguments, probe_oid, probe_suffix, response,
    };
    let raw: Vec<_> = arguments.iter().map(|arg| arg.as_bytes()).collect();
    let flags = observe_arguments(&raw);
    let action = match response(&mode, bindings.registration, flags) {
        Response::Continue(action) => action,
        Response::Stop(result) => {
            if result.drain_stdin {
                io::copy(&mut io::stdin(), &mut io::sink())?;
            }
            if !result.stdout.is_empty() {
                io::stdout().write_all(result.stdout.as_bytes())?;
                io::stdout().flush()?;
            }
            let mut stderr = io::stderr().lock();
            if let Some(byte) = result.stderr_prefix {
                stderr.write_all(&[byte])?;
            }
            stderr.write_all(result.stderr.as_bytes())?;
            process::exit(result.code);
        }
    };
    match action {
        Action::Delegate => {}
        Action::VersionTimeout { prefix, seconds } => {
            if prefix {
                io::stdout().write_all(b"before-timeout")?;
                io::stdout().flush()?;
            }
            std::thread::sleep(std::time::Duration::from_secs(seconds));
            return Ok(());
        }
        Action::ReadTimeout => {
            io::stdout().write_all(b"before-timeout")?;
            io::stdout().flush()?;
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
        Action::BoundedOutput => {
            for _ in 0..400 {
                io::stdout().write_all(b"0123456789012345678901234567890123456789")?;
            }
            io::stdout().flush()?;
        }
        Action::ContinuousOutput => loop {
            io::stdout().write_all(b"0123456789abcdef")?;
        },
        Action::ReadDrift => {
            let output = crate::run(
                env::current_dir()?,
                &arguments
                    .iter()
                    .map(|a| a.to_str().unwrap().to_owned())
                    .collect::<Vec<_>>(),
                &[],
            );
            let rejected = crate::profile_failure::finish_drift(
                output,
                |bytes| io::stdout().write_all(&bytes),
                || {
                    // Replace this test's private copied image after Git exits.
                    // Reuse the transport fixture's permission-preserving rename
                    // method on platforms that forbid writing an executing image.
                    let executable = env::current_exe()?;
                    let mut bytes = std::fs::read(&executable)?;
                    bytes.extend_from_slice(b"\n# persistent drift\n");
                    let replacement = executable.with_extension("replacement");
                    std::fs::write(&replacement, bytes)?;
                    std::fs::set_permissions(
                        &replacement,
                        std::fs::metadata(&executable)?.permissions(),
                    )?;
                    std::fs::rename(replacement, executable)?;
                    Ok(())
                },
            )?;
            if let Some((error, code)) = rejected {
                failure(error.as_bytes(), code);
            }
            return Ok(());
        }
        Action::MalformedProbe => {
            io::copy(&mut io::stdin(), &mut io::sink())?;
            io::stdout().write_all(b"not-the-request missing\n")?;
            return Ok(());
        }
        Action::ProbeReply { extra } => {
            let mut oid = Vec::new();
            io::stdin().lock().read_until(b'\n', &mut oid)?;
            io::stdout().write_all(probe_oid(&oid))?;
            io::stdout().write_all(probe_suffix(extra).as_bytes())?;
            return Ok(());
        }
        Action::Unknown => failure(b"unknown registered Git fixture mode\n", 84),
    }
    crate::main();
    Ok(())
}
