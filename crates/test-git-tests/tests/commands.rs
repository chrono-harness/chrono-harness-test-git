#![allow(unexpected_cfgs)]
#[cfg(verus_keep_ghost)]
#[path = "../../test-git/src/lib.rs"]
mod git;
#[cfg(not(verus_keep_ghost))]
use chrono_test_git as git;
#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, vpanic as panic};

#[cfg(not(verus_keep_ghost))]
#[test]
fn history_handles_cycles_missing_parents_and_shallow_roots() {
    use std::collections::{BTreeMap, BTreeSet};
    let graph = BTreeMap::from([
        ("a".to_owned(), vec!["b".to_owned(), "root".to_owned()]),
        ("b".to_owned(), vec!["a".to_owned(), "leaf".to_owned()]),
        ("root".to_owned(), Vec::new()),
    ]);
    let (all, boundary, found) = git::walk_history(&graph, "a", None, Some("missing"));
    assert!(!found && boundary.is_empty());
    assert_eq!(
        all,
        BTreeSet::from(["a", "b", "root", "leaf"].map(str::to_owned))
    );
    let (selected, boundary, found) = git::walk_history(&graph, "a", Some(2), None);
    assert!(!found);
    assert_eq!(
        selected,
        BTreeSet::from(["a", "b", "root"].map(str::to_owned))
    );
    assert_eq!(boundary, BTreeSet::from(["b".to_owned()]));
    assert!(git::walk_history(&graph, "b", None, Some("root")).2);
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn routes_select_exact_argv_and_reject_missing_operands() {
    use git::{Operation::*, operation};
    assert!(matches!(
        operation(&["config", "--local", "--get", "core.repositoryformatversion"]),
        ConfigFormat
    ));
    assert!(matches!(operation(&["config", "--get", "name"]), ConfigGet));
    assert!(matches!(operation(&["config", "name", "v"]), ConfigSet));
    assert!(matches!(operation(&["config", "--get"]), Unsupported));
    assert!(matches!(
        operation(&["diff", "--name-only", "tip", "--"]),
        DiffNames
    ));
    assert!(matches!(operation(&["diff", "--name-only", "tip"]), Diff));
    assert!(matches!(operation(&["worktree", "add"]), AddWorktree));
    assert!(matches!(operation(&["worktree", "remove"]), Worktree));
    assert!(matches!(
        operation(&["status", "-z", "--short", "--unknown"]),
        Unsupported
    ));
    assert!(matches!(operation(&["reset", "--hard"]), Unsupported));
    assert!(matches!(operation(&[]), Unsupported));
    assert!(git::check_commit(&["-q", "-m", "--amend"]).is_ok());
    assert!(matches!(
        git::check_commit(&["-q", "-m"]),
        Err(git::CommitError::MissingMessage)
    ));
    assert!(matches!(
        git::check_commit(&["--bad", "-m"]),
        Err(git::CommitError::Unsupported)
    ));
    for name in ["add", "ls-files"] {
        assert!(git::check_options(name, &["--", "ordinary"]));
        assert!(!git::check_options(name, &["--", "ordinary", "--bad"]));
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn unsupported_arguments_fail_before_repository_access() {
    for args in [
        vec!["commit", "-m"],
        vec!["add", "--incorrect"],
        vec!["ls-files", "-z", "--incorrect"],
    ] {
        let args = args.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let err = git::run(std::path::PathBuf::new(), &args, &[]).unwrap_err();
        assert!(
            err == "missing fixture commit message"
                || err.starts_with("unhandled Git fixture argv:")
        );
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn ref_and_merge_rejections_keep_the_original_entry() {
    assert_eq!(
        git::ref_effect("HEAD", "", true, false),
        Err("fixture update-ref compare failed")
    );
    assert_eq!(git::ref_effect("dev", "dev", false, true), Ok(Some(true)));
    assert_eq!(
        git::ref_effect("other", "dev", false, true),
        Ok(Some(false))
    );
    assert!(!git::lease_allows("dev", "dev", "old", "different"));
    assert!(git::lease_allows("other", "dev", "old", "different"));
    assert_eq!(
        git::merge_entry(Some(1), None, false, false, false),
        (Some(1), true)
    );
    assert_eq!(
        git::merge_entry(Some(1), None, false, true, false),
        (None, false)
    );
    assert_eq!(
        git::merge_entry(Some(1), Some(2), false, false, true),
        (Some(1), false)
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn malformed_worktree_options_fail_before_creation() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    run(&["init"]).unwrap();
    let command_lock = root.path().join(".git/fixture-command.lock");
    assert!(!command_lock.exists());
    assert_eq!(
        run(&["worktree", "add", "-b"]),
        Err("missing worktree branch".into())
    );
    assert!(!command_lock.exists());
    run(&["commit", "-m", "base"]).unwrap();
    let target = root.path().join("linked");
    let path = target.to_str().unwrap();
    let before = run(&["worktree", "list"]).unwrap();
    let fixture = root.path().join(".git/fixture.json");
    let snapshot = std::fs::read(&fixture).unwrap();
    let admin = root.path().join(".git/worktrees/linked");
    for flag in ["-b", "-B", "-qb"] {
        assert_eq!(
            run(&["worktree", "add", path, flag]),
            Err("missing worktree branch".into())
        );
        assert!(!target.exists());
    }
    assert_eq!(
        run(&["worktree", "add", "--lock", path, "--reason"]),
        Err("missing worktree reason".into())
    );
    assert_eq!(
        run(&["worktree", "lock", path, "--reason"]),
        Err("missing worktree reason".into())
    );
    assert!(!target.exists());
    assert!(!admin.exists());
    assert_eq!(std::fs::read(&fixture).unwrap(), snapshot);
    assert_eq!(run(&["worktree", "list"]).unwrap(), before);
    run(&["worktree", "add", "-b", "side", "--", path, "HEAD"]).unwrap();
    let after = run(&["worktree", "list"]).unwrap();
    assert!(
        String::from_utf8(after)
            .unwrap()
            .contains("refs/heads/side")
    );
    run(&["worktree", "lock", "--reason", "protected", path]).unwrap();
    let locked = admin.join("locked");
    let record = std::fs::read(&fixture).unwrap();
    assert_eq!(std::fs::read(&locked).unwrap(), b"protected\n");
    assert_eq!(
        run(&["worktree", "lock", path, "--reason"]),
        Err("missing worktree reason".into())
    );
    assert_eq!(std::fs::read(&locked).unwrap(), b"protected\n");
    assert_eq!(std::fs::read(&fixture).unwrap(), record);
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn global_and_clone_parsing_respect_option_values_and_the_first_command() {
    use git::{CloneDepth, RootChange};
    assert!(matches!(git::parse_globals(&["-C"]), Err("missing -C")));
    assert!(matches!(
        git::parse_globals(&["-c"]),
        Err("empty fixture command")
    ));
    let Ok((start, disable, changes)) = git::parse_globals(&[
        "-c",
        "--no-replace-objects",
        "-C",
        "a",
        "--git-dir=b",
        "show",
        "-C",
    ]) else {
        panic!()
    };
    assert_eq!(start, 5);
    assert!(!disable);
    assert!(matches!(
        changes.as_slice(),
        [
            RootChange::Directory("a"),
            RootChange::GitDir("--git-dir=b")
        ]
    ));
    let Ok((paths, branch, depth)) =
        git::parse_clone(&["--branch", "-q", "--depth", "1", "from", "--depth=2", "to"])
    else {
        panic!()
    };
    assert_eq!(paths, ["from", "to"]);
    assert_eq!(branch, Some("-q"));
    assert!(matches!(depth, Some(CloneDepth::Inline("--depth=2"))));
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn history_queries_keep_only_independent_tips_and_honor_limit_precedence() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    let head = || String::from_utf8(run(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    run(&["init"]).unwrap();
    run(&["commit", "-m", "base"]).unwrap();
    let base = head();
    run(&["commit", "-m", "tip"]).unwrap();
    let tip = head();
    let a = base.trim_end();
    let b = tip.trim_end();
    assert_ne!(a, b);
    assert_eq!(run(&["merge-base", "--is-ancestor", a, b]), Ok(vec![]));
    assert_eq!(
        run(&["merge-base", "--is-ancestor", b, a]),
        Err("not a fixture ancestor".into())
    );
    assert_eq!(run(&["merge-base", "--is-ancestor", a, a]), Ok(vec![]));
    assert_eq!(
        run(&["merge-base", "--independent", b, a, b]).unwrap(),
        tip.as_bytes()
    );
    assert_eq!(run(&["rev-list", "-n", "0", b]), Ok(vec![]));
    assert_eq!(
        run(&["rev-list", "-1", "-n", "bad", b]).unwrap(),
        tip.as_bytes()
    );
    assert_eq!(run(&["rev-list", "--count", "-1", b]).unwrap(), b"2\n");
    assert_eq!(
        run(&["rev-list", "-n", "bad", b]),
        Err("invalid fixture revision limit".into())
    );
    assert_eq!(
        run(&["rev-list", &format!("{a}..{b}")]).unwrap(),
        tip.as_bytes()
    );
    assert_eq!(head(), tip);

    run(&["checkout", "-b", "other", a]).unwrap();
    run(&["commit", "-m", "sibling"]).unwrap();
    let sibling = head();
    let c = sibling.trim_end();
    assert_ne!(b, c);
    let mut tips = [b, c];
    tips.sort();
    assert_eq!(
        run(&["merge-base", "--independent", c, a, b, c]).unwrap(),
        format!("{}\n{}\n", tips[0], tips[1]).as_bytes()
    );
    run(&["merge", b]).unwrap();
    assert_eq!(run(&["rev-list", "--count", "HEAD"]).unwrap(), b"4\n");
    assert_eq!(
        run(&["rev-list", &format!("{a}..HEAD")]).unwrap(),
        format!("{}{sibling}{tip}", head()).as_bytes()
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn nested_repository_commands_respect_each_option_filter() {
    let root = tempfile::tempdir().unwrap();
    let nested = root.path().join("a/b");
    std::fs::create_dir_all(&nested).unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(nested.clone(), &argv, &[])
    };
    git::run(
        root.path().into(),
        &["init".into(), "--initial-branch=topic".into()],
        &[],
    )
    .unwrap();
    assert_eq!(
        run(&["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap(),
        b"topic\n"
    );
    assert_eq!(
        run(&["symbolic-ref", "HEAD"]).unwrap(),
        b"refs/heads/topic\n"
    );
    std::fs::write(root.path().join("entry"), b"tracked").unwrap();
    run(&["add", "entry"]).unwrap();
    assert_eq!(run(&["ls-files"]).unwrap(), b"entry\n");
    run(&["update-index", "--force-remove", "--", "entry"]).unwrap();
    assert!(run(&["ls-files"]).unwrap().is_empty());
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn reference_queries_distinguish_exact_prefix_and_component_suffix() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    run(&["init", "--initial-branch=work"]).unwrap();
    run(&["commit", "-m", "first"]).unwrap();
    let head = String::from_utf8(run(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    let oid = head.trim_end();
    run(&["branch", "rework"]).unwrap();
    run(&["symbolic-ref", "refs/alias", "refs/heads/work"]).unwrap();
    assert_eq!(
        run(&["show-ref", "refs/heads/w"]),
        Err("missing fixture reference".into())
    );
    assert_eq!(run(&["for-each-ref", "refs/none"]), Ok(vec![]));
    assert_eq!(
        run(&[
            "for-each-ref",
            "--hash",
            "--format=%(refname)",
            "refs/heads/w"
        ])
        .unwrap(),
        b"refs/heads/work\n"
    );
    assert_eq!(
        run(&[
            "for-each-ref",
            "--format=%(refname) %(objectname) %(symref)",
            "refs/alias"
        ])
        .unwrap(),
        format!("refs/alias {oid} refs/heads/work\n").as_bytes()
    );
    assert_eq!(
        run(&["for-each-ref", "refs/heads/w"]).unwrap(),
        format!("{oid} commit\trefs/heads/work\n").as_bytes()
    );
    assert_eq!(
        run(&["show-ref", "refs/heads/work"]).unwrap(),
        format!("{oid} refs/heads/work\n").as_bytes()
    );
    let url = root.path().to_str().unwrap();
    run(&["remote", "add", "origin", url]).unwrap();
    let push_urls = |name: &str| run(&["remote", "get-url", "--push", "--all", name]);
    assert_eq!(push_urls("absent"), Err("missing remote".into()));
    assert_eq!(push_urls("origin").unwrap(), format!("{url}\n").as_bytes());
    run(&["config", "remote.origin.pushurl", "mirror"]).unwrap();
    assert_eq!(
        push_urls("origin").unwrap(),
        format!("{url}\nmirror\n").as_bytes()
    );
    assert_eq!(
        run(&["remote", "get-url", "origin"]).unwrap(),
        format!("{url}\n").as_bytes()
    );
    assert_eq!(
        run(&["ls-remote", &format!("file://{url}"), "work"]).unwrap(),
        format!("{oid}\trefs/heads/work\n").as_bytes()
    );
    assert_eq!(
        run(&["ls-remote", "origin", "bad", "work"]).unwrap(),
        format!("{oid}\trefs/heads/work\n").as_bytes()
    );
    assert_eq!(
        run(&["ls-remote", "--symref", "origin", "refs/alias"]).unwrap(),
        format!("ref: refs/heads/work\trefs/alias\n{oid}\trefs/alias\n").as_bytes()
    );
    assert_eq!(run(&["ls-remote", "origin", "ork"]), Ok(vec![]));
    assert_eq!(
        run(&["ls-remote", "--exit-code", "origin", "ork"]),
        Err("missing remote fixture reference".into())
    );
    assert_eq!(run(&["ls-remote"]), Err("missing remote".into()));
    assert_eq!(
        run(&["ls-remote", "origin"]).unwrap(),
        format!("{oid}\trefs/alias\n{oid}\trefs/heads/rework\n{oid}\trefs/heads/work\n").as_bytes()
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn read_tree_prefers_direct_snapshots_and_keeps_conflicts_until_replaced() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    let snapshot = |text: &str| {
        std::fs::write(root.path().join("file"), text).unwrap();
        run(&["add", "file"]).unwrap();
        String::from_utf8(run(&["write-tree"]).unwrap())
            .unwrap()
            .trim()
            .to_owned()
    };
    run(&["init"]).unwrap();
    let base = snapshot("common");
    run(&["commit", "-m", "base"]).unwrap();
    let ours = snapshot("left");
    let theirs = snapshot("right");
    run(&["branch", &ours]).unwrap();
    run(&["read-tree", &ours]).unwrap();
    assert_eq!(
        run(&["write-tree"]).unwrap(),
        format!("{ours}\n").as_bytes()
    );
    run(&["read-tree", "-m", "HEAD", &ours, &theirs]).unwrap();
    let conflicted = Err("fixture index has unmerged entries".to_string());
    assert_eq!(run(&["write-tree"]), conflicted);
    let disk = || std::fs::read(root.path().join(".git/index")).unwrap();
    let before = disk();
    assert_eq!(
        run(&["read-tree", "-m", &base, "missing", "also-missing"]),
        Err("missing fixture tree missing".into())
    );
    assert_eq!(disk(), before);
    assert_eq!(run(&["write-tree"]), conflicted);
    run(&["read-tree", "-m", &base, "HEAD", &theirs]).unwrap();
    assert_eq!(
        run(&["write-tree"]).unwrap(),
        format!("{theirs}\n").as_bytes()
    );
    run(&["read-tree", "HEAD"]).unwrap();
    assert_eq!(
        run(&["write-tree"]).unwrap(),
        format!("{base}\n").as_bytes()
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn diff_selects_paths_and_rejects_writing_unresolved_patch_conflicts() {
    let root = tempfile::tempdir().unwrap();
    let call = |args: &[&str], input: &[u8]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, input)
    };
    let run = |args: &[&str]| call(args, &[]).unwrap();
    let stage = |contents: &[u8]| {
        std::fs::write(root.path().join("item"), contents).unwrap();
        run(&["add", "item"]);
    };
    run(&["init"]);
    stage(b"base");
    run(&["commit", "-m", "base"]);
    stage(b"next");
    let tree = String::from_utf8(run(&["write-tree"])).unwrap();
    let next = tree.trim_end();
    assert_eq!(
        run(&["diff", "--name-only", "-z", "--cached", "HEAD"]),
        b"item\0"
    );
    assert_eq!(
        run(&["diff", "--name-only", "HEAD", next, "--", "item"]),
        b"item\n"
    );
    assert!(run(&["diff", "HEAD", next, "--", "other"]).is_empty());
    assert!(run(&["diff", "HEAD", "HEAD"]).is_empty());
    assert!(
        call(&["diff", "HEAD", next], &[])
            .unwrap_err()
            .starts_with("unsupported fixture diff")
    );
    assert!(
        call(&["diff", "HEAD"], &[])
            .unwrap_err()
            .starts_with("unsupported fixture diff")
    );
    let patch = run(&["diff", "--binary", "--name-only", "HEAD", next]);
    let apply = ["apply", "--3way", "--index", "--binary", "-"];
    stage(b"diverged");
    assert_eq!(call(&apply, &patch), Err("fixture apply conflict".into()));
    assert_eq!(
        call(&["write-tree"], &[]),
        Err("fixture index has unmerged entries".into())
    );
    assert_eq!(
        std::fs::read(root.path().join("item")).unwrap(),
        b"diverged"
    );
    run(&["read-tree", "HEAD"]);
    assert_eq!(call(&apply, &patch), Ok(vec![]));
    assert_eq!(call(&apply, &patch), Ok(vec![]));
    assert_eq!(run(&["write-tree"]), tree.as_bytes());
    assert_eq!(std::fs::read(root.path().join("item")).unwrap(), b"next");
    std::fs::remove_file(root.path().join("item")).unwrap();
    run(&["add", "-A"]);
    let mut deleted = [
        "diff",
        "--cached",
        "--name-only",
        "-z",
        "--no-renames",
        "--ignore-submodules=none",
        "--diff-filter=D",
        "--",
        "item",
    ];
    assert_eq!(run(&deleted), b"item\0");
    deleted[8] = "other";
    assert!(run(&deleted).is_empty());
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn configured_index_only_uses_metadata_when_unset() {
    use std::path::{Path, PathBuf};
    let root = Path::new("/work");
    let selected = |p: &str| {
        git::selected_index(
            Some(PathBuf::from(p)),
            |path| path.is_absolute(),
            |path| root.join(path),
            || panic!("unexpected metadata lookup"),
        )
    };
    assert_eq!(selected("staging/index"), root.join("staging/index"));
    assert_eq!(selected("/other/index"), Path::new("/other/index"));
    assert_eq!(
        git::selected_index(None, |_| panic!(), |_| panic!(), || root.join(".git/index")),
        root.join(".git/index")
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn metadata_paths_keep_local_index_and_shared_references_separate() {
    use std::fs;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let run = |dir: &std::path::Path, args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(dir.into(), &argv, &[]).unwrap()
    };
    run(&root, &["init"]);
    fs::write(root.join("main"), b"shared object").unwrap();
    run(&root, &["add", "main"]);
    run(&root, &["commit", "-m", "base"]);
    let shared = root.join(".git");
    let head = run(&root, &["rev-parse", "HEAD"]);
    let dirs = ["rev-parse", "--git-dir", "--git-common-dir"];
    let direct = format!("{}\n{}\n", shared.display(), shared.display());
    assert_eq!(run(&root, &dirs), direct.as_bytes());
    assert_eq!(run(&shared, &dirs), direct.as_bytes());
    let local = root.join("local");
    fs::create_dir(&local).unwrap();
    fs::copy(shared.join("HEAD"), local.join("HEAD")).unwrap();
    fs::rename(&shared, root.join("store")).unwrap();
    let store = root.join("store");
    let expected = format!("{}\n{}\n", local.display(), store.display());
    for (gitdir, common) in [
        ("local", "../store"),
        (local.to_str().unwrap(), store.to_str().unwrap()),
    ] {
        fs::write(&shared, format!("gitdir: {gitdir}\n")).unwrap();
        fs::write(local.join("commondir"), format!("{common}\n")).unwrap();
        assert_eq!(run(&root, &dirs), expected.as_bytes());
        assert_eq!(run(&root, &["rev-parse", "HEAD"]), head);
        assert!(run(&root, &["ls-files"]).is_empty());
    }
    fs::write(root.join("private"), b"worktree").unwrap();
    run(&root, &["add", "private"]);
    assert_eq!(run(&root, &["ls-files"]), b"private\n");
    assert_eq!(run(&store, &["ls-files"]), b"main\n");
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn index_and_reference_reads_distinguish_absence_from_failure() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    let git = root.path().join(".git");
    let index = git.join("index");
    run(&["init", "--initial-branch=work"]).unwrap();
    run(&["commit", "-m", "empty"]).unwrap();
    let head = String::from_utf8(run(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    let oid = head.trim_end();
    let cache = |line: &str| run(&["update-index", "--add", "--cacheinfo", line]);
    for bad in ["160000", "160000,x", "100644,x,item", "160000,x,a,b"] {
        assert_eq!(cache(bad), Err("unsupported fixture cacheinfo".into()));
    }
    cache(&format!("160000,{oid},linked")).unwrap();
    assert_eq!(run(&["ls-files"]).unwrap(), b"linked\n");
    std::fs::remove_file(&index).unwrap();
    assert_eq!(run(&["ls-files"]), Ok(vec![]));
    std::fs::create_dir(&index).unwrap();
    let io_error = std::fs::read(&index).unwrap_err().to_string();
    assert_eq!(run(&["ls-files"]), Err(io_error));
    std::fs::remove_dir(&index).unwrap();
    std::fs::write(&index, b"{").unwrap();
    assert!(run(&["ls-files"]).unwrap_err().contains("EOF"));
    std::fs::remove_file(&index).unwrap();
    let branch = git.join("refs/heads/work");
    std::fs::remove_file(&branch).unwrap();
    assert_eq!(
        run(&["show-ref", "refs/heads/work"]),
        Err("missing fixture reference".into())
    );
    std::fs::create_dir(&branch).unwrap();
    let io_error = std::fs::read_to_string(&branch).unwrap_err().to_string();
    assert_eq!(run(&["show-ref", "refs/heads/work"]), Err(io_error));
    std::fs::remove_dir(&branch).unwrap();
    std::fs::write(&branch, &head).unwrap();
    assert_eq!(run(&["rev-parse", "HEAD"]).unwrap(), head.as_bytes());
    run(&["branch", "target"]).unwrap();
    std::fs::write(&branch, "ref: refs/heads/target\n").unwrap();
    assert_eq!(run(&["rev-parse", "HEAD"]).unwrap(), head.as_bytes());
    std::fs::write(git.join("HEAD"), &head).unwrap();
    assert_eq!(run(&["branch", "--show-current"]).unwrap(), b"\n");
    assert_eq!(run(&["rev-parse", "HEAD"]).unwrap(), head.as_bytes());
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn linked_checkout_inventory_distinguishes_locked_missing_and_repaired_paths() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let root = base.join("main");
    std::fs::create_dir(&root).unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.clone(), &argv, &[])
    };
    let list = || String::from_utf8(run(&["worktree", "list", "--porcelain"]).unwrap()).unwrap();
    let path = base.join("linked");
    let moved = base.join("moved");
    let first = path.to_str().unwrap();
    let second = moved.to_str().unwrap();
    let admin = root.join(".git/worktrees/linked");
    run(&["init", "--initial-branch=work"]).unwrap();
    run(&["commit", "-m", "first"]).unwrap();
    let initial = list();
    run(&[
        "worktree",
        "add",
        "--detach",
        "--no-checkout",
        "--lock",
        "--reason",
        "held",
        first,
        "HEAD",
    ])
    .unwrap();
    assert!(list().contains("detached\nlocked held\n\n"));
    assert!(!admin.join("index").exists());
    assert_eq!(
        run(&["worktree", "remove", first]),
        Err("fixture worktree is locked".into())
    );
    assert!(path.join(".git").is_file());
    assert_eq!(
        run(&["worktree", "add", "--detach", first, "HEAD"]),
        Err("fixture metadata already exists".into())
    );
    assert_eq!(
        run(&["worktree", "move", first]),
        Err("unsupported fixture move".into())
    );
    run(&["worktree", "unlock", first]).unwrap();
    run(&["worktree", "move", first, second]).unwrap();
    assert!(list().contains(&format!("worktree {second}\n")));
    assert!(!list().contains(first));
    std::fs::write(admin.join("gitdir"), b"old\n").unwrap();
    run(&["worktree", "repair", second]).unwrap();
    assert_eq!(
        std::fs::read_to_string(admin.join("gitdir")).unwrap(),
        format!("{second}/.git\n")
    );
    run(&["worktree", "lock", second]).unwrap();
    std::fs::remove_file(moved.join(".git")).unwrap();
    assert!(list().contains("locked locked\n"));
    assert!(!list().contains("prunable"));
    std::fs::remove_file(admin.join("locked")).unwrap();
    let stale = list();
    assert!(stale.contains("prunable gitdir file points to non-existent location\n"));
    assert_eq!(
        run(&["worktree", "list", "--porcelain", "-z"]).unwrap(),
        stale.replace('\n', "\0").as_bytes()
    );
    run(&["worktree", "prune"]).unwrap();
    assert_eq!(list(), initial);
    assert!(moved.is_dir());
    assert!(!admin.exists());
    run(&["worktree", "add", "-b", "topic", first]).unwrap();
    let head = run(&["rev-parse", "HEAD"]).unwrap();
    assert_eq!(run(&["rev-parse", "topic"]).unwrap(), head);
    assert!(list().contains("branch refs/heads/topic\n"));
    std::fs::remove_file(admin.join("HEAD")).unwrap();
    assert_eq!(list(), initial);
    std::fs::write(admin.join("HEAD"), &head).unwrap();
    assert!(list().contains("detached\n\n"));
    run(&["worktree", "remove", first]).unwrap();
    assert!(!path.exists());
    assert!(!admin.exists());
    assert_eq!(list(), initial);
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn reflog_lists_head_changes_newest_first_without_repeating_equal_heads() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    run(&["init"]).unwrap();
    let log = ["reflog", "show", "--format=%H"];
    assert_eq!(run(&log), Ok(vec![]));
    run(&["commit", "-m", "base"]).unwrap();
    let base = run(&["rev-parse", "HEAD"]).unwrap();
    run(&["branch", "same"]).unwrap();
    assert_eq!(run(&log).unwrap(), base);
    run(&["commit", "-m", "second"]).unwrap();
    let second = run(&["rev-parse", "HEAD"]).unwrap();
    let expected = [second, base].concat();
    assert_eq!(run(&log).unwrap(), expected);
    assert_eq!(
        run(&["reflog", "show", "--format=%H", "HEAD"]).unwrap(),
        expected
    );
    assert!(
        run(&["reflog", "show", "--format=%H", "same"])
            .unwrap_err()
            .starts_with("unhandled fixture reflog")
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn checkout_hook_mock_preserves_arguments_binary_streams_and_first_error() {
    use std::cell::Cell;
    let forbidden = |_| -> Result<Option<i32>, &'static str> { panic!("unexpected hook") };
    assert_eq!(
        git::checkout_hook(false, || panic!("unexpected stat"), forbidden),
        Ok(None)
    );
    assert_eq!(git::checkout_hook(true, || Ok(0o644), forbidden), Ok(None));
    assert_eq!(
        git::checkout_hook(true, || Err("stat"), forbidden),
        Err("stat")
    );
    let run = |mode, success, code| {
        let order = Cell::new(0);
        let status = git::checkout_hook(
            true,
            || Ok::<_, &'static str>(mode),
            |args| {
                assert_eq!(args, ["fixture-old", "fixture-new", "1"]);
                git::hook_streams(
                    vec![0, 255],
                    vec![254],
                    success,
                    code,
                    |bytes| {
                        assert_eq!(order.replace(1), 0);
                        assert_eq!(bytes, [0, 255]);
                        Ok(())
                    },
                    |bytes| {
                        assert_eq!(order.replace(2), 1);
                        assert_eq!(bytes, [254]);
                        Ok(())
                    },
                )
            },
        );
        assert_eq!(order.get(), 2);
        status
    };
    assert_eq!(run(0o100, true, Some(0)), Ok(None));
    assert_eq!(run(0o010, false, Some(17)), Ok(Some(17)));
    assert_eq!(run(0o001, false, None), Ok(Some(128)));
    assert_eq!(
        git::checkout_hook(true, || Ok(0o755), |_| Err("spawn")),
        Err("spawn")
    );
    assert_eq!(
        git::hook_streams(
            vec![],
            vec![],
            false,
            Some(1),
            |_| Err("stdout"),
            |_| panic!("unexpected stderr")
        ),
        Err("stdout")
    );
    assert_eq!(
        git::hook_streams(
            vec![],
            vec![],
            false,
            Some(1),
            |_| Ok(()),
            |_| Err("stderr")
        ),
        Err("stderr")
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn status_treats_missing_and_replaced_paths_as_deleted() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[]).unwrap()
    };
    run(&["init"]);
    std::fs::create_dir(root.path().join("parent")).unwrap();
    for path in ["gone", "parent/file", "replaced"] {
        std::fs::write(root.path().join(path), b"before").unwrap();
    }
    run(&["add", "."]);
    run(&["commit", "-m", "tracked"]);
    for path in ["gone", "parent/file", "replaced"] {
        std::fs::remove_file(root.path().join(path)).unwrap();
    }
    std::fs::remove_dir(root.path().join("parent")).unwrap();
    std::fs::write(root.path().join("parent"), b"after").unwrap();
    std::fs::create_dir(root.path().join("replaced")).unwrap();
    assert_eq!(
        run(&["status", "--porcelain", "-z"]),
        b" D gone\0 D parent/file\0 D replaced\0?? parent\0"
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn directory_listing_stops_at_the_first_wholly_untracked_component() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[]).unwrap()
    };
    run(&["init"]);
    for path in [
        "a/b/file", "a/b/new", "a/bb/x/y", "a/bb/x/z", "ab/b/c", "plain",
    ] {
        let full = root.path().join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, b"data").unwrap();
    }
    run(&["add", "a/b/file"]);
    assert_eq!(
        run(&["ls-files", "--others", "--directory", "-z"]),
        b"a/b/new\0a/bb/\0ab/\0plain\0"
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn index_listing_filters_before_directory_collapse_and_prioritizes_stage() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[]).unwrap()
    };
    run(&["init"]);
    for name in ["known", "other", "skip"] {
        std::fs::create_dir(root.path().join(name)).unwrap();
    }
    for path in [
        "known/item",
        "known/more",
        "other/a",
        "other/b",
        "skip/file",
    ] {
        std::fs::write(root.path().join(path), b"contents").unwrap();
    }
    run(&["add", "known/item"]);
    run(&["update-index", "--skip-worktree", "known/item"]);
    assert_eq!(run(&["ls-files", "-v", "-z"]), b"S known/item\0");
    let stage = run(&["ls-files", "--stage", "-v"]);
    assert!(stage.starts_with(b"100644 "));
    assert!(stage.ends_with(b" 0\tknown/item\n"));
    assert_eq!(run(&["ls-files", "--unmerged", "--stage"]), b"");
    assert_eq!(
        run(&[
            "ls-files",
            "--others",
            "--directory",
            "--",
            ".",
            ":(top,exclude,literal)skip/file"
        ]),
        b"known/more\nother/\n"
    );
    assert_eq!(
        run(&["ls-files", "--others", "--", "other/"]),
        b"other/a\nother/b\n"
    );
    assert_eq!(
        run(&["ls-files", "--others", "--", "known/more"]),
        b"known/more\n"
    );
    assert_eq!(
        run(&[
            "ls-files",
            "--",
            "known/item",
            " :(top,exclude,literal)known"
        ]),
        b"known/item\n"
    );
    assert_eq!(
        run(&[
            "ls-files",
            "--",
            "known/item",
            ":(top,exclude,literal)known"
        ]),
        b""
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn branch_edits_compare_before_writing_and_keep_detached_history_separate() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    run(&["init", "--initial-branch=work"]).unwrap();
    run(&["commit", "-m", "base"]).unwrap();
    let base = String::from_utf8(run(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    let a = base.trim_end();
    assert_eq!(
        run(&["update-ref", "-d"]),
        Err("missing update-ref name".into())
    );
    assert_eq!(
        run(&["update-ref", "HEAD"]),
        Err("missing update-ref object".into())
    );
    assert_eq!(
        run(&["update-ref", "HEAD", "missing", "stale"]),
        Err("fixture update-ref compare failed".into())
    );
    run(&["update-ref", "refs/heads/temp", a, &"0".repeat(a.len())]).unwrap();
    run(&["branch", "-M", "temp", "other"]).unwrap();
    assert_eq!(run(&["branch", "--show-current"]).unwrap(), b"work\n");
    assert_eq!(
        run(&["branch", "-m", "x", "y", "z"]),
        Err("unsupported branch rename".into())
    );
    run(&["branch", "-m", "next"]).unwrap();
    assert_eq!(run(&["branch", "--show-current"]).unwrap(), b"next\n");
    run(&["update-ref", "--no-deref", "-d", "refs/heads/other", a]).unwrap();
    assert!(run(&["show-ref", "--hash", "refs/heads/other"]).is_err());
    run(&["commit", "-m", "second"]).unwrap();
    let tip = String::from_utf8(run(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    assert_ne!(tip, base);
    run(&["update-ref", "HEAD", a, tip.trim_end()]).unwrap();
    assert_eq!(
        run(&["show-ref", "--hash", "refs/heads/next"]).unwrap(),
        base.as_bytes()
    );
    run(&["checkout", "-q", "--detach", "next"]).unwrap();
    run(&["commit", "-m", "detached"]).unwrap();
    assert_ne!(run(&["rev-parse", "HEAD"]).unwrap(), base.as_bytes());
    run(&["reset", "--soft", tip.trim_end()]).unwrap();
    assert_eq!(run(&["rev-parse", "HEAD"]).unwrap(), tip.as_bytes());
    assert_eq!(run(&["branch", "--show-current"]).unwrap(), b"\n");
    assert_eq!(
        run(&["show-ref", "--hash", "refs/heads/next"]).unwrap(),
        base.as_bytes()
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn failed_checkout_stops_before_later_files_and_repository_writes() {
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = tempfile::tempdir().unwrap();
    let path = |name: &str| root.path().join(name);
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    run(&["init"]).unwrap();
    for name in ["first", "middle", "third"] {
        fs::write(path(name), b"initial").unwrap();
    }
    fs::set_permissions(path("first"), fs::Permissions::from_mode(0o755)).unwrap();
    symlink("first", path("target")).unwrap();
    run(&["add", "first", "middle", "third", "target"]).unwrap();
    run(&["commit", "-m", "initial"]).unwrap();
    let initial = String::from_utf8(run(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    for name in ["first", "middle", "third", "extra"] {
        fs::write(path(name), b"updated").unwrap();
    }
    fs::remove_file(path("target")).unwrap();
    fs::write(path("target"), b"updated").unwrap();
    run(&["add", "first", "middle", "third", "extra", "target"]).unwrap();
    run(&["commit", "-m", "updated"]).unwrap();
    let saved = || {
        [
            ".git/HEAD",
            ".git/index",
            ".git/fixture.json",
            ".git/fixture-reflog.json",
        ]
        .map(|name| fs::read(path(name)).unwrap())
    };
    let old = saved();
    fs::remove_file(path("middle")).unwrap();
    fs::create_dir(path("middle")).unwrap();
    let expected = fs::remove_file(path("middle")).unwrap_err().to_string();
    let switch = || run(&["checkout", "--detach", initial.trim()]);
    assert_eq!(switch(), Err(expected));
    assert!(!path("extra").exists());
    assert_eq!(fs::read(path("first")).unwrap(), b"initial");
    assert_eq!(fs::read(path("third")).unwrap(), b"updated");
    assert_eq!(saved(), old);
    fs::remove_dir(path("middle")).unwrap();
    switch().unwrap();
    assert_eq!(
        fs::read_link(path("target")).unwrap(),
        std::path::Path::new("first")
    );
    assert_eq!(
        fs::metadata(path("first")).unwrap().permissions().mode() & 0o777,
        0o755
    );
    assert_eq!(fs::read(path("third")).unwrap(), b"initial");
    assert_eq!(fs::read(path(".git/HEAD")).unwrap(), initial.as_bytes());
    assert_eq!(
        run(&["ls-files"]).unwrap(),
        b"first\nmiddle\ntarget\nthird\n"
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn checkout_paths_and_branch_creation_use_different_revision_defaults() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    run(&["init", "--initial-branch=work"]).unwrap();
    let path = root.path().join("item");
    std::fs::write(&path, b"old").unwrap();
    run(&["add", "item"]).unwrap();
    run(&["commit", "-m", "old"]).unwrap();
    let old = String::from_utf8(run(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    std::fs::write(&path, b"new").unwrap();
    run(&["commit", "-am", "new"]).unwrap();
    let new = run(&["rev-parse", "HEAD"]).unwrap();
    run(&["checkout", "-q", old.trim_end(), "--", "item"]).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"old");
    assert_eq!(run(&["rev-parse", "HEAD"]).unwrap(), new);
    run(&["checkout", "--", "item"]).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    assert_eq!(
        run(&["checkout", "--", "missing"]),
        Err("missing checkout fixture path".into())
    );
    assert_eq!(run(&["switch", "-c"]), Err("missing branch".into()));
    run(&["switch", "-c", "side"]).unwrap();
    assert_eq!(
        run(&["show-ref", "--hash", "refs/heads/side"]).unwrap(),
        new
    );
    run(&["checkout", "-qb", "older", old.trim_end()]).unwrap();
    assert_eq!(run(&["branch", "--show-current"]).unwrap(), b"older\n");
    assert_eq!(std::fs::read(&path).unwrap(), b"old");
    run(&["switch", "work"]).unwrap();
    run(&["reset", "--mixed", old.trim_end()]).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    assert_eq!(
        run(&["show-ref", "--hash", "refs/heads/work"]).unwrap(),
        old.as_bytes()
    );
    run(&["reset", "--hard", "HEAD"]).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"old");
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn staging_distinguishes_directory_operands_from_exact_stdin_names() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str], bytes: &[u8]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, bytes).unwrap()
    };
    run(&["init"], b"");
    std::fs::create_dir(root.path().join("dir")).unwrap();
    for name in ["dir/a", "dir-other"] {
        std::fs::write(root.path().join(name), b"entry").unwrap();
    }
    let list = || run(&["ls-files"], b"");
    run(&["add", "--pathspec-from-file=-"], b"dir\0");
    assert!(list().is_empty());
    run(&["add", "dir"], b"");
    assert_eq!(list(), b"dir/a\n");
    let invalid = git::run(
        root.path().into(),
        &["add".into(), "--pathspec-from-file=-".into()],
        b"dir-other\0\xff\0",
    );
    let original = String::from_utf8(vec![255]).unwrap_err().to_string();
    assert_eq!(invalid, Err(original));
    assert_eq!(list(), b"dir/a\n");
    run(&["add", "--pathspec-from-file=-"], b"unknown\0dir-other\0");
    assert_eq!(list(), b"dir-other\ndir/a\n");
    std::fs::remove_file(root.path().join("dir/a")).unwrap();
    run(&["add", "-A", "--pathspec-from-file=-"], b"dir\0");
    assert_eq!(list(), b"dir-other\n");
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn staging_and_diff_keep_payload_and_attribute_matching_distinct() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let run = |args: &[&str], input: &[u8]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.into(), &argv, input).unwrap()
    };
    run(&["init"], &[]);
    let attrs = root.join(".gitattributes");
    std::fs::write(root.join("payload"), b"raw\r\n").unwrap();
    std::fs::write(root.join("sibling"), b"other\r\n").unwrap();
    std::fs::write(
        &attrs,
        "notpayload filter=hide\npayload text\nsibling text\n",
    )
    .unwrap();
    run(&["add", "--pathspec-from-file=-"], b"\0payload\0sibling\0");
    run(&["commit", "-m", "fixture"], &[]);
    let changed = ["diff", "--name-only", "HEAD", "--"];
    assert_eq!(run(&changed, &[]), b"payload\nsibling\n");
    std::fs::write(&attrs, "payload\tfilter=hide\nsibling   text\n").unwrap();
    assert_eq!(run(&changed, &[]), b"sibling\n");
    run(&["checkout", "--", "payload", "sibling"], &[]);
    assert_eq!(std::fs::read(root.join("payload")).unwrap(), b"canonical\n");
    assert_eq!(std::fs::read(root.join("sibling")).unwrap(), b"other\r\n");
    std::fs::write(&attrs, "payload text\n").unwrap();
    std::fs::write(root.join("payload"), b"a\r\nb\r").unwrap();
    run(&["add", "payload"], &[]);
    run(&["commit", "-m", "normalized"], &[]);
    run(&["checkout", "--", "payload"], &[]);
    assert_eq!(std::fs::read(root.join("payload")).unwrap(), b"a\nb\r");
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn automatic_staging_and_commit_tree_preserve_tracked_paths_and_parent_order() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.into(), &argv, &[]).unwrap()
    };
    let text = |args: &[&str]| String::from_utf8(run(args)).unwrap().trim_end().to_owned();
    run(&["init"]);
    std::fs::write(root.join("stay"), b"old").unwrap();
    std::fs::write(root.join("gone"), b"old").unwrap();
    run(&["add", "--all"]);
    run(&["commit", "-m", "first"]);
    let first = text(&["rev-parse", "HEAD"]);
    std::fs::write(root.join("stay"), b"new").unwrap();
    std::fs::remove_file(root.join("gone")).unwrap();
    std::fs::write(root.join("untracked"), b"new").unwrap();
    run(&["commit", "-qam", "second"]);
    let second = text(&["rev-parse", "HEAD"]);
    assert_eq!(run(&["ls-files"]), b"stay\n");
    run(&["checkout", "--", "stay"]);
    assert_eq!(std::fs::read(root.join("stay")).unwrap(), b"new");
    let tree = text(&["write-tree"]);
    let oid = text(&[
        "commit-tree",
        &tree,
        "-p",
        &second,
        "-p",
        &first,
        "-p",
        &second,
        "-p",
    ]);
    let object = text(&["cat-file", "-p", &oid]);
    assert!(
        object.starts_with(&format!(
            "tree {tree}\nparent {second}\nparent {first}\nparent {second}\n\n"
        )),
        "{object}"
    );
    assert_eq!(text(&["rev-parse", "HEAD"]), second);
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn revision_suffixes_select_parents_and_index_reads_use_staged_bytes() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    run(&["init"]).unwrap();
    std::fs::write(root.path().join("a"), b"first").unwrap();
    run(&["add", "a"]).unwrap();
    run(&["commit", "-m", "first"]).unwrap();
    let first = run(&["rev-parse", "HEAD"]).unwrap();
    run(&["commit", "-m", "second"]).unwrap();
    for name in ["HEAD^", "HEAD^1", "HEAD~", "HEAD~bad", "HEAD^1^{commit}"] {
        assert_eq!(run(&["rev-parse", name]).unwrap(), first);
    }
    assert_eq!(
        run(&["rev-parse", "HEAD~0"]).unwrap(),
        run(&["rev-parse", "HEAD"]).unwrap()
    );
    assert!(run(&["rev-parse", "HEAD^2"]).is_err());
    assert!(run(&["rev-parse", "HEAD^x"]).is_err());
    std::fs::write(root.path().join("a"), b"second").unwrap();
    run(&["add", "a"]).unwrap();
    assert_eq!(run(&["cat-file", "blob", ":a"]).unwrap(), b"second");
    assert_eq!(run(&["cat-file", "blob", "HEAD:a"]).unwrap(), b"first");
    assert_eq!(
        run(&["cat-file", "commit", "HEAD:a"]),
        Err("wrong fixture object type".into())
    );
    let tree = String::from_utf8(run(&["rev-parse", "HEAD^{tree}"]).unwrap()).unwrap();
    let blob = String::from_utf8(run(&["rev-parse", "HEAD:a"]).unwrap()).unwrap();
    for source in ["HEAD", tree.trim_end()] {
        assert_eq!(
            run(&["ls-tree", "-z", source, "--", "a"]).unwrap(),
            format!("100644 blob {}\ta\0", blob.trim_end()).as_bytes()
        );
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn batch_queries_ignore_empty_records_and_preserve_binary_content() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str], input: &[u8]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, input)
    };
    run(&["init"], &[]).unwrap();
    std::fs::write(root.path().join("a"), b"a\0b").unwrap();
    run(&["add", "a"], &[]).unwrap();
    let blob = String::from_utf8(run(&["rev-parse", ":a"], &[]).unwrap()).unwrap();
    let oid = blob.trim_end();
    assert_eq!(
        run(&["cat-file", "--batch", "-z"], b"\0:a\0\0:absent\0").unwrap(),
        format!("{oid} blob 3\na\0b\n:absent missing\n").as_bytes()
    );
    assert_eq!(
        run(&["cat-file", "--batch-check"], b"\n:a\n:absent").unwrap(),
        format!("{oid} blob 3\n:absent missing\n").as_bytes()
    );
    assert_eq!(
        run(
            &["cat-file", "--batch-check=%(objectname) %(objecttype)"],
            b":a"
        )
        .unwrap(),
        format!("{oid} blob\n").as_bytes()
    );
    assert!(run(&["cat-file", "--batch", "-x"], b":a").is_err());
    assert!(run(&["cat-file", "--batch"], b":a\n\xff").is_err());
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn transfer_targets_keep_ref_updates_conditional_on_lease_and_ancestry() {
    let local = tempfile::tempdir().unwrap();
    let origin = tempfile::tempdir().unwrap();
    let run = |dir: &std::path::Path, args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(dir.into(), &argv, &[])
    };
    let remote = |args: &[&str]| run(origin.path(), args);
    let here = |args: &[&str]| run(local.path(), args);
    remote(&["init", "--initial-branch=dev"]).unwrap();
    remote(&["commit", "-m", "first"]).unwrap();
    let base = String::from_utf8(remote(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    assert_eq!(
        remote(&["rev-parse", "HEAD", "--git-path"]),
        Err("missing fixture Git path".into())
    );
    let shallow = remote(&["rev-parse", "--git-path", "shallow", "HEAD"]).unwrap();
    assert!(shallow.ends_with(format!("/shallow\n{base}").as_bytes()));
    assert!(remote(&["rev-parse", "--git-path", "HEAD"]).is_err());
    here(&["init"]).unwrap();
    here(&["remote", "add", "origin", origin.path().to_str().unwrap()]).unwrap();
    assert_eq!(here(&["fetch"]), Err("missing remote".into()));
    here(&["fetch", "origin"]).unwrap();
    assert_eq!(
        here(&["rev-parse", "refs/remotes/origin/dev"]).unwrap(),
        base.as_bytes()
    );
    remote(&["commit", "-m", "next"]).unwrap();
    let next = String::from_utf8(remote(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    here(&["fetch", "origin", "+dev:refs/heads/copy"]).unwrap();
    assert_eq!(here(&["rev-parse", "copy"]).unwrap(), next.as_bytes());
    assert_eq!(
        here(&["rev-parse", "refs/remotes/origin/dev"]).unwrap(),
        base.as_bytes()
    );
    let spec = format!("{}:dev", base.trim_end());
    assert_eq!(
        here(&["push", "origin", &spec]),
        Err("fixture remote non-fast-forward rejected".into())
    );
    assert_eq!(
        here(&["push", "--force-with-lease=missing", "origin", &spec]),
        Err("missing fixture lease".into())
    );
    assert_eq!(
        here(&[
            "push",
            "--force-with-lease=refs/heads/dev:stale",
            "origin",
            &spec
        ]),
        Err("fixture remote lease rejected".into())
    );
    assert_eq!(remote(&["rev-parse", "HEAD"]).unwrap(), next.as_bytes());
    let lease = format!("--force-with-lease=refs/heads/dev:{}", next.trim_end());
    here(&["push", &lease, "origin", &spec]).unwrap();
    assert_eq!(remote(&["rev-parse", "HEAD"]).unwrap(), base.as_bytes());
    here(&["push", "origin", "copy:refs/heads/saved"]).unwrap();
    assert_eq!(remote(&["rev-parse", "saved"]).unwrap(), next.as_bytes());
    assert_eq!(remote(&["rev-parse", "HEAD"]).unwrap(), base.as_bytes());
    here(&["push", "origin", ":saved"]).unwrap();
    assert_eq!(remote(&["rev-parse", "HEAD"]).unwrap(), base.as_bytes());
    assert!(remote(&["show-ref", "--hash", "refs/heads/saved"]).is_err());
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn clone_modes_keep_selected_heads_checkout_and_depth_distinct() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let run = |path: &std::path::Path, args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(path.into(), &argv, &[])
    };
    run(
        root,
        &["init", "source", "-b", "separate", "--initial-branch=work"],
    )
    .unwrap();
    let source = root.join("source");
    assert_eq!(
        run(&source, &["branch", "--show-current"]).unwrap(),
        b"work\n"
    );
    std::fs::write(source.join("item"), b"base").unwrap();
    run(&source, &["add", "item"]).unwrap();
    run(&source, &["commit", "-m", "first"]).unwrap();
    run(&source, &["branch", "saved"]).unwrap();
    let first = run(&source, &["rev-parse", "HEAD"]).unwrap();
    std::fs::write(source.join("item"), b"tip").unwrap();
    run(&source, &["commit", "-am", "tip"]).unwrap();
    let tip = run(&source, &["rev-parse", "HEAD"]).unwrap();
    let url = format!("file://{}", source.display());
    run(root, &["clone", "-b", "saved", &url, "selected"]).unwrap();
    assert_eq!(std::fs::read(root.join("selected/item")).unwrap(), b"base");
    assert_eq!(
        run(&root.join("selected"), &["rev-parse", "HEAD"]).unwrap(),
        first
    );
    assert_eq!(
        run(
            &root.join("selected"),
            &["rev-parse", "refs/remotes/origin/work"]
        )
        .unwrap(),
        tip
    );
    run(root, &["clone", "--bare", &url, "bare"]).unwrap();
    assert!(!root.join("bare/item").exists());
    assert!(root.join("bare/objects").is_dir());
    assert_eq!(
        run(&root.join("bare"), &["rev-parse", "--is-bare-repository"]).unwrap(),
        b"true\n"
    );
    run(root, &["clone", "--no-checkout", &url, "empty"]).unwrap();
    assert!(!root.join("empty/item").exists());
    assert_eq!(
        run(&root.join("empty"), &["rev-parse", "HEAD"]).unwrap(),
        tip
    );
    run(root, &["clone", "--depth=1", &url, "one"]).unwrap();
    assert_eq!(std::fs::read(root.join("one/.git/shallow")).unwrap(), tip);
    assert_eq!(std::fs::read(root.join("one/item")).unwrap(), b"tip");
    let old = std::str::from_utf8(&first).unwrap().trim_end();
    assert!(run(&root.join("one"), &["cat-file", "-e", old]).is_err());
    assert!(
        run(
            &root.join("one"),
            &["show-ref", "--hash", "refs/remotes/origin/saved"]
        )
        .is_err()
    );
    assert_eq!(
        run(root, &["clone", "--depth", "0", &url, "invalid"]),
        Err("fixture clone depth must be positive".into())
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn command_effects_preserve_config_tag_bytes_and_file_before_index_order() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.into(), &argv, &[])
    };
    run(&["init"]).unwrap();
    assert_eq!(
        run(&["config", "--get", "user.name"]),
        Err("missing fixture configuration".into())
    );
    run(&["config", "--add", "user.name", "alpha"]).unwrap();
    assert_eq!(run(&["config", "--get", "user.name"]).unwrap(), b"alpha\n");
    run(&["config", "user.name", "beta"]).unwrap();
    assert_eq!(run(&["config", "--get", "user.name"]).unwrap(), b"beta\n");
    std::fs::write(root.join("a"), b"original").unwrap();
    run(&["add", "a"]).unwrap();
    run(&["commit", "-m", "init"]).unwrap();
    let head = String::from_utf8(run(&["rev-parse", "HEAD"]).unwrap()).unwrap();
    run(&["tag", "-a", "v1", "-m", "notes", "HEAD"]).unwrap();
    assert_eq!(
        run(&["cat-file", "-p", "refs/tags/v1"]).unwrap(),
        format!("object {head}type commit\ntag v1\n\nnotes\n").as_bytes()
    );
    std::fs::write(root.join("a"), b"change").unwrap();
    assert_eq!(
        run(&["restore", "--", "a", "missing"]),
        Err("missing restore fixture path".into())
    );
    assert_eq!(std::fs::read(root.join("a")).unwrap(), b"original");
    run(&["mv", "a", "b"]).unwrap();
    assert_eq!(run(&["ls-files"]).unwrap(), b"b\n");
    assert_eq!(std::fs::read(root.join("b")).unwrap(), b"original");
    run(&["rm", "b"]).unwrap();
    assert!(!root.join("b").exists());
    assert!(run(&["ls-files"]).unwrap().is_empty());
    std::fs::write(root.join("outside"), b"untouched").unwrap();
    assert_eq!(
        run(&["mv", "outside", "renamed"]),
        Err("missing fixture mv path".into())
    );
    assert!(!root.join("outside").exists());
    assert_eq!(std::fs::read(root.join("renamed")).unwrap(), b"untouched");
    assert!(run(&["ls-files"]).unwrap().is_empty());
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn failed_commands_leave_the_persisted_ref_unchanged() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        git::run(root.path().into(), &argv, &[])
    };
    assert_eq!(
        run(&["clone", "--depth"]),
        Err("missing clone depth".into())
    );
    assert_eq!(
        run(&["clone", "--branch"]),
        Err("missing clone branch".into())
    );
    run(&["init", "--initial-branch=work"]).unwrap();
    run(&["commit", "-m", "root"]).unwrap();
    let before = run(&["rev-parse", "HEAD"]).unwrap();
    assert_eq!(
        run(&["update-ref", "-d", "HEAD", "stale"]),
        Err("fixture update-ref compare failed".into())
    );
    assert_eq!(
        run(&["merge", "--ff-only", "unknown"]),
        Err("fixture merge is not fast-forward".into())
    );
    assert_eq!(
        run(&["rev-parse", "--git-path"]),
        Err("missing fixture Git path".into())
    );
    assert_eq!(
        run(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "HEAD"]).unwrap(),
        b"work\n"
    );
    assert_eq!(
        run(&["show-ref", "--hash", "refs/heads/work"]).unwrap(),
        before
    );
    assert_eq!(run(&["rev-parse", "HEAD"]).unwrap(), before);
    run(&["remote", "add", "upstream", "local"]).unwrap();
    assert_eq!(run(&["remote", "get-url", "upstream"]).unwrap(), b"local\n");
    assert!(run(&["remote", "get-url", "--all", "upstream"]).is_err());
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn version_cli_writes_complete_output_to_pipe() {
    let output = std::process::Command::new(env!("CHRONO_TEST_GIT_BIN"))
        .arg("--version")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, b"git version fixture\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn version_cli_reports_closed_stdout_pipe() {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let output = std::process::Command::new(env!("CHRONO_TEST_GIT_BIN"))
        .arg("--version")
        .stdout(writer)
        .output()
        .unwrap();

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(93), "{stderr}");
    assert!(stderr.starts_with("write stdout: Broken pipe"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn shallow_history_cli_preserves_objects_parent_headers_and_fetch_head() {
    use std::{fs, path::Path, process::Command, time};

    let directory = tempfile::tempdir().unwrap();
    let remote = directory.path().join("remote");
    let local = directory.path().join("local");
    fs::create_dir(&remote).unwrap();
    let git = |at: &Path, args: &[&str]| {
        Command::new(env!("CHRONO_TEST_GIT_BIN"))
            .current_dir(at)
            .args(args)
            .output()
            .unwrap()
    };
    let ok = |at: &Path, args: &[&str]| {
        let result = git(at, args);
        assert_eq!(result.status.code(), Some(0), "{args:?}: {result:?}");
        assert!(result.stderr.is_empty(), "{args:?}: {result:?}");
        result.stdout
    };
    let oid = |at: &Path| {
        String::from_utf8(ok(at, &["rev-parse", "HEAD"]))
            .unwrap()
            .trim_end()
            .to_owned()
    };
    ok(&remote, &["init", "-q", "-b", "dev"]);
    for (name, value) in [("base", "old"), ("middle", "shared"), ("tip", "new")] {
        fs::write(remote.join(name), value).unwrap();
        ok(&remote, &["add", name]);
        ok(&remote, &["commit", "-qm", name]);
    }
    let tip = oid(&remote);
    let parent = |name: &str| {
        String::from_utf8(ok(&remote, &["rev-parse", name]))
            .unwrap()
            .trim_end()
            .to_owned()
    };
    let middle = parent("HEAD~1");
    let base = parent("HEAD~2");
    assert_eq!(
        ok(
            directory.path(),
            &[
                "clone",
                "--no-checkout",
                "--depth=2",
                remote.to_str().unwrap(),
                "local",
            ]
        ),
        b""
    );
    let metadata = local.join(".git");
    let shallow = metadata.join("shallow");
    let fetched = metadata.join("FETCH_HEAD");
    assert_eq!(
        fs::read(&shallow).unwrap(),
        format!("{middle}\n").as_bytes()
    );
    assert_eq!(oid(&local), tip);
    let base_query = format!("{base}^{{commit}}");
    let missing = git(&local, &["cat-file", "-e", &base_query]);
    assert_eq!(missing.status.code(), Some(93), "{missing:?}");
    assert!(missing.stdout.is_empty(), "{missing:?}");
    assert!(!missing.stderr.is_empty(), "{missing:?}");
    let middle_bytes = ok(&local, &["cat-file", "-p", &middle]);
    assert_eq!(middle_bytes, ok(&remote, &["cat-file", "commit", &middle]));
    assert!(
        middle_bytes
            .split(|byte| *byte == b'\n')
            .any(|line| line == format!("parent {base}").as_bytes())
    );
    assert_eq!(ok(&local, &["cat-file", "-t", &middle]), b"commit\n");
    assert_eq!(ok(&local, &["rev-list", "--count", "HEAD"]), b"2\n");
    assert_eq!(
        ok(&local, &["rev-list", "--parents", "HEAD"]),
        format!("{tip} {middle}\n{middle}\n").as_bytes()
    );

    let existing = metadata.join("objects").join(&middle);
    let original_time = time::UNIX_EPOCH + time::Duration::from_secs(100);
    fs::File::options()
        .write(true)
        .open(&existing)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(original_time))
        .unwrap();
    assert_eq!(ok(&local, &["fetch", "origin", &base]), b"");
    assert_eq!(fs::read(&fetched).unwrap(), format!("{base}\n").as_bytes());
    assert_eq!(ok(&local, &["cat-file", "-e", &base_query]), b"");
    assert_eq!(ok(&local, &["rev-list", "--count", "HEAD"]), b"2\n");
    assert_eq!(
        fs::read(&shallow).unwrap(),
        format!("{middle}\n").as_bytes()
    );

    let invalid = git(&local, &["fetch", "--depth=0", "origin", "missing"]);
    assert_eq!(invalid.status.code(), Some(93), "{invalid:?}");
    assert!(invalid.stdout.is_empty(), "{invalid:?}");
    assert_eq!(invalid.stderr, b"missing fixture commit missing\n");
    assert_eq!(fs::read(&fetched).unwrap(), format!("{base}\n").as_bytes());
    assert_eq!(ok(&local, &["fetch", "--unshallow", "origin", "dev"]), b"");
    assert_eq!(fs::read(&fetched).unwrap(), format!("{tip}\n").as_bytes());
    assert!(!shallow.exists());
    assert_eq!(
        ok(&local, &["rev-list", "--parents", "FETCH_HEAD"]),
        format!("{tip} {middle}\n{middle} {base}\n{base}\n").as_bytes()
    );
    assert_eq!(fs::read(&existing).unwrap(), middle_bytes);
    assert_eq!(
        fs::metadata(existing).unwrap().modified().unwrap(),
        original_time
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn porcelain_cli_preserves_column_order_and_delimiters() {
    use std::{fs, os::unix::fs::PermissionsExt, process::Command};

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let git = |args: &[&str]| {
        let output = Command::new(env!("CHRONO_TEST_GIT_BIN"))
            .current_dir(root)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
        output.stdout
    };
    git(&["init", "-q", "-b", "dev"]);
    fs::write(root.join(".gitignore"), "*.ignored\n").unwrap();
    for path in ["both.ignored", "dropped", "staged-mode", "working-mode"] {
        fs::write(root.join(path), b"base").unwrap();
        fs::set_permissions(root.join(path), fs::Permissions::from_mode(0o644)).unwrap();
    }
    git(&["add", "."]);
    git(&["add", "-f", "both.ignored"]);
    git(&["commit", "-qm", "base"]);
    assert_eq!(git(&["status", "--porcelain", "-z"]), b"");

    fs::write(root.join("both.ignored"), b"staged").unwrap();
    git(&["add", "-f", "both.ignored"]);
    fs::write(root.join("both.ignored"), b"working").unwrap();
    git(&["update-index", "--force-remove", "dropped"]);
    git(&["update-index", "--chmod=+x", "staged-mode"]);
    fs::set_permissions(root.join("working-mode"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(root.join("untracked"), b"visible").unwrap();
    fs::write(root.join("new.ignored"), b"hidden").unwrap();
    assert_eq!(
        git(&["status", "--porcelain=v1", "-z"]),
        b"MM both.ignored\0D  dropped\0MM staged-mode\0 M working-mode\0?? untracked\0"
    );
    git(&["config", "core.filemode", "false"]);
    assert_eq!(
        git(&["status", "--porcelain"]),
        b"MM both.ignored\nD  dropped\nM  staged-mode\n?? untracked\n"
    );
    fs::remove_file(root.join("untracked")).unwrap();
    assert_eq!(
        git(&["status", "--short", "--ignored", "-z"]),
        b"MM both.ignored\0D  dropped\0M  staged-mode\0!! new.ignored\0"
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn caller_wire_keeps_compare_first_and_batch_bytes() {
    use std::{
        fs,
        io::Write,
        process::{Command, Stdio},
    };

    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    let call = |args: &[&str], input: &[u8]| {
        let mut child = Command::new(env!("CHRONO_TEST_GIT_BIN"))
            .current_dir(root)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    };
    let ok = |args: &[&str], input: &[u8]| {
        let output = call(args, input);
        assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
        output.stdout
    };
    ok(&["init", "-q", "-b", "dev"], b"");
    fs::write(root.join("payload"), b"a\0b\n").unwrap();
    ok(&["add", "."], b"");
    ok(&["commit", "-qm", "base"], b"");
    let head = ok(&["rev-parse", "HEAD"], b"");
    let base = String::from_utf8(head).unwrap();
    ok(&["commit", "--allow-empty", "-qm", "child"], b"");
    let head = ok(&["rev-parse", "HEAD"], b"");
    let child = std::str::from_utf8(&head).unwrap().trim_end();
    let base = base.trim_end();
    assert_eq!(
        ok(&["rev-parse", "HEAD^"], b""),
        format!("{base}\n").as_bytes()
    );
    ok(&["replace", child, base], b"");
    let overlay = ok(&["cat-file", "-p", child], b"");
    let physical = ok(&["--no-replace-objects", "cat-file", "-p", child], b"");
    assert!(
        !String::from_utf8(overlay)
            .unwrap()
            .lines()
            .any(|line| line.starts_with("parent "))
    );
    assert!(
        String::from_utf8(physical)
            .unwrap()
            .lines()
            .any(|line| line == format!("parent {base}"))
    );
    let stale = call(
        &["update-ref", "refs/heads/dev", "bad-new", "stale-old"],
        b"",
    );
    assert_eq!(stale.status.code(), Some(93), "{stale:?}");
    assert!(stale.stdout.is_empty(), "{stale:?}");
    assert_eq!(stale.stderr, b"fixture update-ref compare failed\n");
    assert_eq!(
        ok(&["--no-replace-objects", "rev-parse", "HEAD"], b""),
        head
    );

    let oid = ok(&["rev-parse", "HEAD:payload"], b"");
    let oid = std::str::from_utf8(&oid).unwrap().trim_end();
    let expected = format!("{oid} blob 4\na\0b\n\nHEAD:missing missing\n");
    assert_eq!(
        ok(
            &["cat-file", "--batch", "-z"],
            b"HEAD:payload\0HEAD:missing\0"
        ),
        expected.as_bytes(),
    );
    assert_eq!(
        ok(&["cat-file", "--batch-check"], b"HEAD:payload\n"),
        format!("{oid} blob 4\n").as_bytes(),
    );
    assert_eq!(
        ok(
            &["cat-file", "--batch-check=%(objectname) %(objecttype)"],
            b"HEAD:payload\n"
        ),
        format!("{oid} blob\n").as_bytes(),
    );
}

verus! {
fn expect(actual:bool) requires actual, { if !actual {panic!();} }

const DIRECTORY: [u8; 3] = [97, 47, 47];
const DIRECTORY_CHILD: [u8; 3] = [97, 47, 98];
const DIRECTORY_PREFIX: [u8; 2] = [97, 47];

#[cfg_attr(not(verus_keep_ghost), test)]
fn runner_command_independent_boundaries() {
    proof {
        reveal_strlit("");
        reveal_strlit("HEAD");
        reveal_strlit("refs/heads/dev");
        reveal_strlit("caller");
        reveal_strlit("initializing");
        reveal_strlit("--batch");
        reveal_strlit("--batch-check");
        reveal_strlit("--batch-check=%(objectname) %(objecttype)");
        assert("--batch"@.len() != "--batch-check=%(objectname) %(objecttype)"@.len());
        assert("--batch-check"@.len() != "--batch-check=%(objectname) %(objecttype)"@.len());
        assert("--batch-check"@.len() != "--batch"@.len());
    }
    expect(git::ref_compare_allows(&[97], None));
    expect(git::ref_compare_allows(&[97], Some(&[97])));
    expect(!git::ref_compare_allows(&[97], Some(&[98])));
    expect(git::ref_compare_allows(&[], Some(&[48])));
    expect(!git::ref_compare_allows(&[], Some(&[48, 98])));
    let branch = git::ref_update_target("HEAD", "refs/heads/dev", false);
    expect(branch == "refs/heads/dev");
    let detached = git::ref_update_target("HEAD", "refs/heads/dev", true);
    expect(detached == "HEAD");
    expect(git::push_tip_to_check(true, Some(1u32)).is_none());
    expect(git::push_tip_to_check(false, None::<u32>).is_none());
    expect(git::push_tip_to_check(false, Some(1u32)) == Some(1u32));
    expect(git::push_accepts_ancestry(None));
    expect(git::push_accepts_ancestry(Some(true)));
    expect(!git::push_accepts_ancestry(Some(false)));

    let donor = git::worktree_add_effect(true, false, None);
    expect(!donor.0 && donor.1.is_none());
    let checkout = git::worktree_add_effect(false, true, Some("caller"));
    expect(checkout.0);
    match checkout.1 {
        Some(reason) => expect(reason == "caller"),
        None => expect(false),
    }
    let locked_donor = git::worktree_add_effect(true, true, None);
    expect(!locked_donor.0);
    match locked_donor.1 {
        Some(reason) => expect(reason == "initializing"),
        None => expect(false),
    }
    expect(git::worktree_removal(true).is_err());
    expect(git::worktree_removal(false).is_ok());

    let overlay = git::commit_object_oid("HEAD", Some("refs/heads/dev"), true);
    expect(overlay == "refs/heads/dev");
    let physical = git::commit_object_oid("HEAD", Some("refs/heads/dev"), false);
    expect(physical == "HEAD");
    expect(!git::save_index(false, 0));
    expect(git::save_index(true, 0));
    expect(git::save_index(false, 1));
    expect(!git::append_reflog(&[], &[97], true));
    expect(!git::append_reflog(&[97], &[97], false));
    expect(git::append_reflog(&[97], &[97], true));
    expect(git::append_reflog(&[98], &[97], false));
    expect(git::parent_slot(0) == 0 && git::parent_slot(1) == 0 && git::parent_slot(2) == 1);

    use git::BatchRecord::*;
    expect(matches!(git::batch_record("--batch", false), Missing));
    expect(matches!(git::batch_record("--batch", true), Content));
    expect(matches!(git::batch_record("--batch-check", true), Size));
    expect(matches!(git::batch_record("--batch-check=%(objectname) %(objecttype)", true), Type));
    expect(git::batch_query_separator(false) == 10 && git::batch_query_separator(true) == 0);

    let sibling = [97, 98];
    expect(git::literal_path(&DIRECTORY_CHILD, &DIRECTORY_CHILD));
    proof {
        assert(git::after_last_non_slash(DIRECTORY@, 0, 3) == 1) by (compute);
        assert(DIRECTORY_CHILD@.take(1) =~= DIRECTORY@.take(1)) by (compute);
        assert(DIRECTORY_CHILD@[1] == 47) by (compute);
        assert(DIRECTORY_CHILD@.take(2) =~= DIRECTORY_PREFIX@) by (compute);
    }
    expect(git::literal_path(&DIRECTORY_CHILD, &DIRECTORY));
    expect(!git::literal_path(&sibling, &DIRECTORY));
    expect(git::literal_prefix(&DIRECTORY_CHILD, &DIRECTORY_PREFIX));
    expect(!git::literal_prefix(&sibling, &DIRECTORY_PREFIX));
    expect(git::untracked_directory(false));
    expect(!git::untracked_directory(true));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn shallow_history_independent_boundaries() {
    let interior = git::depth_step(Some(2), 1, true);
    expect(interior.0 && !interior.1);
    let boundary = git::depth_step(Some(2), 2, true);
    expect(!boundary.0 && boundary.1);
    let root_at_limit = git::depth_step(Some(2), 2, false);
    expect(!root_at_limit.0 && !root_at_limit.1);
    let unlimited = git::depth_step(None, 2, true);
    expect(unlimited.0 && !unlimited.1);

    let mut physical = Vec::<u64>::new();
    physical.push(42);
    expect(git::revision_parents(true, Some(&physical)).is_none());
    match git::revision_parents(false, Some(&physical)) {
        Some(visible) => expect(visible.len() == 1 && visible[0] == 42),
        None => expect(false),
    }
    expect(physical.len() == 1 && physical[0] == 42);

    let acquire = git::fetch_shallow_effect(false, true, false);
    expect(!acquire.0 && acquire.1);
    let empty = git::fetch_shallow_effect(false, true, true);
    expect(!empty.0 && !empty.1);
    let fetch_ancestor = git::fetch_shallow_effect(false, false, true);
    expect(!fetch_ancestor.0 && !fetch_ancestor.1);
    let unshallow = git::fetch_shallow_effect(true, false, true);
    expect(unshallow.0 && !unshallow.1);
    let depth_with_unshallow = git::fetch_shallow_effect(true, true, false);
    expect(depth_with_unshallow.0 && depth_with_unshallow.1);
    expect(git::fetch_object_destination(Some((7u64, false))) == Some(7u64));
    expect(git::fetch_object_destination(Some((7u64, true))).is_none());
    expect(git::fetch_object_destination::<u64>(None).is_none());

    proof {
        reveal_strlit("-e");
        reveal_strlit("-t");
        reveal_strlit("-p");
        reveal_strlit("blob");
        reveal_strlit("commit");
        assert("-e"@[1] != "-t"@[1]);
        assert("-e"@[1] != "-p"@[1]);
        assert("-t"@[1] != "-p"@[1]);
        assert("commit"@.len() != "blob"@.len());
        assert("commit"@.len() != "-e"@.len());
        assert("commit"@.len() != "-t"@.len());
        assert("commit"@.len() != "-p"@.len());
    }
    expect(matches!(git::cat_file_output("-e", "commit"), Some(git::CatFileOutput::Silent)));
    expect(matches!(git::cat_file_output("-t", "commit"), Some(git::CatFileOutput::Kind)));
    expect(matches!(git::cat_file_output("-p", "commit"), Some(git::CatFileOutput::Bytes)));
    expect(matches!(git::cat_file_output("commit", "commit"), Some(git::CatFileOutput::Bytes)));
    expect(git::cat_file_output("commit", "blob").is_none());
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn ordinary_model_errors_preserve_the_callers_exit_status() {
    proof {
        reveal_strlit("fixture hook exit:"); vstd::string::is_ascii_spec_bytes("fixture hook exit:");
        reveal_strlit("fixture hook exit:42"); vstd::string::is_ascii_spec_bytes("fixture hook exit:42");
        reveal_strlit("fixture hook exit"); vstd::string::is_ascii_spec_bytes("fixture hook exit");
        reveal_strlit("fixture hook exitx42"); vstd::string::is_ascii_spec_bytes("fixture hook exitx42");
        reveal_strlit("fixture apply conflict");
        reveal_strlit("fixture remote lease rejected");
        reveal_strlit("missing fixture reference");
        reveal_strlit("not a fixture ancestor");
        reveal_strlit("not a symbolic fixture ref");
        reveal_strlit("missing remote fixture reference");
        reveal_strlit("fixture hook exit:oops");
        reveal_strlit("missing fixture reference ");
        reveal_strlit("unhandled");
        assert("fixture remote lease rejected"@.len() != "fixture apply conflict"@.len());
        assert("missing fixture reference"@.len() != "fixture apply conflict"@.len());
        assert("missing fixture reference"@.len() != "fixture remote lease rejected"@.len());
        assert("not a fixture ancestor"@[0] != "fixture apply conflict"@[0]);
        assert("not a fixture ancestor"@.len() != "fixture remote lease rejected"@.len());
        assert("not a fixture ancestor"@.len() != "missing fixture reference"@.len());
        assert("not a symbolic fixture ref"@.len() != "fixture apply conflict"@.len());
        assert("not a symbolic fixture ref"@.len() != "fixture remote lease rejected"@.len());
        assert("not a symbolic fixture ref"@.len() != "missing fixture reference"@.len());
        assert("not a symbolic fixture ref"@.len() != "not a fixture ancestor"@.len());
        assert("missing remote fixture reference"@.len() != "fixture apply conflict"@.len());
        assert("missing remote fixture reference"@.len() != "fixture remote lease rejected"@.len());
        assert("missing remote fixture reference"@.len() != "missing fixture reference"@.len());
        assert("missing remote fixture reference"@.len() != "not a fixture ancestor"@.len());
        assert("missing remote fixture reference"@.len() != "not a symbolic fixture ref"@.len());
        assert("fixture hook exit:oops"@[8] != "fixture apply conflict"@[8]);
        assert("fixture hook exit:oops"@.len() != "fixture remote lease rejected"@.len());
        assert("fixture hook exit:oops"@.len() != "missing fixture reference"@.len());
        assert("fixture hook exit:oops"@[0] != "not a fixture ancestor"@[0]);
        assert("fixture hook exit:oops"@.len() != "not a symbolic fixture ref"@.len());
        assert("fixture hook exit:oops"@.len() != "missing remote fixture reference"@.len());
        assert("missing fixture reference "@.len() != "fixture apply conflict"@.len());
        assert("missing fixture reference "@.len() != "fixture remote lease rejected"@.len());
        assert("missing fixture reference "@.len() != "missing fixture reference"@.len());
        assert("missing fixture reference "@.len() != "not a fixture ancestor"@.len());
        assert("missing fixture reference "@[0] != "not a symbolic fixture ref"@[0]);
        assert("missing fixture reference "@.len() != "missing remote fixture reference"@.len());
        assert("unhandled"@.len() != "fixture apply conflict"@.len());
        assert("unhandled"@.len() != "fixture remote lease rejected"@.len());
        assert("unhandled"@.len() != "missing fixture reference"@.len());
        assert("unhandled"@.len() != "not a fixture ancestor"@.len());
        assert("unhandled"@.len() != "not a symbolic fixture ref"@.len());
        assert("unhandled"@.len() != "missing remote fixture reference"@.len());
    }
    let full = "fixture hook exit:42".as_bytes();
    proof {
        use vstd::string::StringSliceAdditionalSpecFns;
        assert(full@.take(18) =~= "fixture hook exit:".spec_bytes());
        assert("fixture hook exitx42".spec_bytes()[17] != "fixture hook exit:".spec_bytes()[17]);
    }
    let candidate = git::hook_exit_suffix(full);
    match candidate { Some(bytes) => { expect(bytes.len() == 2 && bytes[0] == 52 && bytes[1] == 50); }, None => { expect(false); }, }
    expect(git::hook_exit_suffix("fixture hook exit".as_bytes()).is_none());
    expect(git::hook_exit_suffix("fixture hook exitx42".as_bytes()).is_none());
    expect(git::model_error_exit("fixture apply conflict", None) == 1);
    expect(git::model_error_exit("fixture remote lease rejected", None) == 1);
    expect(git::model_error_exit("missing fixture reference", None) == 1);
    expect(git::model_error_exit("not a fixture ancestor", None) == 1);
    expect(git::model_error_exit("not a symbolic fixture ref", None) == 1);
    expect(git::model_error_exit("missing remote fixture reference", None) == 2);
    expect(git::model_error_exit("fixture hook exit:oops", None) == 93);
    expect(git::model_error_exit("missing fixture reference ", None) == 93);
    expect(git::model_error_exit("unhandled", None) == 93);
    expect(git::model_error_exit("fixture hook exit:42", Some(42)) == 42);
    expect(git::model_error_exit("fixture hook exit:0", Some(0)) == 0);
    expect(git::model_error_exit("fixture hook exit:-1", Some(-1)) == -1);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn known_git_command_independent_boundaries() {
    proof {
        reveal_strlit("tag"); reveal_strlit("apply");
        reveal_strlit("--version"); reveal_strlit("check-ref-format"); reveal_strlit("init"); reveal_strlit("clone"); reveal_strlit("add"); reveal_strlit("commit"); reveal_strlit("commit-tree"); reveal_strlit("rev-parse"); reveal_strlit("show"); reveal_strlit("ls-tree"); reveal_strlit("cat-file"); reveal_strlit("ls-files"); reveal_strlit("config"); reveal_strlit("diff"); reveal_strlit("update-index"); reveal_strlit("update-ref"); reveal_strlit("reset"); reveal_strlit("restore"); reveal_strlit("checkout"); reveal_strlit("switch"); reveal_strlit("status"); reveal_strlit("symbolic-ref"); reveal_strlit("branch"); reveal_strlit("show-ref"); reveal_strlit("for-each-ref"); reveal_strlit("remote"); reveal_strlit("ls-remote"); reveal_strlit("push"); reveal_strlit("fetch"); reveal_strlit("merge-base"); reveal_strlit("rev-list"); reveal_strlit("merge"); reveal_strlit("write-tree"); reveal_strlit("read-tree"); reveal_strlit("mv"); reveal_strlit("rm"); reveal_strlit("replace"); reveal_strlit("reflog"); reveal_strlit("worktree"); reveal_strlit(""); reveal_strlit("unknown command"); reveal_strlit("BUILD");
        assert(""@.len() == 0);
        assert("BUILD"@.len() != "clone"@.len() || "BUILD"@[0] != "clone"@[0]);
        assert("BUILD"@.len() != "reset"@.len() || "BUILD"@[0] != "reset"@[0]);
        assert("BUILD"@.len() != "merge"@.len() || "BUILD"@[0] != "merge"@[0]);
        assert("BUILD"@.len() != "fetch"@.len() || "BUILD"@[0] != "fetch"@[0]);
        assert("unknown command"@.len() != "--version"@.len() || "unknown command"@[0] != "--version"@[0]);
        assert("unknown command"@.len() != "check-ref-format"@.len() || "unknown command"@[0] != "check-ref-format"@[0]);
        assert("unknown command"@.len() != "init"@.len() || "unknown command"@[0] != "init"@[0]);
        assert("unknown command"@.len() != "clone"@.len() || "unknown command"@[0] != "clone"@[0]);
        assert("unknown command"@.len() != "add"@.len() || "unknown command"@[0] != "add"@[0]);
        assert("unknown command"@.len() != "commit"@.len() || "unknown command"@[0] != "commit"@[0]);
        assert("unknown command"@.len() != "commit-tree"@.len() || "unknown command"@[0] != "commit-tree"@[0]);
        assert("unknown command"@.len() != "rev-parse"@.len() || "unknown command"@[0] != "rev-parse"@[0]);
        assert("unknown command"@.len() != "show"@.len() || "unknown command"@[0] != "show"@[0]);
        assert("unknown command"@.len() != "ls-tree"@.len() || "unknown command"@[0] != "ls-tree"@[0]);
        assert("unknown command"@.len() != "cat-file"@.len() || "unknown command"@[0] != "cat-file"@[0]);
        assert("unknown command"@.len() != "ls-files"@.len() || "unknown command"@[0] != "ls-files"@[0]);
        assert("unknown command"@.len() != "config"@.len() || "unknown command"@[0] != "config"@[0]);
        assert("unknown command"@.len() != "diff"@.len() || "unknown command"@[0] != "diff"@[0]);
        assert("unknown command"@.len() != "update-index"@.len() || "unknown command"@[0] != "update-index"@[0]);
        assert("unknown command"@.len() != "update-ref"@.len() || "unknown command"@[0] != "update-ref"@[0]);
        assert("unknown command"@.len() != "reset"@.len() || "unknown command"@[0] != "reset"@[0]);
        assert("unknown command"@.len() != "restore"@.len() || "unknown command"@[0] != "restore"@[0]);
        assert("unknown command"@.len() != "checkout"@.len() || "unknown command"@[0] != "checkout"@[0]);
        assert("unknown command"@.len() != "switch"@.len() || "unknown command"@[0] != "switch"@[0]);
        assert("unknown command"@.len() != "status"@.len() || "unknown command"@[0] != "status"@[0]);
        assert("unknown command"@.len() != "symbolic-ref"@.len() || "unknown command"@[0] != "symbolic-ref"@[0]);
        assert("unknown command"@.len() != "branch"@.len() || "unknown command"@[0] != "branch"@[0]);
        assert("unknown command"@.len() != "show-ref"@.len() || "unknown command"@[0] != "show-ref"@[0]);
        assert("unknown command"@.len() != "for-each-ref"@.len() || "unknown command"@[0] != "for-each-ref"@[0]);
        assert("unknown command"@.len() != "remote"@.len() || "unknown command"@[0] != "remote"@[0]);
        assert("unknown command"@.len() != "ls-remote"@.len() || "unknown command"@[0] != "ls-remote"@[0]);
        assert("unknown command"@.len() != "push"@.len() || "unknown command"@[0] != "push"@[0]);
        assert("unknown command"@.len() != "fetch"@.len() || "unknown command"@[0] != "fetch"@[0]);
        assert("unknown command"@.len() != "merge-base"@.len() || "unknown command"@[0] != "merge-base"@[0]);
        assert("unknown command"@.len() != "rev-list"@.len() || "unknown command"@[0] != "rev-list"@[0]);
        assert("unknown command"@.len() != "merge"@.len() || "unknown command"@[0] != "merge"@[0]);
        assert("unknown command"@.len() != "write-tree"@.len() || "unknown command"@[0] != "write-tree"@[0]);
        assert("unknown command"@.len() != "read-tree"@.len() || "unknown command"@[0] != "read-tree"@[0]);
        assert("unknown command"@.len() != "mv"@.len() || "unknown command"@[0] != "mv"@[0]);
        assert("unknown command"@.len() != "rm"@.len() || "unknown command"@[0] != "rm"@[0]);
        assert("unknown command"@.len() != "replace"@.len() || "unknown command"@[0] != "replace"@[0]);
        assert("unknown command"@.len() != "reflog"@.len() || "unknown command"@[0] != "reflog"@[0]);
        assert("unknown command"@.len() != "worktree"@.len() || "unknown command"@[0] != "worktree"@[0]);
        assert("BUILD"@[0] != "--version"@[0] && "BUILD"@[0] != "check-ref-format"@[0]
            && "BUILD"@[0] != "init"@[0] && "BUILD"@[0] != "clone"@[0]
            && "BUILD"@[0] != "add"@[0] && "BUILD"@[0] != "commit"@[0]
            && "BUILD"@[0] != "commit-tree"@[0] && "BUILD"@[0] != "rev-parse"@[0]
            && "BUILD"@[0] != "show"@[0] && "BUILD"@[0] != "ls-tree"@[0]
            && "BUILD"@[0] != "cat-file"@[0] && "BUILD"@[0] != "ls-files"@[0]
            && "BUILD"@[0] != "config"@[0] && "BUILD"@[0] != "diff"@[0]
            && "BUILD"@[0] != "update-index"@[0] && "BUILD"@[0] != "update-ref"@[0]
            && "BUILD"@[0] != "restore"@[0] && "BUILD"@[0] != "reset"@[0] && "BUILD"@[0] != "checkout"@[0]
            && "BUILD"@[0] != "switch"@[0] && "BUILD"@[0] != "status"@[0]
            && "BUILD"@[0] != "symbolic-ref"@[0] && "BUILD"@[0] != "branch"@[0]
            && "BUILD"@[0] != "show-ref"@[0] && "BUILD"@[0] != "for-each-ref"@[0]
            && "BUILD"@[0] != "remote"@[0] && "BUILD"@[0] != "ls-remote"@[0]
            && "BUILD"@[0] != "push"@[0] && "BUILD"@[0] != "fetch"@[0]
            && "BUILD"@[0] != "merge-base"@[0] && "BUILD"@[0] != "rev-list"@[0]
            && "BUILD"@[0] != "merge"@[0] && "BUILD"@[0] != "write-tree"@[0]
            && "BUILD"@[0] != "read-tree"@[0] && "BUILD"@[0] != "mv"@[0]
            && "BUILD"@[0] != "rm"@[0] && "BUILD"@[0] != "replace"@[0]
            && "BUILD"@[0] != "reflog"@[0] && "BUILD"@[0] != "worktree"@[0]);
    }
    expect(git::known_git_command("--version"));
    expect(git::known_git_command("worktree"));
    expect(git::known_git_command("tag"));
    expect(git::known_git_command("apply"));
    expect(git::known_git_command("restore"));
    expect(!git::known_git_command(""));
    expect(!git::known_git_command("unknown command"));
    expect(!git::known_git_command("BUILD"));
}
// "#x\n\n//a/\r\n*.c\nb\r" includes a CRLF and a final literal CR.
const RULES: [u8; 16] = [35, 120, 10, 10, 47, 47, 97, 47, 13, 10, 42, 46, 99, 10, 98, 13];
const INSIDE: [u8; 3] = [97, 47, 120];
const EXACT: [u8; 1] = [97];
const EXTENSION: [u8; 3] = [113, 46, 99];
const COMMENT: [u8; 1] = [120];
const FINAL_CR: [u8; 2] = [98, 13];
const BARE: [u8; 1] = [98];

#[cfg_attr(not(verus_keep_ghost), test)]
fn finite_ignore_patterns_and_line_boundaries() {
    proof {
        assert(git::ignored_from(RULES@, INSIDE@, 0)) by (compute);
        assert(git::ignored_from(RULES@, EXACT@, 0)) by (compute);
        assert(git::ignored_from(RULES@, EXTENSION@, 0)) by (compute);
        assert(!git::ignored_from(RULES@, COMMENT@, 0)) by (compute);
        assert(git::ignored_from(RULES@, FINAL_CR@, 0)) by (compute);
        assert(!git::ignored_from(RULES@, BARE@, 0)) by (compute);
    }
    expect(git::ignored_text(&RULES, &INSIDE));
    expect(git::ignored_text(&RULES, &EXACT));
    expect(git::ignored_text(&RULES, &EXTENSION));
    expect(!git::ignored_text(&RULES, &COMMENT));
    expect(git::ignored_text(&RULES, &FINAL_CR));
    expect(!git::ignored_text(&RULES, &BARE));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn diff_reads_the_index_even_when_the_worktree_is_hidden() {
    use git::DiffSource::*;
    proof { reveal_strlit("h"); reveal_strlit("S"); reveal_strlit("H");
        assert("H"@[0] != "h"@[0] && "H"@[0] != "S"@[0]);
    }
    expect(matches!(git::diff_source(true, Some("h")), Index));
    expect(matches!(git::diff_source(true, Some("S")), Index));
    expect(matches!(git::diff_source(false, Some("h")), Hidden));
    expect(matches!(git::diff_source(false, Some("S")), Hidden));
    expect(matches!(git::diff_source(false, Some("H")), Worktree));
    expect(matches!(git::diff_source(false, None), Worktree));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn diff_compares_contents_types_and_presence() {
    proof {
        reveal_strlit("120000"); reveal_strlit("100644"); reveal_strlit("100755");
        reveal_strlit("x"); reveal_strlit("y");
        assert("x"@[0] != "y"@[0]);
        assert("120000"@[1] != "100644"@[1] && "120000"@[1] != "100755"@[1]);
        assert("100644"@[3] != "100755"@[3]);
    }
    let link = Some(("120000", "x"));
    let file = Some(("100644", "x"));
    let executable = Some(("100755", "x"));
    let edited = Some(("100644", "y"));
    expect(!git::diff_entry_changed(None, None, false, false, false));
    expect(git::diff_entry_changed(file, None, false, false, false));
    expect(git::diff_entry_changed(None, file, true, false, false));
    expect(!git::diff_entry_changed(file, file, true, true, true));
    expect(git::diff_entry_changed(file, edited, false, false, false));
    expect(git::diff_entry_changed(link, edited, false, false, true));
    expect(!git::diff_entry_changed(link, file, false, false, true));
    expect(git::diff_entry_changed(link, file, true, false, true));
    expect(git::diff_entry_changed(link, file, false, true, true));
    expect(git::diff_entry_changed(file, link, false, false, true));
    expect(git::diff_entry_changed(link, executable, false, false, true));
    expect(git::diff_entry_changed(file, executable, false, false, true));
    expect(!git::diff_entry_changed(file, executable, false, true, false));
}

fn expect_status(actual: Option<(u8, u8)>, first: u8, second: u8)
    requires actual == Some((first, second)),
{
    match actual {
        Some((left, right)) => expect(left == first && right == second),
        None => panic!(),
    }
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn porcelain_selects_tracked_and_untracked_records_independently() {
    proof {
        reveal_strlit("100644"); reveal_strlit("100755"); reveal_strlit("120000");
        reveal_strlit("x"); reveal_strlit("y"); reveal_strlit("z");
        reveal_strlit("false"); reveal_strlit("False");
        assert("x"@[0] != "y"@[0] && "y"@[0] != "z"@[0]);
        assert("100644"@[3] != "100755"@[3]);
        assert("120000"@[1] != "100644"@[1]);
        assert("false"@[0] != "False"@[0]);
    }
    let head = Some(("100644", "x"));
    let index = Some(("100644", "y"));
    let working = Some(("100644", "z"));
    let executable = Some(("100755", "x"));
    let symlink = Some(("120000", "x"));

    expect(git::status_tracked(None, None, working, None).is_none());
    expect(git::status_tracked(head, head, head, None).is_none());
    expect_status(git::status_tracked(head, index, working, Some("false")), 'M' as u8, 'M' as u8);
    expect_status(git::status_tracked(None, index, None, None), 'A' as u8, 'D' as u8);
    expect_status(git::status_tracked(head, None, working, None), 'D' as u8, ' ' as u8);
    expect_status(git::status_tracked(head, executable, head, Some("false")), 'M' as u8, ' ' as u8);
    expect_status(git::status_tracked(head, head, executable, Some("False")), ' ' as u8, 'M' as u8);
    expect_status(git::status_tracked(symlink, symlink, head, None), ' ' as u8, 'M' as u8);
    expect(git::status_tracked(head, head, executable, Some("false")).is_none());

    expect(git::status_untracked(true, true, true).is_none());
    expect(git::status_untracked(true, false, false).is_none());
    expect(git::status_untracked(false, true, false).is_none());
    expect_status(git::status_untracked(false, true, true), '!' as u8, '!' as u8);
    expect_status(git::status_untracked(false, false, false), '?' as u8, '?' as u8);
    expect_status(git::status_untracked(false, false, true), '?' as u8, '?' as u8);
    expect(git::status_terminator(true) == 0);
    expect(git::status_terminator(false) == 10);
}

const MIXED_BYTES: [u8; 9] = [13, 13, 10, 0, 255, 10, 13, 10, 13];
const NORMALIZED: [u8; 7] = [13, 10, 0, 255, 10, 10, 13];

#[cfg_attr(not(verus_keep_ghost), test)]
fn text_diff_preserves_every_byte_except_a_cr_before_lf() {
    proof {
        assert(git::normalized_prefix(MIXED_BYTES@, 9) == NORMALIZED@) by (compute);
    }
    let result = git::normalize_text(&MIXED_BYTES);
    expect(result.len() == 7);
    let mut i = 0;
    while i < result.len()
        invariant result@ == NORMALIZED@, i <= result.len(),
        decreases result.len() - i,
    {
        expect(result[i] == NORMALIZED[i]);
        i += 1;
    }
    expect(git::normalize_text(&[]).is_empty());
}

}

#[cfg(not(verus_keep_ghost))]
#[test]
fn dispatch_rejects_unknown_commands_before_opening_a_repository() {
    let directory = tempfile::tempdir().unwrap();
    let run = |command: &str| git::run(directory.path().to_path_buf(), &[command.to_owned()], &[]);
    assert_eq!(run("--version").unwrap(), b"git version fixture\n");
    assert_eq!(
        run("BUILD").unwrap_err(),
        "unhandled Git fixture command: [\"BUILD\"]"
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn diff_reads_staged_entries_even_when_worktree_comparisons_are_hidden() {
    use std::{fs, os::unix::fs::symlink, process::Command};

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let run = |args: &[&str]| {
        let output = Command::new(env!("CHRONO_TEST_GIT_BIN"))
            .current_dir(root)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
        output.stdout
    };
    run(&["init", "-q", "-b", "dev"]);
    symlink("target", root.join("alias")).unwrap();
    fs::write(root.join("payload"), [13, 13, 10, 0, 255, 13]).unwrap();
    fs::write(root.join(".gitattributes"), "payload text\n").unwrap();
    run(&["add", "--all"]);
    run(&["commit", "-qm", "base"]);
    fs::remove_file(root.join("alias")).unwrap();
    fs::write(root.join("alias"), "target").unwrap();
    fs::write(root.join("payload"), [13, 10, 0, 255, 13]).unwrap();
    let worktree = ["diff", "--name-only", "HEAD", "--"];
    let staged = ["diff", "--cached", "--name-only"];
    assert_eq!(run(&worktree), b"alias\npayload\n");
    run(&["config", "core.symlinks", "false"]);
    fs::write(root.join("payload"), [13, 13, 10, 0, 255, 13]).unwrap();
    assert!(run(&worktree).is_empty());
    fs::write(root.join("payload"), "staged edit").unwrap();
    run(&["add", "payload"]);
    run(&["add", "alias"]);
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        run(&["update-index", flag, "payload"]);
        assert!(run(&worktree).is_empty());
        assert_eq!(run(&staged), b"alias\npayload\n");
    }
    run(&["update-index", "--no-assume-unchanged", "payload"]);
    assert_eq!(run(&worktree), b"payload\n");
    fs::write(root.join(".gitattributes"), "payload filter=hide\n").unwrap();
    assert_eq!(run(&worktree), b".gitattributes\n");
    assert_eq!(run(&staged), b"alias\npayload\n");
}
