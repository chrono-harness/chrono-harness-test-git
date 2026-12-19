# chrono-harness-test-git 使用说明

[English](USAGE.md) · [试用替身](../README.zh-CN.md) · [对应中文规则](https://github.com/chrono-harness/chrono-harness-instructions/blob/8ca5c8c09a47aeececce1a963678d4263520e0eb/rules.json)

## 准备工作区

组件的用途、开发仓库和示例见 [Chrono Harness 用户与开发者入口](https://github.com/chrono-harness/chrono-harness-main)。

本仓提供 Rust 测试使用的 Git 命令替身。

开发分支为 `dev`。日常 PR 合入开发分支，正式版从 `main` 发布。

[模板答案](template-answers.yml)选装 `cache`, `ci`, `diagnostics`, `distribution`, `harness`, `host-bootstrap`, `host-release`, `inputs`, `instructions`, `judge-ci`, `judge-cost`, `judge-filemap`, `judge-mixed`, `judge-projects`, `registration`, `judge-routes`, `judge-workflow`, `pr`, `test-git`, `worktree`, `verus`。

首次检出运行 `mise trust` 和 `mise run harness-setup`。本仓默认安装策略为 `pinned`。固定配方读取 [.config/mise/conf.d/chrono-harness.toml](../.config/mise/conf.d/chrono-harness.toml)。模板答案 `tool_versions` 可以为每个工具选择 stable、preview 或精确标签。临时运行 `CHRONO_TOOL_CHANNEL=preview mise run harness-setup` 会为已选组织工具安装各自最新测试版，也可以把 `preview` 换成 `stable` 或精确的 `v` 标签。再次运行普通安装即可恢复本仓选择。各分支、标签和 detached HEAD 使用相同规则。

开始任务时运行 `mise run harness-setup` 刷新根指南，成功后重新阅读本仓的 `AGENTS.md` 或 `CLAUDE.md`。刷新失败时保留现有正文，恢复来源后重新运行安装。默认在 [rules.json](rules.json) 用 `all` 选中现有与新增规则，可用 `exclude` 排除个别规则，用 `only` 和 `include` 指定清单，或用 `off` 关闭继承。本仓说明写在生成块外。保持替身的 Git 输出、原始诊断和追踪字节与使用方兼容。完整规则和本仓开发步骤见根 [CLAUDE.md](../CLAUDE.md)。

用 `mise exec -- chrono-pr pr-reminders` 查看本地提醒，再运行 `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA` 查询 GitHub。

## 本仓验证

开发检查按平台选择配置。本机工具仅按实际使用的功能声明最低版本。安装时校验发行件，检查时保留源文件登记、锁文件和实际运行回执。证明步骤使用本仓安装并校验的 Verus 发行启动器。更改本机工具准入原则须经用户明确授权。参见 [冻结决定](https://github.com/chrono-harness/chrono-harness-main/issues/276)。

产品位于 [`crates/test-git`](../crates/test-git)。在仓库根目录运行 `mise exec -- ./check.sh` 执行本仓的检查。

原生检查入口用 `chrono-host-bootstrap native-scratch run PROGRAM [ARG ...]` 启动编译或测试。子程序从 `CHRONO_NATIVE_SCRATCH` 取得本次专用目录。成功且读者退出后即可回收；失败或中断的目录保留 86400 秒，仍持租约时继续保全。需要留存的诊断应在窗口内转存并核对摘要。 本仓现有的 `mise run harness-maintain-checks` 同时执行报告和编译目录的维护。

## 选择语言

要切换项目语言，在干净的工作区运行以下命令选择英文或简体中文。将生成文件和答案一起提交。

```sh
uvx --from copier==9.19.1 copier update --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --skip-answered --ask language
```

## 工作树自动维护

在主检出运行 `mise run harness-setup` 会安装[固定版本](maintenance-worker.toml)的维护程序，每两小时检查一次[本仓登记](cleanup.json)。关联工作树连续闲置六小时后，维护程序核对使用者并先保全源码。原分支保持不变。未解除保护的目录继续保留。需要恢复时按[工作树恢复说明](https://github.com/chrono-harness/chrono-harness-worktree/blob/v0.1.36/README.md#到期工作树在哪一轮进入清理)读取回执中的原提交、暂存和工作区引用。

CI 和关联检出跳过安装。`CHRONO_WORKTREE_TIMER=off mise run harness-setup` 只跳过本次安装。停用已有服务请从主检出执行 `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree`。
