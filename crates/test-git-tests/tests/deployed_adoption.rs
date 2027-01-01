//! Bind this host's installer, maintenance setup and roadmap to the reviewed Copier rendering.
#![allow(unexpected_cfgs)]

#[path = "../examples/release_observation.rs"]
mod release_observation;

use vstd::prelude::*;

mod roadmap_lock {
    use super::*;

    verus! {
    #[derive(Clone, Copy)]
    pub enum RoadmapAction { Checkout, GithubScript, HostRelease }

    pub fn roadmap_action(action: RoadmapAction, owner_id: u64, repo_id: u64) -> (accepted: bool)
        ensures accepted == match action {
            RoadmapAction::Checkout => owner_id == 44036562 && repo_id == 197814629,
            RoadmapAction::GithubScript => owner_id == 44036562 && repo_id == 205262760,
            RoadmapAction::HostRelease => owner_id == 359866493 && repo_id == 1467658410,
        },
    {
        match action {
            RoadmapAction::Checkout => owner_id == 44036562 && repo_id == 197814629,
            RoadmapAction::GithubScript => owner_id == 44036562 && repo_id == 205262760,
            RoadmapAction::HostRelease => owner_id == 359866493 && repo_id == 1467658410,
        }
    }
    }
}
use roadmap_lock::{RoadmapAction, roadmap_action};

verus! {

fn deployed_release() -> &'static str { include_str!("../../../.github/workflows/release.yml") }

pub fn deployed_ci_install() -> &'static str { include_str!("../../../.chrono-harness/ci/install.sh") }

fn deployed_maintenance_setup() -> &'static str {
    include_str!("../../../.chrono-harness/setup-maintenance.sh")
}

/// The native deployment test decodes the worker registration and hashes
/// the adapter exercised by the linked scratch command doubles.
fn linked_scratch_binding(directory: &String, program: &String, no_args: bool,
    digest: &String) -> (accepted: bool)
    ensures accepted == (directory@ == "target/native-checks"@
        && program@ == ".chrono-harness/maintain-linked.sh"@
        && no_args
        && digest@ == "a3d6dbf340f7bb1504d211e3f3fc17a429e4bcf643192a8f811ee9167faeb2ec"@),
{
    *directory == "target/native-checks".to_string()
        && *program == ".chrono-harness/maintain-linked.sh".to_string()
        && no_args
        && *digest == "a3d6dbf340f7bb1504d211e3f3fc17a429e4bcf643192a8f811ee9167faeb2ec".to_string()
}

fn linked_scratch_adapter() -> &'static str {
    include_str!("../../../.chrono-harness/maintain-linked.sh")
}

pub fn deployed_installer() -> &'static str {
    concat!(
        include_str!("../../../.chrono-harness/install-tools.sh"),
        "\0",
        include_str!("../../../.chrono-harness/installer/request.json")
    )
}
pub fn matches_installer(digest: &String) -> (accepted: bool)
    ensures accepted == (digest@ == "e5a469d1a5ae42488b26de34e1a5870ce13a10ad457ebcbd024bec2519d6707d"@),
{
    *digest == "e5a469d1a5ae42488b26de34e1a5870ce13a10ad457ebcbd024bec2519d6707d".to_string()
}

pub fn deployed_roadmap() -> (&'static str, &'static str) {
    (include_str!("../../../.github/roadmap.cjs"), include_str!("../../../.github/workflows/issue-roadmap.yml"))
}

pub fn deployed_roadmap_lock() -> &'static str {
    include_str!("../../../.github/workflows/actions.lock")
}

