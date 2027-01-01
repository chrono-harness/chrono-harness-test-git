<a id="chrono-harness-test-git-使用说明"></a>
# Test Git contributor guide

[简体中文](USAGE.zh-CN.md) · [Run the fixture](../README.md) · [Project index](https://github.com/chrono-harness/chrono-harness-main)

## Set up a checkout

Work and open PRs against `dev`. Stable releases come from `main`. Run `mise trust` on first checkout and `mise run harness-setup` at the start of a task. Reread [the project guide](../CLAUDE.md) after setup. If a rule refresh fails, keep the existing text, restore access to the source and run setup again.

Ordinary setup resolves each selected Chrono command to its latest public stable release. The [template answers](template-answers.yml) set `tool_install_channels` to `stable`. Keep the [installation request](installer/request.json) in sync with any per-command exceptions in `tool_versions`. After verification, mise reads versions and platform checksums from `.chrono-harness/state/tool-selection/versions.toml`.

Check that `chrono-test-git` and `chrono-test-git-profile` come from the same release. Each command has its own asset and checksum. Follow the [fixture example](../README.md#run-a-first-test) to check the profile trace. Only the ordinary fixture can stand in for `git` on a private test PATH. Run the profile under its own name.

Run `CHRONO_TOOL_CHANNEL=preview mise run harness-setup` for a temporary preview selection. Substitute `stable` or a specific `v` tag as needed. Run ordinary setup again to restore this repository's choices. The policy applies to branches, tags and detached HEAD.

CI installs its check tools through [fixed Actions](ci/fixed-components/action.yml) and the [base recipe](../.config/mise/conf.d/chrono-harness.toml). Dependency PRs update the Actions separately. Rust and Verus remain paired. The [native checks](ci/native-check.json) run both candidate binaries via `CHRONO_TEST_GIT_BIN` and `CHRONO_TEST_GIT_PROFILE_BIN`.

<a id="本仓验证"></a>
## Check a change

From the root run `mise exec -- ./check.sh` for the [fixture](../crates/test-git). The check selects the platform configuration. Local tool minimums cover the features actually used. Setup validates releases. Checks retain source registrations, lockfiles and execution receipts and use the verified Verus launcher. Changing local tool admission requires explicit user authorization under [decision 276](https://github.com/chrono-harness/chrono-harness-main/issues/276).

The native entry runs builds and tests through `chrono-host-bootstrap native-scratch run PROGRAM [ARG ...]`. The child reads its directory from `CHRONO_NATIVE_SCRATCH`. Successful work can be reclaimed once readers exit. Failed or interrupted directories are retained for 86400 seconds and remain protected under an active lease. Export diagnostics during that window and verify their digests. `mise run harness-maintain-checks` maintains reports and build directories.

Run `mise exec -- chrono-pr pr-reminders` for local reminders and `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA` for GitHub status.

## Select a language

In a clean checkout select English or Simplified Chinese and commit the generated files and answers together.

```sh
uvx --from copier==9.19.1 copier update --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --skip-answered --ask language
```

<a id="工作树自动维护"></a>
## Scheduled maintenance

After setup or a tool upgrade, run `mise run harness-bind-scratch` in the primary checkout. It records the absolute path of the selected Host Bootstrap after checking its platform digest. If one service already manages several repositories, use `CHRONO_WORKTREE_TIMER=off mise run harness-setup` before binding. Refresh that service's registered scope when [worktree.json](worktree.json) changes.

For a handed-off and leased worktree, the [adapter](maintain-linked.sh) checks the executable against the primary checkout's selection again and runs `native-scratch maintain 86400` in the target. Check `linked_scratch_maintenance` in the worker report for the result. A missing or stale binding leaves the scratch in place. Repeat setup and binding in the primary checkout. Preserve failed checks for at least 24 hours after the last write. This operation leaves reports and source alone.

In the primary checkout, `mise run harness-setup` installs the [pinned worker](maintenance-worker.toml) for this clone. Every two hours it checks [registered outputs](cleanup.json) and linked worktrees. After six idle hours the worker checks for active users and preserves source changes before removal. The original branch remains unchanged. Protected directories stay in place. Use the receipt’s original commit, index and working tree references to [restore saved work](https://github.com/chrono-harness/chrono-harness-worktree/blob/v0.1.36/README.md#到期工作树在哪一轮进入清理).

CI and linked checkouts skip installation. `CHRONO_WORKTREE_TIMER=off mise run harness-setup` skips installation once. To disable a previously installed worker, run `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree` from the primary checkout.
