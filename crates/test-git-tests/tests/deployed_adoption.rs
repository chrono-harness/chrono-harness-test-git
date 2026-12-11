//! Bind this host's deployed installer and roadmap to the reviewed Copier rendering.
#![allow(unexpected_cfgs)]

use vstd::prelude::*;

verus! {

pub fn deployed_ci_install() -> &'static str { include_str!("../../../.chrono-harness/ci/install.sh") }

pub fn deployed_files() -> (&'static str, &'static str) {
    (
        include_str!("../../../.chrono-harness/install-tools.sh"),
        include_str!("../../../.github/workflows/issue-roadmap.yml"),
    )
}

pub fn matches_render(
    installer: &String,
    roadmap_workflow: &String,
) -> (matches: bool)
    ensures matches == (installer@ == "d2e58f16ca79696585d1537524318f579f1c2dae5956514602e32c0083aa20ee"@
        && roadmap_workflow@ == "325e74ad55bf8abeb92b6be12d854b44fe687fd55b274ce11a020021dd368d96"@),
{
    *installer == "d2e58f16ca79696585d1537524318f579f1c2dae5956514602e32c0083aa20ee".to_string()
        && *roadmap_workflow == "325e74ad55bf8abeb92b6be12d854b44fe687fd55b274ce11a020021dd368d96".to_string()
}

}

#[cfg(not(verus_keep_ghost))]
fn roadmap_structure(workflow: &str) -> Option<String> {
    let prefix = "        uses: chrono-harness/chrono-harness-host-release@";
    let mut normalized = String::new();
    let mut installs = 0;
    for line in workflow.split_inclusive('\n') {
        if let Some(pin) = line.strip_prefix(prefix) {
            let commit = pin.strip_suffix('\n')?;
            if commit.len() != 40
                || !commit
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            {
                return None;
            }
            normalized.push_str(prefix);
            normalized.push_str("component-sha\n");
            installs += 1;
        } else {
            normalized.push_str(line);
        }
    }
    (installs == 2).then_some(normalized)
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn deployed_adoption_matches_the_rendered_files() {
    use sha2::{Digest, Sha256};
    let (installer, workflow) = deployed_files();
    let digest = |text: &str| {
        Sha256::digest(text.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    assert!(matches_render(
        &digest(installer),
        &digest(&roadmap_structure(workflow).expect("two fixed release-verifier installations"))
    ));
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn hosted_install_uses_verified_action_outputs_for_registered_tools() {
    let installer = deployed_ci_install();
    assert!(installer.contains("CHRONO_CI_EXECUTABLE"));
    assert!(installer.contains("CHRONO_CI_HOST_BOOTSTRAP_EXECUTABLE"));
    assert!(installer.contains("Invalid verified executable path for"));
}