pub fn roadmap_matches(script: &String, workflow: &String) -> (accepted: bool)
    ensures accepted == (script@ == "42758eb3b762093ec764d7c1b83e5c3d67122eee1379e4d9838839557ac6345b"@ && workflow@ == "ca2771076956398c84cf552877c41a0ce4f634f36c197aad30ae988283b7bbc3"@),
{
    *script == "42758eb3b762093ec764d7c1b83e5c3d67122eee1379e4d9838839557ac6345b".to_string() && *workflow == "ca2771076956398c84cf552877c41a0ce4f634f36c197aad30ae988283b7bbc3".to_string()
}
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn setup_selects_both_fixture_commands_from_the_same_stable_release_source() {
    use serde_yaml_ng::Value;
    let answers: Value = serde_yaml_ng::from_str(include_str!(
        "../../../.chrono-harness/template-answers.yml"
    ))
    .unwrap();
    let (_, request) = deployed_installer().split_once('\0').unwrap();
    let request: Value = serde_yaml_ng::from_str(request).unwrap();
    assert_eq!(answers["tool_install_channels"], "stable");
    assert!(answers["tool_versions"].as_mapping().unwrap().is_empty());
    assert_eq!(request["selection"], "receipt");
    assert_eq!(request["bind_registered"], false);
    let tools = request["tools"].as_sequence().unwrap();
    assert_eq!(tools.len(), 21);
    assert!(tools.iter().all(|tool| tool["selector"] == "stable"));

    let native: Value = serde_yaml_ng::from_str(include_str!(
        "../../../.chrono-harness/ci/native-check.json"
    ))
    .unwrap();
    for (variable, command) in [
        ("CHRONO_TEST_GIT_BIN", "chrono-test-git"),
        ("CHRONO_TEST_GIT_PROFILE_BIN", "chrono-test-git-profile"),
    ] {
        assert_eq!(native["consumers"]["exports"][variable], command);
        let mut matches = tools.iter().filter(|tool| tool["command"] == command);
        let tool = matches
            .next()
            .unwrap_or_else(|| panic!("missing {command}"));
        assert!(matches.next().is_none(), "duplicate {command}");
        assert_eq!(tool["repository"], "chrono-harness/chrono-harness-test-git");
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn hosted_install_uses_verified_action_outputs_for_registered_tools() {
    assert!(
        deployed_ci_install().contains(r#"ci-install-component-v1 "$directory/component.json""#)
    );
    let request: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(include_str!("../../../.chrono-harness/ci/component.json"))
            .unwrap();
    let tools = request["tools"].as_sequence().unwrap();
    for binding in [
        "chrono-ci=CHRONO_CI_EXECUTABLE",
        "chrono-host-bootstrap=CHRONO_CI_HOST_BOOTSTRAP_EXECUTABLE",
    ] {
        assert!(
            tools.iter().any(|entry| entry.as_str() == Some(binding)),
            "{binding}"
        );
    }
    assert!(request["lines"]["invalid_path"].as_u64().unwrap() > 0);
}

#[cfg(not(verus_keep_ghost))]
mod roadmap_tests {
    use super::*;
    use serde_yaml_ng::Value;

    fn roadmap_digest(source: &str) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(source.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    #[test]
    fn worker_selects_the_exercised_linked_scratch_adapter() {
        let config: Value =
            serde_yaml_ng::from_str(include_str!("../../../.chrono-harness/worktree.json"))
                .unwrap();
        let op = &config["linked_scratch_maintenance"];
        let directory = op["directory"].as_str().unwrap().to_owned();
        let program = op["program"].as_str().unwrap().to_owned();
        let no_args = op["args"].as_sequence().unwrap().is_empty();
        let digest = roadmap_digest(linked_scratch_adapter());
        let empty = String::new();
        for (root, target, args_empty, hash, expected) in [
            (&directory, &program, no_args, &digest, true),
            (&program, &program, no_args, &digest, false),
            (&directory, &directory, no_args, &digest, false),
            (&directory, &program, false, &digest, false),
            (&directory, &program, no_args, &empty, false),
        ] {
            assert_eq!(
                linked_scratch_binding(root, target, args_empty, hash),
                expected
            );
        }
    }

    fn commit_oid(sha: &str) -> bool {
        sha.len() == 40
            && sha
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && !sha.bytes().all(|b| b == b'0')
    }

    #[test]
    fn source_and_publish_use_the_same_release_verifier() {
        let workflow: Value = serde_yaml_ng::from_str(deployed_release()).unwrap();
        let revision = |job: &str| {
            let mut pins = workflow["jobs"][job]["steps"]
                .as_sequence()
                .unwrap()
                .iter()
                .filter_map(|step| {
                    step["uses"]
                        .as_str()?
                        .strip_prefix("chrono-harness/chrono-harness-host-release@")
                });
            let pin = pins.next().expect("missing release verifier");
            assert!(pins.next().is_none());
            assert!(commit_oid(pin), "invalid {job} verifier revision {pin}");
            pin
        };
        assert_eq!(revision("source"), revision("publish"));
    }

    fn pinned_release_verifier(workflow: &str) -> Option<String> {
        let prefix = "        uses: chrono-harness/chrono-harness-host-release@";
        let mut used = None;
        let mut projected = String::with_capacity(workflow.len());
        for line in workflow.split_inclusive('\n') {
            let Some(reference) = line.strip_prefix(prefix) else {
                projected.push_str(line);
                continue;
            };
            let sha = reference.strip_suffix('\n')?;
            if !commit_oid(sha) || used.is_some_and(|other| other != sha) {
                return None;
            }
            used = Some(sha);
            projected.push_str(prefix);
            projected.push_str("PINNED\n");
        }
        used.map(|_| projected)
    }

    #[test]
    fn release_verifier_requires_one_pinned_revision() {
        let (_, workflow) = deployed_roadmap();
        let prefix = "        uses: chrono-harness/chrono-harness-host-release@";
        let original = workflow
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .unwrap();
        let alternative = if original.starts_with('a') {
            "b".repeat(40)
        } else {
            "a".repeat(40)
        };
        let fixed = workflow.replace(original, &"c".repeat(40));
        let all = workflow.replace(original, &alternative);
        assert_eq!(
            pinned_release_verifier(&fixed),
            pinned_release_verifier(&all)
        );
        let one = fixed.replacen(&"c".repeat(40), &alternative, 1);
        assert!(pinned_release_verifier(&one).is_none());
        assert!(pinned_release_verifier(&workflow.replace(original, "stable")).is_none());
    }

    fn locked_roadmap_reference<'a>(
        lock: &'a Value,
        workflow: &'a [Value],
        action: RoadmapAction,
    ) -> Option<(&'a str, &'a str)> {
        let repository = match action {
            RoadmapAction::Checkout => "actions/checkout",
            RoadmapAction::GithubScript => "actions/github-script",
            RoadmapAction::HostRelease => "chrono-harness/chrono-harness-host-release",
        };
        let mut matched = None;
        for item in workflow {
            let name = item.as_str()?;
            let (source, reference) = name.split_once('@')?;
            if !source.eq_ignore_ascii_case(repository) {
                continue;
            }
            if source != repository || matched.is_some() {
                return None;
            }
            let entry = lock["dependencies"].get(name)?;
            let sha = entry["commit"].as_str()?.strip_prefix("sha1-")?;
            if reference.is_empty()
                || !reference
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
                || (if commit_oid(reference) {
                    reference != sha
                } else {
                    entry["ref"].as_str() != Some(reference)
                })
                || entry
                    .get("hostname")
                    .is_some_and(|v| v.as_str() != Some("github.com"))
                || !commit_oid(sha)
                || !roadmap_action(
                    action,
                    entry["owner_id"].as_u64()?,
                    entry["repo_id"].as_u64()?,
                )
            {
                return None;
            }
            matched = Some((name, sha));
        }
        matched
    }

    fn roadmap_structure(workflow: &str, lock: &str) -> Option<String> {
        let lock: Value = serde_yaml_ng::from_str(lock).ok()?;
        if lock["version"].as_str()? != "v0.0.3" {
            return None;
        }
        let mapping = lock["workflows"][".github/workflows/issue-roadmap.yml"].as_sequence()?;
        let (checkout, _) = locked_roadmap_reference(&lock, mapping, RoadmapAction::Checkout)?;
        let (github_script, _) =
            locked_roadmap_reference(&lock, mapping, RoadmapAction::GithubScript)?;
        let (release, sha) = locked_roadmap_reference(&lock, mapping, RoadmapAction::HostRelease)?;
        let mut projected = String::with_capacity(workflow.len());
        for line in workflow.split_inclusive('\n') {
            if let Some(value) = line.strip_prefix("      - uses: ") {
                let repository = match value.strip_suffix('\n')? {
                    v if v == checkout => "actions/checkout",
                    v if v == github_script => "actions/github-script",
                    _ => return None,
                };
                projected.push_str("      - uses: ");
                projected.push_str(repository);
                projected.push_str("@LOCKED\n");
            } else if let Some(value) = line.strip_prefix("        uses: ") {
                if value.strip_suffix('\n')? != release {
                    return None;
                }
                projected.push_str("        uses: chrono-harness/chrono-harness-host-release@");
                projected.push_str(sha);
                projected.push('\n');
            } else {
                projected.push_str(line);
            }
        }
        pinned_release_verifier(&projected)
    }

    #[test]
    fn locked_roadmap_rejects_changes_to_its_deployment_contract() {
        let (script, workflow) = deployed_roadmap();
        let script_hash = roadmap_digest(script);
        let lock = deployed_roadmap_lock();
        let accepted = |candidate: &str, lock: &str| {
            roadmap_structure(candidate, lock)
                .is_some_and(|structure| roadmap_matches(&script_hash, &roadmap_digest(&structure)))
        };
        for (expected, changed) in [
            ("actions/checkout@", "other/checkout@"),
            ("contents: read", "contents: write"),
            ("    steps:\n", "    steps:\n      - run: echo extra\n"),
            ("releaseIssue(github, context)", "other(github, context)"),
        ] {
            let edit = workflow.replacen(expected, changed, 1);
            assert_ne!(edit, workflow);
            assert!(!accepted(&edit, lock));
        }
        for expected in [
            ".github/workflows/issue-roadmap.yml",
            "197814629",
            "205262760",
            "1467658410",
        ] {
            let edit = lock.replace(expected, "absent");
            assert_ne!(edit, lock);
            assert!(!accepted(workflow, &edit));
        }
        assert!(!accepted(workflow, ""));
    }

    #[test]
    fn deployed_adoption_matches_the_rendered_files() {
        assert!(matches_installer(&roadmap_digest(deployed_installer())));
        assert_eq!(
            roadmap_digest(deployed_maintenance_setup()),
            "9f9266980667e120b253d2a2c1328ea5d6344d5c654d3d071902adb49255141d",
            "setup-maintenance.sh differs from the selected template"
        );
        let (script, workflow) = deployed_roadmap();
        let script_hash = roadmap_digest(script);
        let structure = roadmap_structure(workflow, deployed_roadmap_lock())
            .expect("the roadmap action references must belong to their GitHub workflow lock");
        let workflow_hash = roadmap_digest(&structure);
        assert!(
            roadmap_matches(&script_hash, &workflow_hash),
            "roadmap.cjs or issue-roadmap.yml differs from the selected template"
        );
        assert!(!roadmap_matches(&String::new(), &workflow_hash));
        assert!(!roadmap_matches(&script_hash, &String::new()));
    }
}
