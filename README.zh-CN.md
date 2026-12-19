# chrono-harness-test-git

[English](README.md) · [开发指南](.chrono-harness/USAGE.zh-CN.md) · [产品规范](spec/catalog.zh-CN.json)

在 Rust 测试中用替身模拟工作树、索引、对象和引用。每个用例使用独立的可写目录。模型和边界用例来自 [Runner 测试的固定提交](https://github.com/chrono-harness/chrono-harness-runner/tree/5c9364711a47ab45242195f11ca350e5d2b858cf/crates/runner-tests/tests)。

## 首次试用

1. 从[同一发行版](https://github.com/chrono-harness/chrono-harness-test-git/releases)下载适用平台的 `chrono-test-git`、`chrono-test-git-profile` 和 `SHA256SUMS`。按资产全名核对各文件的 SHA-256，不符时停止安装。核对后用命令名安装在工作树外。升级或回退时对相应标签重复以上步骤。
2. 在新建的临时目录中把两个命令加入测试专用 PATH，执行下面的示例。两个命令均输出 `git version fixture` 并退出 0。第二个命令还会向 `profile.trace` 追加一行 `--version`。

```sh
chrono-test-git --version
env -u CHRONO_AMBIENT_PROBE CHRONO_TEST_GIT_PROFILE=registration \
  BOUND_FACTS_VALUE=declared CHRONO_FACTS_TRACE="$PWD/profile.trace" \
  FACTS_GIT_MODE=pass chrono-test-git-profile --version
```

3. 调用方通过子进程运行 Git 时，将 `chrono-test-git` 的私有副本命名为 `git` 并放在子进程 PATH 首位。传入 Git 参数和标准输入，分别收集标准输出、标准错误和退出状态。进程内调用可向 [`run`](crates/test-git/src/lib.rs) 传入目录、字符串参数及输入字节，得到输出字节或错误字符串。

## 复现故障

保留 profile 程序原名。用 `CHRONO_TEST_GIT_PROFILE` 选择下表一行。绑定变量设为 `declared`，清除环境探针，指定私有可写的追踪路径和运行模式。

| 场景 | 绑定变量 | 环境探针 | 追踪文件 | 模式 |
| --- | --- | --- | --- | --- |
| `registration` | `BOUND_FACTS_VALUE` | `CHRONO_AMBIENT_PROBE` | `CHRONO_FACTS_TRACE` | `FACTS_GIT_MODE` |
| `event` | `BOUND_EVENT_VALUE` | `CHRONO_EVENT_AMBIENT` | `EVENT_TRACE` | `EVENT_GIT_MODE` |
| `scoped` | `BOUND_SCOPED_VALUE` | `SCOPED_AMBIENT` | `SCOPED_TRACE` | `SCOPED_GIT_MODE` |

将示例中的 `pass` 改为 `version-exit`。预期退出 19，标准输出的字节为 `61 00 62`，标准错误为 `version-failed`。按原始字节读取以保留中间的空字节。改回 `pass` 即可转交普通替身。

没有追踪记录时，依次排查可执行文件名（名为 `git` 时退出 83）、未知场景（84）、错误绑定值（81）和非空环境探针（82）。通过检查后，程序先以空格分隔参数并追加一行，再选模式。未知模式在写入后退出 84。超时和流式输出测试由调用方限制时间和输出量。替换文件的用例只使用可丢弃的程序私有副本。详见[分派逻辑](crates/test-git/src/profile.rs)和[模式条件](crates/test-git/src/profile_failure.rs)。

## 理解结果

`status` 的两列分别比较 HEAD 与索引、索引与工作树。`core.filemode=false` 忽略工作树仅有的模式变化。状态函数消费仓库模型解码的条目和配置、文件系统适配器观察到的模式和内容 OID，以及忽略规则的匹配结果。两个命令证明根检查状态与记录分隔符，原生用例核对命令输出和遍历错误顺序。

终止错误的证明根覆盖 read、version、probe 和 fetch 的适用条件，以及退出码、原始输出、错误前缀和是否读完 stdin。原生适配器执行实际 IO；runner 的登记 Git 用例直接读取子进程结果。超时、输出上限和文件替换另由相应行为用例验证。

浅克隆和浅补取共用深度遍历。命令证明根核对何时记录浅边界和继续访问物理父项、补取何时写对象或更新边界，以及单对象读取和可遍历父项的选择。原生适配器提供已解码的父项、目录和对象存在观测，执行对象读取、复制与元数据写入。原生用例读取同一仓库的原始提交头、`rev-list` 输出和 `FETCH_HEAD`。

## 本地检查产物

本仓的单元和汇总检查在各自的业务目录发布原件。判官读回本次 Verus 编译库及依赖文件后，成功的操作会释放这两份文件。检查报告的保留窗口为 24 小时，需要长期保存的报告及其引用原件须在窗口内按相对路径转存，并在检出外读回。

运行 `mise run harness-maintain-checks` 可执行一轮本仓的检查产物维护。已到期的成功报告在读取和交付义务结束后释放，后续维护轮次回收失去引用的原件。没有业务事件或显式维护时，到期的文件会继续占用磁盘。

## 参与开发

按[开发指南](.chrono-harness/USAGE.zh-CN.md)安装和检查。替身改动会选中命令匹配与独立预期的 Verus 证明和原生用例，涵盖分派、工作树状态和 registration 错误。实现 PR 同步更新[英文目录](spec/catalog.json)与[中文译本](spec/catalog.zh-CN.json)中的行为、验收条件和前置依赖。绑定使用英文验收文字计算。可在组织入口运行 `mise exec -- chrono-spec list test-git` 浏览本仓条款。[SPEC 协议](https://github.com/chrono-harness/chrono-harness-main/blob/dev/spec/graph.md)
