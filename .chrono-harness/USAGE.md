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

## 工作树自动维护

在主检出运行 `mise run harness-setup` 会安装[固定版本](maintenance-worker.toml)的维护程序，每两小时检查一次[本仓登记](cleanup.json)。关联工作树连续闲置六小时后，维护程序核对使用者并先保全源码。原分支保持不变。未解除保护的目录继续保留。需要恢复时按[工作树恢复说明](https://github.com/chrono-harness/chrono-harness-worktree/blob/v0.1.36/README.md#到期工作树在哪一轮进入清理)读取回执中的原提交、暂存和工作区引用。

CI 和关联检出跳过安装。`CHRONO_WORKTREE_TIMER=off mise run harness-setup` 只跳过本次安装。停用已有服务请从主检出执行 `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree`。
