# chrono-harness/chrono-harness-test-git 工作说明

[English](CLAUDE.md) · [本仓工具指南](.chrono-harness/USAGE.zh-CN.md) · [Chrono Harness 项目入口](https://github.com/chrono-harness/chrono-harness-main)

## 本仓开发

本仓维护 [Rust 测试使用的 Git 命令替身](crates/test-git)。日常开发和 PR 使用 `dev` 分支，正式版从 `main` 发布。选装组件、PR 查询和故障恢复见本仓工具指南。

首次检出运行 `mise trust`。开始任务时运行 `mise run harness-setup`，成功后重新阅读根指南。在本仓根目录执行 `mise exec -- ./check.sh` 检查候选。

## 基础指令

本仓在 [rules.json](.chrono-harness/rules.json) 中选择 `all`，采用[对应版本的全部中文规则](https://github.com/chrono-harness/chrono-harness-instructions/blob/8dcd13aca90e4ec070799c7b94e22cfcf90b0835/rules.json)。 默认也会采用新增规则。可用 `exclude` 排除个别规则，或用 `only` 和 `include` 选择指定规则。设为 `off` 可关闭继承。刷新失败时，安装命令报告错误并保留原有规则块。本仓说明写在 [CLAUDE.md](CLAUDE.md) 的生成块外。

[中文来源与修改说明](docs/licenses/methodology-attribution.zh-CN.md) · [English attribution](docs/licenses/methodology-attribution.md) · [Apache 许可全文](docs/licenses/trureturing-Apache-2.0.txt)

## 本仓追加指令

保持 Git 命令输出、原始诊断和 profile 追踪记录的字节与使用方约定一致。
