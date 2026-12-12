//! Exercise both release tools and the registration profile's actual argument trace.
#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
/// Bash command substitution removes trailing linefeeds, preserving all other bytes.
fn matches_output(raw:&[u8], expected:&[u8])->(ok:bool)
    ensures ok == (raw.len() >= expected.len()
        && (forall |i:int| 0 <= i < expected.len() ==> raw@[i] == expected@[i])
        && (forall |i:int| expected.len() <= i < raw.len() ==> raw@[i] == 10)),
{
    if raw.len() < expected.len() {return false;}
    let mut i=0;
    while i < expected.len()
        invariant expected.len() <= raw.len(),i<=expected.len(),forall |j:int| 0 <= j < i ==> raw@[j] == expected@[j],
        decreases expected.len()-i,
    {
        if raw[i]!=expected[i] {return false;}
        i+=1;
    }
    while i < raw.len()
        invariant expected.len() <= i <= raw.len(),forall |j:int| expected.len() <= j < i ==> raw@[j] == 10,
        decreases raw.len()-i,
    {
        if raw[i]!=10 {return false;}
        i+=1;
    }
    true
}
}

#[cfg(not(verus_keep_ghost))]
mod native {
    use super::matches_output;
    use std::{
        env, fs,
        path::{Path, PathBuf},
        process::{Command, Stdio},
    };
    type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
    const TOOLS: [&str; 2] = ["chrono-test-git", "chrono-test-git-profile"];

    fn exercise(
        target: &Path,
        temp: &Path,
        platform: &str,
        run: &mut impl FnMut(&mut Command) -> Result<Vec<u8>>,
    ) -> Result<()> {
        let trace = temp.join("profile.trace");
        for tool in TOOLS {
            let mut cmd = Command::new(target.join(tool));
            if tool == "chrono-test-git-profile" {
                cmd.env_remove("CHRONO_AMBIENT_PROBE")
                    .env("BOUND_FACTS_VALUE", "declared")
                    .env("CHRONO_TEST_GIT_PROFILE", "registration")
                    .env("CHRONO_FACTS_TRACE", &trace)
                    .env("FACTS_GIT_MODE", "pass");
            }
            let stdout = run(cmd.arg("--version"))?;
            if !matches_output(&stdout, b"git version fixture") {
                return Err(format!("unexpected {tool} version").into());
            }
        }
        if !matches_output(&fs::read(trace)?, b"--version") {
            return Err("unexpected profile trace".into());
        }
        let dist = temp.join("dist");
        fs::create_dir(&dist)?;
        for tool in TOOLS {
            fs::copy(target.join(tool), dist.join(format!("{tool}-{platform}")))?;
        }
        Ok(())
    }

    pub fn build() -> Result<()> {
        if !env::args().skip(1).eq(["--build"]) {
            return Err("expected --build".into());
        }
        let temp = PathBuf::from(env::var("RUNNER_TEMP")?);
        let target = PathBuf::from(env::var("CARGO_TARGET_DIR")?).join("release");
        exercise(&target, &temp, &env::var("PLATFORM")?, &mut |cmd| {
            Ok(cmd.stderr(Stdio::inherit()).output()?.stdout)
        })
    }

    #[test]
    fn both_tools_and_the_profile_trace_are_required() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let target = temp.path().join("release");
        fs::create_dir(&target)?;
        for tool in TOOLS {
            fs::write(target.join(tool), tool)?;
        }
        let trace = temp.path().join("profile.trace");
        for failure in [1, 2, 3, 0] {
            let mut calls = 0;
            let result = exercise(&target, temp.path(), "sample", &mut |cmd| {
                calls += 1;
                assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["--version"]);
                if calls == 1 {
                    assert_eq!(cmd.get_program(), target.join("chrono-test-git"));
                    assert!(cmd.get_envs().next().is_none());
                } else {
                    assert_eq!(cmd.get_program(), target.join("chrono-test-git-profile"));
                    let env = cmd
                        .get_envs()
                        .map(|(k, v)| (k.to_str().unwrap(), v.map(|s| s.to_str().unwrap())))
                        .collect::<Vec<_>>();
                    assert_eq!(
                        env,
                        [
                            ("BOUND_FACTS_VALUE", Some("declared")),
                            ("CHRONO_AMBIENT_PROBE", None),
                            ("CHRONO_FACTS_TRACE", trace.to_str()),
                            ("CHRONO_TEST_GIT_PROFILE", Some("registration")),
                            ("FACTS_GIT_MODE", Some("pass")),
                        ]
                    );
                    fs::write(
                        &trace,
                        if failure == 3 {
                            "--version\nother\n"
                        } else {
                            "--version\n\n"
                        },
                    )?;
                }
                Ok(if calls == failure {
                    b"git version fixture \n".to_vec()
                } else {
                    b"git version fixture\n\n".to_vec()
                })
            });
            assert_eq!(calls, if failure == 1 { 1 } else { 2 });
            assert_eq!(result.is_ok(), failure == 0);
            assert_eq!(temp.path().join("dist").exists(), failure == 0);
        }
        for tool in TOOLS {
            assert_eq!(
                fs::read(temp.path().join(format!("dist/{tool}-sample")))?,
                tool.as_bytes()
            );
        }
        assert!(!matches_output(b"--version\r\n", b"--version"));
        assert!(matches_output(b"--version", b"--version"));
        Ok(())
    }
}

#[cfg(not(verus_keep_ghost))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    native::build()
}
