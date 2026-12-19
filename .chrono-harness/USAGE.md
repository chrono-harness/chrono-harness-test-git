<a id="chrono-harness-test-git-使用说明"></a>
# Test Git contributor guide

[简体中文](USAGE.zh-CN.md) · [Run the fixture](../README.md) · [Project index](https://github.com/chrono-harness/chrono-harness-main)

## Set up a checkout

Work and open PRs against `dev`. Stable releases come from `main`. Run `mise trust` on first checkout and `mise run harness-setup` at the start of a task. Reread [the project guide](../CLAUDE.md) after setup. If a rule refresh fails, keep the existing text, restore access to the source and run setup again.

The [answers](template-answers.yml) select `cache`, `ci`, `diagnostics`, `distribution`, `harness`, `host-bootstrap`, `host-release`, `inputs`, `instructions`, `judge-ci`, `judge-cost`, `judge-filemap`, `judge-mixed`, `judge-projects`, `registration`, `judge-routes`, `judge-workflow`, `pr`, `test-git`, `worktree`, `verus`. This host defaults to `pinned`. The [recipe](../.config/mise/conf.d/chrono-harness.toml) lists versions and platform checksums. Set individual `tool_versions` to stable, preview or an exact tag. Run `CHRONO_TOOL_CHANNEL=preview mise run harness-setup` for a temporary preview selection. Substitute `stable` or a specific `v` tag as needed. Run normal setup to restore the saved selection. The policy applies to branches, tags and detached HEAD.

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

In the primary checkout, `mise run harness-setup` installs the [pinned worker](maintenance-worker.toml) for this clone. Every two hours it checks [registered outputs](cleanup.json) and linked worktrees. After six idle hours the worker checks for active users and preserves source changes before removal. The original branch remains unchanged. Protected directories stay in place. Use the receipt’s original commit, index and working tree references to [restore saved work](https://github.com/chrono-harness/chrono-harness-worktree/blob/v0.1.36/README.md#到期工作树在哪一轮进入清理).

CI and linked checkouts skip installation. `CHRONO_WORKTREE_TIMER=off mise run harness-setup` skips installation once. To disable a previously installed worker, run `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree` from the primary checkout.
