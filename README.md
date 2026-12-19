# chrono-harness-test-git

[简体中文](README.zh-CN.md) · [Contributor guide](.chrono-harness/USAGE.md) · [Product contract](spec/catalog.json)

Use this Git test double to run Rust tests against an isolated model of the working tree, index, objects and refs. Each case needs its own writable directory. The model and boundary cases come from [Runner’s tests](https://github.com/chrono-harness/chrono-harness-runner/tree/5c9364711a47ab45242195f11ca350e5d2b858cf/crates/runner-tests/tests).

## Run a first test

1. Download `chrono-test-git`, `chrono-test-git-profile` for your platform and `SHA256SUMS` from [one release](https://github.com/chrono-harness/chrono-harness-test-git/releases). Compare each downloaded file’s SHA-256 with the entry for its exact asset name. Stop on mismatch. Install the verified programs under their command names outside the working tree. Upgrade or roll back by repeating this procedure with another tag.
2. In a new temporary directory with those commands on your test PATH, run the example below. Both commands print `git version fixture` and exit 0. The second appends `--version` and a newline to `profile.trace`.

```sh
chrono-test-git --version
env -u CHRONO_AMBIENT_PROBE CHRONO_TEST_GIT_PROFILE=registration \
  BOUND_FACTS_VALUE=declared CHRONO_FACTS_TRACE="$PWD/profile.trace" \
  FACTS_GIT_MODE=pass chrono-test-git-profile --version
```

3. For a caller that launches Git, put a private copy of `chrono-test-git` named `git` first on the child’s PATH. Supply Git arguments and stdin and capture stdout, stderr and status separately. For an in-process test, pass the directory, string arguments and input bytes to [`run`](crates/test-git/src/lib.rs). It returns output bytes or an error string.

## Reproduce a failure

Use the profile executable under its own name. Set `CHRONO_TEST_GIT_PROFILE` to a row below. Set the bound variable to `declared`, unset the ambient variable, and provide a private writable trace path and a mode.

| Profile | Bound | Ambient | Trace | Mode |
| --- | --- | --- | --- | --- |
| `registration` | `BOUND_FACTS_VALUE` | `CHRONO_AMBIENT_PROBE` | `CHRONO_FACTS_TRACE` | `FACTS_GIT_MODE` |
| `event` | `BOUND_EVENT_VALUE` | `CHRONO_EVENT_AMBIENT` | `EVENT_TRACE` | `EVENT_GIT_MODE` |
| `scoped` | `BOUND_SCOPED_VALUE` | `SCOPED_AMBIENT` | `SCOPED_TRACE` | `SCOPED_GIT_MODE` |

Change `pass` to `version-exit` in the example. Expect exit 19, bytes `61 00 62` on stdout and `version-failed` on stderr. Read bytes directly so the embedded NUL survives. Restore `pass` to delegate to the normal fixture.

If no trace appears, check the executable name (`git` exits 83), profile (unknown exits 84), bound value (81) and nonempty ambient value (82). These checks precede tracing. The trace appends space-separated arguments before mode selection. Unknown modes exit 84 after tracing. For timeouts and streaming output, enforce bounds in the caller. Use a disposable private executable for replacement tests. See [dispatch](crates/test-git/src/profile.rs) and [mode conditions](crates/test-git/src/profile_failure.rs).

## Interpret results

- The two status columns compare HEAD to index, then index to working tree. `core.filemode=false` ignores mode-only working tree changes. The model supplies decoded entries and configuration. The adapter supplies observed modes, content IDs and ignore matches. Proofs cover state and record separators. Native cases check command output and traversal error order.
- Terminal failure proofs cover read, version, probe and fetch conditions, exit codes, raw output, error prefixes and stdin consumption. The adapter performs I/O. Runner’s registration cases inspect the child result. Behavioral cases exercise timeout, output limits and replacement.
- Shallow clone and fetch share depth traversal. Proofs cover boundary recording, physical parent traversal, object writes, boundary updates and parent visibility. The adapter observes decoded parents, directories and objects, reads and copies objects and writes metadata. Native cases compare raw commit headers, `rev-list` and `FETCH_HEAD` in one repository.

<a id="本地检查产物"></a>
## Preserve local evidence

Unit and collection checks publish originals in their own directories. Successful operations release the Verus library and dependency file after the judge reads them. To retain reports beyond 24 hours, copy reports and referenced originals together with relative paths and verify the copy outside the checkout.

Run `mise run harness-maintain-checks` for one maintenance pass. Expired successful reports are released after reading and delivery obligations end. Later passes reclaim unreferenced originals. Files remain on disk until a business event or explicit maintenance triggers a pass.

## Contribute

Follow [setup and checks](.chrono-harness/USAGE.md). Changes to the fixture select registered Verus proofs for command matching and independent expectations plus native command, status and registration error cases. Update behavior, acceptance and prerequisites in the [canonical catalog](spec/catalog.json) and its [Chinese translation](spec/catalog.zh-CN.json) in the same PR. The English acceptance text determines binding keys. From the entry repository run `mise exec -- chrono-spec list test-git`. See the [SPEC protocol](https://github.com/chrono-harness/chrono-harness-main/blob/dev/spec/graph.md).
