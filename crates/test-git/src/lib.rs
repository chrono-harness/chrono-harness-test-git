//! Finite command-boundary Git data for the explicitly registered test consumers.
//! This is finite test data, not a Git implementation: unknown commands fail closed.
#![allow(unexpected_cfgs)]
use std::collections::{BTreeMap, BTreeSet};
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::string::StringSliceAdditionalSpecFns;

verus! {
/// Only a full hook prefix permits the standard integer decoder to observe the exact suffix.
pub fn hook_exit_suffix(message: &[u8]) -> (suffix: Option<&[u8]>)
    ensures ({
        let prefix = "fixture hook exit:".spec_bytes();
        match suffix {
            Some(value) => message.len() >= prefix.len() && message@.take(prefix.len() as int) == prefix
                && value@ == message@.skip(prefix.len() as int),
            None => message.len() < prefix.len() || message@.take(prefix.len() as int) != prefix,
        }
    }),
{
    use vstd::slice::slice_subrange;
    let prefix = "fixture hook exit:".as_bytes();
    if message.len() >= prefix.len() && same_bytes(slice_subrange(message, 0, prefix.len()), prefix) {
        Some(slice_subrange(message, prefix.len(), message.len()))
    } else { None }
}

/// The native integer parser supplies a hook's status only after stripping the literal hook prefix.
pub fn model_error_exit(message: &str, hook_status: Option<i32>) -> (code: i32)
    ensures code == match hook_status {
        Some(hook) => hook,
        None => if message@ == "fixture apply conflict"@ || message@ == "fixture remote lease rejected"@
            || message@ == "missing fixture reference"@ || message@ == "not a fixture ancestor"@
            || message@ == "not a symbolic fixture ref"@ { 1i32 }
            else if message@ == "missing remote fixture reference"@ { 2i32 }
            else { 93i32 },
    },
{
    if let Some(hook) = hook_status { return hook; }
    if message == "fixture apply conflict"
        || message == "fixture remote lease rejected"
        || message == "missing fixture reference"
        || message == "not a fixture ancestor"
        || message == "not a symbolic fixture ref" { 1 }
    else if message == "missing remote fixture reference" { 2 }
    else { 93 }
}

pub fn known_git_command(command: &str) -> (allowed: bool)
    ensures allowed == (command@ == "--version"@ || command@ == "check-ref-format"@ || command@ == "init"@ || command@ == "clone"@ || command@ == "add"@ || command@ == "commit"@ || command@ == "commit-tree"@ || command@ == "rev-parse"@ || command@ == "show"@ || command@ == "ls-tree"@ || command@ == "cat-file"@ || command@ == "ls-files"@ || command@ == "config"@ || command@ == "diff"@ || command@ == "update-index"@ || command@ == "update-ref"@ || command@ == "reset"@ || command@ == "restore"@ || command@ == "checkout"@ || command@ == "switch"@ || command@ == "status"@ || command@ == "symbolic-ref"@ || command@ == "branch"@ || command@ == "show-ref"@ || command@ == "for-each-ref"@ || command@ == "remote"@ || command@ == "ls-remote"@ || command@ == "push"@ || command@ == "fetch"@ || command@ == "merge-base"@ || command@ == "rev-list"@ || command@ == "merge"@ || command@ == "write-tree"@ || command@ == "read-tree"@ || command@ == "mv"@ || command@ == "rm"@ || command@ == "replace"@ || command@ == "reflog"@ || command@ == "worktree"@ || command@ == "tag"@ || command@ == "apply"@),
{
    command == "--version"
        || command == "check-ref-format"
        || command == "init"
        || command == "clone"
        || command == "add"
        || command == "commit"
        || command == "commit-tree"
        || command == "rev-parse"
        || command == "show"
        || command == "ls-tree"
        || command == "cat-file"
        || command == "ls-files"
        || command == "config"
        || command == "diff"
        || command == "update-index"
        || command == "update-ref"
        || command == "reset"
        || command == "restore"
        || command == "checkout"
        || command == "switch"
        || command == "status"
        || command == "symbolic-ref"
        || command == "branch"
        || command == "show-ref"
        || command == "for-each-ref"
        || command == "remote"
        || command == "ls-remote"
        || command == "push"
        || command == "fetch"
        || command == "merge-base"
        || command == "rev-list"
        || command == "merge"
        || command == "write-tree"
        || command == "read-tree"
        || command == "mv"
        || command == "rm"
        || command == "replace"
        || command == "reflog"
        || command == "worktree"
        || command == "tag"
        || command == "apply"
}

/// Global Git options are consumed before selecting the command.
pub enum GlobalOption { Directory, GitDir, Config, Ignore, NoReplace, Command }

pub fn global_option(arg: &str, git_dir_prefix: bool) -> (option: GlobalOption)
    ensures option == if arg@ == "-C"@ { GlobalOption::Directory }
        else if git_dir_prefix { GlobalOption::GitDir }
        else if arg@ == "-c"@ { GlobalOption::Config }
        else if arg@ == "--no-optional-locks"@ || arg@ == "--literal-pathspecs"@ { GlobalOption::Ignore }
        else if arg@ == "--no-replace-objects"@ { GlobalOption::NoReplace }
        else { GlobalOption::Command },
{
    if arg == "-C" { GlobalOption::Directory }
    else if git_dir_prefix { GlobalOption::GitDir }
    else if arg == "-c" { GlobalOption::Config }
    else if arg == "--no-optional-locks" || arg == "--literal-pathspecs" { GlobalOption::Ignore }
    else if arg == "--no-replace-objects" { GlobalOption::NoReplace }
    else { GlobalOption::Command }
}

pub enum RootChange<'a> { Directory(&'a str), GitDir(&'a str) }

pub open spec fn has_prefix(s: &str, p: &str) -> bool {
    p.spec_bytes().len() <= s.spec_bytes().len()
        && s.spec_bytes().take(p.spec_bytes().len() as int) == p.spec_bytes()
}

pub open spec fn global_plan<'a>(a: Seq<&'a str>, i: int, disable: bool, changes: Seq<RootChange<'a>>)
    -> Result<(int, bool, Seq<RootChange<'a>>), &'static str>
    decreases a.len() - i,
{
    if i < 0 || i >= a.len() { Err("empty fixture command") }
    else if a[i]@ == "-C"@ {
        if i + 1 == a.len() { Err("missing -C") }
        else { global_plan(a, i + 2, disable, changes.push(RootChange::Directory(a[i+1]))) }
    } else if has_prefix(a[i], "--git-dir=") {
        global_plan(a, i+1, disable, changes.push(RootChange::GitDir(a[i])))
    } else if a[i]@ == "-c"@ {
        if i+1 == a.len() { Err("empty fixture command") } else { global_plan(a, i+2, disable, changes) }
    }
    else if a[i]@ == "--no-optional-locks"@ || a[i]@ == "--literal-pathspecs"@ {
        global_plan(a, i+1, disable, changes)
    } else if a[i]@ == "--no-replace-objects"@ { global_plan(a, i+1, true, changes) }
    else { Ok((i, disable, changes)) }
}

pub fn parse_globals<'a>(a: &[&'a str])
    -> (result: Result<(usize, bool, Vec<RootChange<'a>>), &'static str>)
    ensures match result {
        Err(reason) => global_plan(a@, 0, false, Seq::empty()) == Err(reason),
        Ok((i, disable, changes)) => i < a.len()
            && global_plan(a@, 0, false, Seq::empty()) == Ok((i as int, disable, changes@)),
    },
{
    let mut i = 0usize;
    let mut disable = false;
    let mut changes = Vec::new();
    while i < a.len()
        invariant i <= a.len(),
            global_plan(a@, 0, false, Seq::empty()) == global_plan(a@, i as int, disable, changes@),
        decreases a.len() - i,
    {
        let arg = a[i];
        match global_option(arg, literal_prefix(arg.as_bytes(), "--git-dir=".as_bytes())) {
            GlobalOption::Directory => {
                if i + 1 == a.len() { return Err("missing -C"); }
                changes.push(RootChange::Directory(a[i+1]));
                i += 2;
            }
            GlobalOption::GitDir => { changes.push(RootChange::GitDir(arg)); i += 1; }
            GlobalOption::Config => {
                if i + 1 == a.len() { return Err("empty fixture command"); }
                i += 2;
            }
            GlobalOption::Ignore => i += 1,
            GlobalOption::NoReplace => { disable = true; i += 1; }
            GlobalOption::Command => return Ok((i, disable, changes)),
        }
    }
    Err("empty fixture command")
}

pub enum EntryPoint { Version, Options, Commit, CheckRef, Init, Clone, Repository }

pub fn entry_point(arg: &str, n: usize) -> (result: EntryPoint)
    ensures result == if arg@ == "--version"@ && n == 1 { EntryPoint::Version }
        else if arg@ == "add"@ || arg@ == "ls-files"@ { EntryPoint::Options }
        else if arg@ == "commit"@ { EntryPoint::Commit }
        else if arg@ == "check-ref-format"@ { EntryPoint::CheckRef }
        else if arg@ == "init"@ { EntryPoint::Init }
        else if arg@ == "clone"@ { EntryPoint::Clone }
        else { EntryPoint::Repository },
{
    if arg == "--version" && n == 1 { EntryPoint::Version }
    else if arg == "add" || arg == "ls-files" { EntryPoint::Options }
    else if arg == "commit" { EntryPoint::Commit }
    else if arg == "check-ref-format" { EntryPoint::CheckRef }
    else if arg == "init" { EntryPoint::Init }
    else if arg == "clone" { EntryPoint::Clone }
    else { EntryPoint::Repository }
}

pub enum CloneStep { Branch, Depth, Flag, InlineDepth, Unsupported, Operand }

pub fn clone_step(arg: &str, inline_depth: bool, dash: bool) -> (result: CloneStep)
    ensures result == if arg@ == "--branch"@ || arg@ == "-b"@ { CloneStep::Branch }
        else if arg@ == "--depth"@ { CloneStep::Depth }
        else if arg@ == "--quiet"@ || arg@ == "-q"@ || arg@ == "--bare"@ || arg@ == "--no-local"@
            || arg@ == "--no-hardlinks"@ || arg@ == "--no-checkout"@ { CloneStep::Flag }
        else if inline_depth { CloneStep::InlineDepth }
        else if dash { CloneStep::Unsupported }
        else { CloneStep::Operand },
{
    if arg == "--branch" || arg == "-b" { CloneStep::Branch }
    else if arg == "--depth" { CloneStep::Depth }
    else if arg == "--quiet" || arg == "-q" || arg == "--bare" || arg == "--no-local"
            || arg == "--no-hardlinks" || arg == "--no-checkout" { CloneStep::Flag }
    else if inline_depth { CloneStep::InlineDepth }
    else if dash { CloneStep::Unsupported }
    else { CloneStep::Operand }
}

pub enum CloneError<'a> { Branch, Depth, Unsupported(&'a str) }
pub enum CloneDepth<'a> { Separate(&'a str), Inline(&'a str) }

pub open spec fn clone_plan<'a>(a: Seq<&'a str>, i: int, paths: Seq<&'a str>,
    branch: Option<&'a str>, depth: Option<CloneDepth<'a>>)
    -> Result<(Seq<&'a str>, Option<&'a str>, Option<CloneDepth<'a>>), CloneError<'a>>
    decreases a.len() - i,
{
    if i < 0 || i >= a.len() { Ok((paths, branch, depth)) }
    else {
        let v = a[i];
        if v@ == "--branch"@ || v@ == "-b"@ {
            if i+1 == a.len() { Err(CloneError::Branch) }
            else { clone_plan(a, i+2, paths, Some(a[i+1]), depth) }
        } else if v@ == "--depth"@ {
            if i+1 == a.len() { Err(CloneError::Depth) }
            else { clone_plan(a, i+2, paths, branch, Some(CloneDepth::Separate(a[i+1]))) }
        } else if v@ == "--quiet"@ || v@ == "-q"@ || v@ == "--bare"@ || v@ == "--no-local"@
            || v@ == "--no-hardlinks"@ || v@ == "--no-checkout"@ {
            clone_plan(a, i+1, paths, branch, depth)
        } else if has_prefix(v, "--depth=") {
            clone_plan(a, i+1, paths, branch, Some(CloneDepth::Inline(v)))
        } else if is_option(v) { Err(CloneError::Unsupported(v)) }
        else { clone_plan(a, i+1, paths.push(v), branch, depth) }
    }
}

pub fn parse_clone<'a>(a: &[&'a str])
    -> (r: Result<(Vec<&'a str>, Option<&'a str>, Option<CloneDepth<'a>>), CloneError<'a>>)
    ensures clone_plan(a@, 0, Seq::empty(), None, None) == match r {
        Err(e) => Err(e),
        Ok((paths, branch, depth)) => Ok((paths@, branch, depth)),
    },
{
    let mut paths = Vec::new();
    let mut branch = None;
    let mut depth = None;
    let mut i = 0usize;
    while i < a.len()
        invariant i <= a.len(), clone_plan(a@, 0, Seq::empty(), None, None)
            == clone_plan(a@, i as int, paths@, branch, depth),
        decreases a.len() - i,
    {
        let v = a[i];
        let bytes = v.as_bytes();
        match clone_step(v, literal_prefix(bytes, "--depth=".as_bytes()), bytes.len() > 0 && bytes[0] == b'-') {
            CloneStep::Branch => {
                if i+1 == a.len() { return Err(CloneError::Branch); }
                branch = Some(a[i+1]);
                i += 2;
            }
            CloneStep::Depth => {
                if i+1 == a.len() { return Err(CloneError::Depth); }
                depth = Some(CloneDepth::Separate(a[i+1]));
                i += 2;
            }
            CloneStep::Flag => i += 1,
            CloneStep::InlineDepth => { depth = Some(CloneDepth::Inline(v)); i += 1; }
            CloneStep::Unsupported => return Err(CloneError::Unsupported(v)),
            CloneStep::Operand => { paths.push(v); i += 1; }
        }
    }
    Ok((paths, branch, depth))
}

fn config_pair<'a>(args: &[&'a str], add: bool) -> (pair: Option<(&'a str, &'a str)>)
    ensures pair == if add && args.len() == 4 { Some((args@[2], args@[3])) }
        else if !add && args.len() == 3 { Some((args@[1], args@[2])) }
        else { None },
{
    if add && args.len() == 4 { Some((args[2], args[3])) }
    else if !add && args.len() == 3 { Some((args[1], args[2])) }
    else { None }
}

fn tag_fields<'a>(args: &[&'a str]) -> (fields: Option<(&'a str, &'a str, &'a str)>)
    ensures fields == if args.len() == 6 { Some((args@[2], args@[4], args@[5])) } else { None },
{
    if args.len() == 6 { Some((args[2], args[4], args[5])) } else { None }
}

#[verifier::prophetic]
spec fn restored<'a, F, E>(apply: F, path: &'a str) -> bool
    where F: Fn(&'a str) -> Result<(), E>,
{
    exists|v: ()| #[trigger] apply.ensures((path,), Ok(v))
}

fn restore_paths<'a, F, E>(paths: &[&'a str], apply: F) -> (out: Result<(), E>)
    where F: Fn(&'a str) -> Result<(), E>,
    requires forall|k:int| 0 <= k < paths.len() && paths@[k]@ != "--"@
        ==> apply.requires((#[trigger] paths@[k],)),
    ensures match out {
        Ok(()) => forall|k:int| 0 <= k < paths.len() && paths@[k]@ != "--"@
            ==> restored(apply, #[trigger] paths@[k]),
        Err(e) => exists|i:int| 0 <= i < paths.len() && paths@[i]@ != "--"@
            && apply.ensures((#[trigger] paths@[i],), Err(e))
            && (forall|k:int| 0 <= k < i && paths@[k]@ != "--"@
                ==> restored(apply, #[trigger] paths@[k])),
    },
{
    let mut i = 0usize;
    while i < paths.len()
        invariant i <= paths.len(),
            forall|k:int| 0 <= k < paths.len() && paths@[k]@ != "--"@
                ==> apply.requires((#[trigger] paths@[k],)),
            forall|k:int| 0 <= k < i && paths@[k]@ != "--"@
                ==> restored(apply, #[trigger] paths@[k]),
        decreases paths.len() - i,
    {
        if paths[i] != "--" {
            let result = apply(paths[i]);
            assert(apply.ensures((paths@[i as int],), result));
            match result {
                Err(e) => {
                    assert(apply.ensures((paths@[i as int],), Err(e)));
                    return Err(e);
                }
                Ok(value) => {
                    assert(apply.ensures((paths@[i as int],), Ok(value)));
                    assert(restored(apply, paths@[i as int]));
                }
            }
        }
        i += 1;
    }
    Ok(())
}

fn after_file_change<E,F>(change: Result<(),E>, update: F) -> (out: Result<(),E>)
    where F: FnOnce() -> Result<(), E>,
    requires change == Ok(()) ==> update.requires(()),
    ensures match change {
        Err(e) => out == Err(e),
        Ok(()) => update.ensures((), out),
    },
{
    change?;
    update()
}

pub fn clone_paths<'a>(args: &[&'a str], bare: bool, skip: bool)
    -> (plan: Option<(&'a str, &'a str, bool)>)
    ensures plan == if args.len() == 2 { Some((args@[0], args@[1], !bare && !skip)) } else { None },
{
    if args.len() == 2 { Some((args[0], args[1], !(bare || skip))) } else { None }
}

fn initial_path<'a>(args: &[&'a str]) -> (path: Option<&'a str>)
    ensures path == if args.len() > 1 && !is_option(args@[1]) { Some(args@[1]) } else { None },
{
    if args.len() <= 1 { return None; }
    let bytes = args[1].as_bytes();
    if bytes.len() == 0 || bytes[0] != b'-' { Some(args[1]) } else { None }
}

pub open spec fn branch_operand<'a>(a: Seq<&'a str>, i: int) -> Option<&'a str>
    decreases a.len() - i,
{
    if i < 0 || i + 1 >= a.len() { None }
    else if a[i]@ == "-b"@ || a[i]@ == "--initial-branch"@ { Some(a[i+1]) }
    else { branch_operand(a, i+1) }
}

fn initial_branch<'a>(a: &[&'a str]) -> (selected: Option<&'a str>)
    ensures selected == branch_operand(a@, 0),
{
    let mut i = 0usize;
    while i < a.len() && i + 1 < a.len()
        invariant i <= a.len(), branch_operand(a@, 0) == branch_operand(a@, i as int),
        decreases a.len() - i,
    {
        if a[i] == "-b" || a[i] == "--initial-branch" { return Some(a[i+1]); }
        i += 1;
    }
    None
}

fn repository_dir<T,B,N>(bare: bool, direct: B, nested: N) -> (out: T)
    where B: FnOnce() -> T, N: FnOnce() -> T,
    requires bare ==> direct.requires(()), !bare ==> nested.requires(()),
    ensures if bare { direct.ensures((), out) } else { nested.ensures((), out) },
{
    if bare { direct() } else { nested() }
}

fn clone_member(retained: &BTreeSet<String>, oid: &String) -> (keep: bool)
    requires vstd::laws_cmp::obeys_cmp::<String>(), vstd::std_specs::btree::btree_set_inv(retained),
    ensures keep == retained.deep_view().contains(oid@),
{
    proof {
        reveal(vstd::laws_cmp::obeys_cmp_ord);
        reveal(vstd::laws_cmp::obeys_cmp_partial_ord);
    }
    retained.contains(oid)
}

pub fn initial_settings<'a>(inline: Option<&'a str>, separate: Option<&'a str>, sha256: bool)
    -> (settings: (&'a str, usize))
    ensures settings.0 == match inline { Some(b) => b, None => match separate { Some(b) => b, None => "dev" } },
        settings.1 == if sha256 { 64usize } else { 40usize },
{
    let branch = match inline { Some(b) => b, None => match separate { Some(b) => b, None => "dev" } };
    (branch, if sha256 { 64 } else { 40 })
}

pub enum RevisionQuery { ShallowPath, BadPath, Path, Symbolic, Abbrev, Skip, Root, Common, Metadata, Bare,
    Inside, Shallow, Format, Head, Short, Full, Tree, Unsupported, AtPath, Object }

pub fn revision_query(value: &str, path: bool, short: bool, symbolic: bool, detached: bool,
    tree: bool, dash: bool, colon: bool) -> (result: RevisionQuery)
    ensures result == if path && value@ == "shallow"@ { RevisionQuery::ShallowPath }
        else if path { RevisionQuery::BadPath }
        else if value@ == "--git-path"@ { RevisionQuery::Path }
        else if value@ == "--symbolic-full-name"@ { RevisionQuery::Symbolic }
        else if value@ == "--abbrev-ref"@ { RevisionQuery::Abbrev }
        else if value@ == "--verify"@ || value@ == "--revs-only"@ || value@ == "--end-of-options"@
            || value@ == "--path-format=absolute"@ { RevisionQuery::Skip }
        else if value@ == "--show-toplevel"@ { RevisionQuery::Root }
        else if value@ == "--git-common-dir"@ { RevisionQuery::Common }
        else if value@ == "--absolute-git-dir"@ || value@ == "--git-dir"@ { RevisionQuery::Metadata }
        else if value@ == "--is-bare-repository"@ { RevisionQuery::Bare }
        else if value@ == "--is-inside-work-tree"@ { RevisionQuery::Inside }
        else if value@ == "--is-shallow-repository"@ { RevisionQuery::Shallow }
        else if value@ == "--show-object-format"@ { RevisionQuery::Format }
        else if value@ == "HEAD"@ && (short || symbolic) && detached { RevisionQuery::Head }
        else if value@ == "HEAD"@ && short { RevisionQuery::Short }
        else if value@ == "HEAD"@ && symbolic { RevisionQuery::Full }
        else if tree { RevisionQuery::Tree }
        else if dash { RevisionQuery::Unsupported }
        else if colon { RevisionQuery::AtPath }
        else { RevisionQuery::Object },
{
    if path && value == "shallow" { RevisionQuery::ShallowPath }
    else if path { RevisionQuery::BadPath }
    else if value == "--git-path" { RevisionQuery::Path }
    else if value == "--symbolic-full-name" { RevisionQuery::Symbolic }
    else if value == "--abbrev-ref" { RevisionQuery::Abbrev }
    else if value == "--verify" || value == "--revs-only" || value == "--end-of-options"
            || value == "--path-format=absolute" { RevisionQuery::Skip }
    else if value == "--show-toplevel" { RevisionQuery::Root }
    else if value == "--git-common-dir" { RevisionQuery::Common }
    else if value == "--absolute-git-dir" || value == "--git-dir" { RevisionQuery::Metadata }
    else if value == "--is-bare-repository" { RevisionQuery::Bare }
    else if value == "--is-inside-work-tree" { RevisionQuery::Inside }
    else if value == "--is-shallow-repository" { RevisionQuery::Shallow }
    else if value == "--show-object-format" { RevisionQuery::Format }
    else if value == "HEAD" && (short || symbolic) && detached { RevisionQuery::Head }
    else if value == "HEAD" && short { RevisionQuery::Short }
    else if value == "HEAD" && symbolic { RevisionQuery::Full }
    else if tree { RevisionQuery::Tree }
    else if dash { RevisionQuery::Unsupported }
    else if colon { RevisionQuery::AtPath }
    else { RevisionQuery::Object }
}

pub enum IndexAction { Remove, Flag(&'static str), Executable, Add, Invalid }

pub fn index_action(n: usize, flag: &str, arg: &str) -> (result: IndexAction)
    ensures result == if n == 2 && flag@ == "--force-remove"@ { IndexAction::Remove }
        else if n == 2 && flag@ == "--skip-worktree"@ { IndexAction::Flag("S") }
        else if n == 2 && flag@ == "--assume-unchanged"@ { IndexAction::Flag("h") }
        else if n == 2 && (flag@ == "--no-skip-worktree"@ || flag@ == "--no-assume-unchanged"@) { IndexAction::Flag("H") }
        else if n == 2 && flag@ == "--chmod=+x"@ { IndexAction::Executable }
        else if n == 3 && flag@ == "--add"@ && arg@ == "--cacheinfo"@ { IndexAction::Add }
        else { IndexAction::Invalid },
{
    if n == 2 && flag == "--force-remove" { IndexAction::Remove }
    else if n == 2 && flag == "--skip-worktree" { IndexAction::Flag("S") }
    else if n == 2 && flag == "--assume-unchanged" { IndexAction::Flag("h") }
    else if n == 2 && (flag == "--no-skip-worktree" || flag == "--no-assume-unchanged") { IndexAction::Flag("H") }
    else if n == 2 && flag == "--chmod=+x" { IndexAction::Executable }
    else if n == 3 && flag == "--add" && arg == "--cacheinfo" { IndexAction::Add }
    else { IndexAction::Invalid }
}

/// A missing ref or index is an absent record. Other read failures survive.
fn metadata_dir<T, F, D, R>(file: bool, gitfile: F, directory: D, nested: T, root: R) -> (out: T)
    where F: FnOnce(T) -> T, D: FnOnce(&T) -> bool, R: FnOnce() -> T,
    requires file ==> gitfile.requires((nested,)), !file ==> directory.requires((&nested,)) && root.requires(()),
    ensures if file { gitfile.ensures((nested,), out) } else {
        (directory.ensures((&nested,), true) && out == nested)
            || (directory.ensures((&nested,), false) && root.ensures((), out))
    },
{
    if file { gitfile(nested) } else if directory(&nested) { nested } else { root() }
}

fn rooted_path<T, J>(path: T, absolute: bool, join: J) -> (out: T)
    where J: FnOnce(T) -> T,
    requires !absolute ==> join.requires((path,)),
    ensures if absolute { out == path } else { join.ensures((path,), out) },
{
    if absolute { path } else { join(path) }
}

fn common_dir<T, S, E, C>(dir: T, entry: Result<S, E>, canonical: C) -> (out: T)
    where C: FnOnce(T, S) -> T,
    requires entry matches Ok(s) ==> canonical.requires((dir, s)),
    ensures match entry { Ok(s) => canonical.ensures((dir, s), out), Err(_) => out == dir },
{
    match entry { Ok(s) => canonical(dir, s), Err(_) => dir }
}

pub fn selected_index<T, A, J, D>(configured: Option<T>, absolute: A, join: J, default: D) -> (out: T)
    where A: FnOnce(&T) -> bool, J: FnOnce(T) -> T, D: FnOnce() -> T,
    requires
        configured matches Some(p) ==> absolute.requires((&p,)) && join.requires((p,)),
        configured == None ==> default.requires(()),
    ensures match configured {
        Some(p) => (absolute.ensures((&p,), true) && out == p)
            || (absolute.ensures((&p,), false) && join.ensures((p,), out)),
        None => default.ensures((), out),
    },
{
    match configured {
        Some(p) => {
            let direct = absolute(&p);
            rooted_path(p, direct, join)
        }
        None => default(),
    }
}

pub fn optional_record<T, E>(read: Result<T, (bool, E)>) -> (out: Result<Option<T>, E>)
    ensures out == match read {
        Ok(t) => Ok(Some(t)),
        Err((true, _)) => Ok(None),
        Err((false, e)) => Err(e),
    },
{
    match read {
        Ok(t) => Ok(Some(t)),
        Err((true, _)) => Ok(None),
        Err((false, e)) => Err(e),
    }
}

pub fn load_records<T, E, R, D, N>(active: bool, read: R, decode: D, empty: N)
    -> (out: Result<Option<T>, E>)
    where R: FnOnce() -> Result<Vec<u8>, (bool, E)>, D: FnOnce(Vec<u8>) -> Result<T,E>, N: FnOnce() -> T,
    requires
        active ==> read.requires(()) && empty.requires(()),
        active ==> forall|bytes: Vec<u8>| #[trigger] decode.requires((bytes,)),
    ensures if active {
        match out {
            Ok(None) => false,
            Ok(Some(t)) => (exists|e:E| #[trigger] read.ensures((),Err((true,e))) && empty.ensures((),t)) ||
                (exists|bytes:Vec<u8>| #[trigger] read.ensures((),Ok(bytes)) && decode.ensures((bytes,),Ok(t))),
            Err(e) => read.ensures((),Err((false,e))) ||
                (exists|bytes:Vec<u8>| #[trigger] read.ensures((),Ok(bytes)) && decode.ensures((bytes,),Err(e))),
        }
    } else { out == Ok(None) },
{
    if !active { return Ok(None); }
    let received = read();
    let ghost original = received;
    match optional_record(received)? {
        Some(bytes) => {
            assert(original == Ok(bytes));
            assert(read.ensures((), Ok(bytes)));
            Ok(Some(decode(bytes)?))
        }
        None => {
            proof {
                match original {
                    Err((missing, e)) => { assert(read.ensures((), Err((true, e)))); },
                    Ok(_) => { assert(false); },
                }
            }
            Ok(Some(empty()))
        }
    }
}

enum RefRecord<'a> { Remove, Symbolic(&'a str), Direct(&'a str) }

fn ref_record<'a>(line: Option<&'a str>) -> (out: RefRecord<'a>)
    ensures out == match line {
        None => RefRecord::Remove,
        Some(s) if has_prefix(s, "ref: ") => RefRecord::Symbolic(s),
        Some(s) => RefRecord::Direct(s),
    },
{
    match line {
        None => RefRecord::Remove,
        Some(s) if literal_prefix(s.as_bytes(), "ref: ".as_bytes()) => RefRecord::Symbolic(s),
        Some(s) => RefRecord::Direct(s),
    }
}

pub fn head_record<'a, F>(line: &'a str, branch: Option<&'a str>, lookup: F)
    -> (out: (&'a str, &'a str))
    where F: FnOnce(&'a str) -> Option<&'a str>,
    requires branch matches Some(b) ==> lookup.requires((b,)),
    ensures match branch {
        None => out.0@.len() == 0 && out.1 == line,
        Some(b) => out.0 == b && (lookup.ensures((b,), Some(out.1)) ||
            (lookup.ensures((b,), None) && out.1@.len() == 0)),
    },
{
    proof { reveal_strlit(""); }
    match branch {
        None => ("", line),
        Some(b) => (b, match lookup(b) { Some(oid) => oid, None => "" }),
    }
}

pub fn cache_record<'a>(fields: &[&'a str]) -> (out: Result<(&'a str, &'a str, &'a str), &'static str>)
    ensures out == if fields.len() == 3 && fields[0]@ == "160000"@ {
        Ok((fields[0],fields[1],fields[2]))
    } else { Err("unsupported fixture cacheinfo") },
{
    if fields.len() != 3 || fields[0] != "160000" { return Err("unsupported fixture cacheinfo"); }
    Ok((fields[0], fields[1], fields[2]))
}

pub enum SymbolicRef { ReadHead, SetHead, Read, Set, Invalid }

pub fn symbolic_action(n: usize, name: &str, attached: bool) -> (result: SymbolicRef)
    ensures result == if n == 1 && name@ == "HEAD"@ && attached { SymbolicRef::ReadHead }
        else if n == 2 && name@ == "HEAD"@ { SymbolicRef::SetHead }
        else if n == 1 { SymbolicRef::Read }
        else if n == 2 { SymbolicRef::Set }
        else { SymbolicRef::Invalid },
{
    if n == 1 && name == "HEAD" && attached { SymbolicRef::ReadHead }
    else if n == 2 && name == "HEAD" { SymbolicRef::SetHead }
    else if n == 1 { SymbolicRef::Read }
    else if n == 2 { SymbolicRef::Set }
    else { SymbolicRef::Invalid }
}

pub enum RemoteAction { Set, Read, PushUrls, Invalid }

fn remote_source<'a>(name: &'a str, configured: Option<&'a str>) -> (url: &'a str)
    ensures url == match configured { Some(u) => u, None => name },
{
    match configured { Some(u) => u, None => name }
}

fn remote_urls<'a>(primary: Option<&'a str>, push: Option<&'a str>)
    -> (out: Result<(&'a str, Option<&'a str>), &'static str>)
    ensures match primary {
        None => out == Err("missing remote"),
        Some(url) => out == Ok((url, push)),
    },
{
    match primary { None => Err("missing remote"), Some(u) => Ok((u, push)) }
}

pub fn remote_action(n: usize, op: &str, x: &str, y: &str) -> (result: RemoteAction)
    ensures result == if n == 4 && (op@ == "add"@ || op@ == "set-url"@) { RemoteAction::Set }
        else if n == 3 && op@ == "get-url"@ { RemoteAction::Read }
        else if n == 5 && op@ == "get-url"@ && x@ == "--push"@ && y@ == "--all"@ { RemoteAction::PushUrls }
        else { RemoteAction::Invalid },
{
    if n == 4 && (op == "add" || op == "set-url") { RemoteAction::Set }
    else if n == 3 && op == "get-url" { RemoteAction::Read }
    else if n == 5 && op == "get-url" && x == "--push" && y == "--all" { RemoteAction::PushUrls }
    else { RemoteAction::Invalid }
}

pub enum Skip { Quiet, NoDeref, Options, Separator, Symbolic }

pub open spec fn operands<'a>(a: Seq<&'a str>, i: int, skip: Skip, kept: Seq<&'a str>)
    -> Seq<&'a str>
    decreases a.len() - i,
{
    if i < 0 || i >= a.len() { kept }
    else {
        let omit = match skip {
            Skip::Quiet => a[i]@ == "-q"@,
            Skip::NoDeref => a[i]@ == "--no-deref"@,
            Skip::Options => is_option(a[i]),
            Skip::Separator => a[i]@ == "--"@,
            Skip::Symbolic => a[i]@ == "--quiet"@ || a[i]@ == "--short"@,
        };
        operands(a, i + 1, skip, if omit { kept } else { kept.push(a[i]) })
    }
}

fn option_arg(arg: &str) -> (option: bool)
    ensures option == is_option(arg),
{
    arg.as_bytes().len() > 0 && arg.as_bytes()[0] == b'-'
}

fn search_parent<F: FnOnce() -> bool>(git: bool, fixture: F) -> (search: bool)
    requires !git ==> fixture.requires(()),
    ensures if git { !search } else { fixture.ensures((), !search) },
{
    !git && !fixture()
}

fn filtered_args<'a>(args: &[&'a str], skip: Skip) -> (out: Vec<&'a str>)
    ensures out@ == operands(args@, 0, skip, Seq::empty()),
{
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < args.len()
        invariant i <= args.len(),
            operands(args@, 0, skip, Seq::empty()) == operands(args@, i as int, skip, out@),
        decreases args.len() - i,
    {
        let arg = args[i];
        let omit = match skip {
            Skip::Quiet => arg == "-q",
            Skip::NoDeref => arg == "--no-deref",
            Skip::Options => option_arg(arg),
            Skip::Separator => arg == "--",
            Skip::Symbolic => arg == "--quiet" || arg == "--short",
        };
        if !omit { out.push(arg); }
        i += 1;
    }
    out
}

pub enum BranchAction { Show, Delete, Rename, Create }

pub fn branch_action(n: usize, op: &str, delete: bool, rename: bool) -> (result: BranchAction)
    ensures result == if n == 2 && op@ == "--show-current"@ { BranchAction::Show }
        else if delete { BranchAction::Delete }
        else if rename { BranchAction::Rename }
        else { BranchAction::Create },
{
    if n == 2 && op == "--show-current" { BranchAction::Show }
    else if delete { BranchAction::Delete }
    else if rename { BranchAction::Rename }
    else { BranchAction::Create }
}

fn rename_pair<'a>(args: &[&'a str], current: &'a str)
    -> (pair: Result<(&'a str, &'a str), &'static str>)
    ensures pair == if args.len() == 1 { Ok((current, args@[0])) }
        else if args.len() == 2 { Ok((args@[0], args@[1])) }
        else { Err("unsupported branch rename") },
{
    if args.len() == 1 { Ok((current, args[0])) }
    else if args.len() == 2 { Ok((args[0], args[1])) }
    else { Err("unsupported branch rename") }
}

fn affects_head(current: &str, target: &str) -> (move_head: bool)
    ensures move_head == (current@ == target@),
{
    current == target
}

fn finish_revision(output: Vec<u8>, needs_path: bool) -> (result: Result<Vec<u8>, &'static str>)
    ensures result == if needs_path { Err("missing fixture Git path") } else { Ok(output) },
{
    if needs_path { Err("missing fixture Git path") } else { Ok(output) }
}

fn branch_write<'a>(branch: &'a str) -> (target: Option<&'a str>)
    ensures target == if branch@ == ""@ { None } else { Some(branch) },
{
    if branch == "" { None } else { Some(branch) }
}

pub enum CheckoutAction { Orphan, Paths(usize), Switch }

pub fn checkout_action(first: &str, separator: Option<usize>) -> (result: CheckoutAction)
    ensures result == if first@ == "--orphan"@ { CheckoutAction::Orphan }
        else { match separator { Some(i) => CheckoutAction::Paths(i), None => CheckoutAction::Switch } },
{
    if first == "--orphan" { CheckoutAction::Orphan }
    else { match separator { Some(i) => CheckoutAction::Paths(i), None => CheckoutAction::Switch } }
}

fn path_revision<'a>(args: &[&'a str]) -> (revision: &'a str)
    ensures revision == if args.len() == 0 || args@[0]@ == "--"@ { "HEAD" } else { args@[0] },
{
    if args.len() == 0 || args[0] == "--" { "HEAD" } else { args[0] }
}

pub open spec fn switch_plan<'a>(a: Seq<&'a str>, i: int, first: Option<&'a str>)
    -> Result<(&'a str, Option<&'a str>), &'static str>
    decreases a.len() - i,
{
    if i < 0 || i >= a.len() { Ok((match first { Some(s) => s, None => "HEAD" }, None)) }
    else if a[i]@ == "-b"@ || a[i]@ == "-B"@ || a[i]@ == "-qb"@ || a[i]@ == "-c"@ {
        if i + 1 == a.len() { Err("missing branch") }
        else { Ok((if i + 2 < a.len() { a[i+2] } else { "HEAD" }, Some(a[i+1]))) }
    } else {
        switch_plan(a, i + 1, if first.is_none() && !is_option(a[i]) { Some(a[i]) } else { first })
    }
}

fn switch_target<'a>(a: &[&'a str]) -> (r: Result<(&'a str, Option<&'a str>), &'static str>)
    ensures r == switch_plan(a@, 0, None),
{
    let mut first = None;
    let mut i = 0usize;
    while i < a.len()
        invariant i <= a.len(), switch_plan(a@, 0, None) == switch_plan(a@, i as int, first),
        decreases a.len() - i,
    {
        let arg = a[i];
        if arg == "-b" || arg == "-B" || arg == "-qb" || arg == "-c" {
            if i + 1 == a.len() { return Err("missing branch"); }
            let rev = if i + 2 < a.len() { a[i+2] } else { "HEAD" };
            return Ok((rev, Some(a[i+1])));
        }
        let bytes = arg.as_bytes();
        if first.is_none() && (bytes.len() == 0 || bytes[0] != b'-') { first = Some(arg); }
        i += 1;
    }
    Ok((match first { Some(s) => s, None => "HEAD" }, None))
}

pub fn attach_branch(detach: bool, known: bool) -> (attach: bool)
    ensures attach == (known && !detach),
{
    !detach && known
}

pub fn merge_fast_forward(ancestry: Option<bool>) -> (result: Result<bool, &'static str>)
    ensures result == match ancestry {
        None => Ok(false),
        Some(false) => Err("fixture merge is not fast-forward"),
        Some(true) => Ok(true),
    },
{
    match ancestry {
        Some(false) => Err("fixture merge is not fast-forward"),
        Some(true) => Ok(true),
        None => Ok(false),
    }
}

pub fn visible_ref(each: bool, empty: bool, broken: bool, filter: bool, exact: bool, prefix: bool)
    -> (visible: bool)
    ensures visible == if each { !empty && !broken && (!filter || prefix) } else { !filter || exact },
{
    if each && (empty || broken) { false }
    else if !filter { true }
    else if each { prefix }
    else { exact }
}

pub enum RefFormat { Name, Details, Hash, Commit, Plain }

pub fn ref_format(name: bool, details: bool, hash: bool, each: bool) -> (form: RefFormat)
    ensures form == if name { RefFormat::Name }
        else if details { RefFormat::Details }
        else if hash { RefFormat::Hash }
        else if each { RefFormat::Commit }
        else { RefFormat::Plain },
{
    if name { RefFormat::Name }
    else if details { RefFormat::Details }
    else if hash { RefFormat::Hash }
    else if each { RefFormat::Commit }
    else { RefFormat::Plain }
}

pub fn require_ref(output: Vec<u8>, required: bool, error: &'static str)
    -> (out: Result<Vec<u8>, &'static str>)
    ensures out == if output.len() == 0 && required { Err(error) } else { Ok(output) },
{
    if output.is_empty() && required { Err(error) } else { Ok(output) }
}

pub open spec fn ref_matches(name: Seq<u8>, pattern: Seq<u8>) -> bool {
    name == pattern || (pattern.len() < name.len() &&
        name[name.len() - pattern.len() - 1] == SLASH &&
        name.skip(name.len() - pattern.len()) == pattern)
}

fn ref_pattern(name: &[u8], pattern: &[u8]) -> (hit: bool)
    ensures hit == ref_matches(name@, pattern@),
{
    use vstd::slice::slice_subrange;
    if name.len() <= pattern.len() { return same_bytes(name, pattern); }
    let start = name.len() - pattern.len();
    name[start - 1] == SLASH && same_bytes(slice_subrange(name, start, name.len()), pattern)
}

pub fn remote_ref(name: &[u8], patterns: &[&[u8]]) -> (show: bool)
    ensures show == (patterns.len() == 0 || exists|k: int| 0 <= k < patterns.len() &&
        ref_matches(name@, (#[trigger] patterns[k])@)),
{
    if patterns.is_empty() { return true; }
    let mut i = 0;
    while i < patterns.len()
        invariant
            i <= patterns.len(),
            forall|k: int| 0 <= k < i ==> !ref_matches(name@, (#[trigger] patterns[k])@),
        decreases patterns.len() - i,
    {
        if ref_pattern(name, patterns[i]) { return true; }
        i += 1;
    }
    false
}

pub fn emit_symref<T, F: FnOnce() -> Option<T>>(requested: bool, target: F) -> (out: Option<T>)
    requires requested ==> target.requires(()),
    ensures if requested { target.ensures((), out) } else { out == None },
{
    if requested { target() } else { None }
}

pub enum Listing { Conflicts(bool), Tracked, Others(bool) }

pub fn listing(unmerged: bool, conflicts: usize, others: bool, directory: bool) -> (mode: Listing)
    ensures mode == if unmerged { Listing::Conflicts(conflicts > 0) }
        else if others { Listing::Others(directory) } else { Listing::Tracked },
{
    if unmerged { Listing::Conflicts(conflicts != 0) }
    else if others { Listing::Others(directory) }
    else { Listing::Tracked }
}

pub enum ListingFormat { Stage, Flag, Plain }

pub fn listing_format(stage: bool, flags: bool) -> (out: ListingFormat)
    ensures out == if stage { ListingFormat::Stage }
        else if flags { ListingFormat::Flag } else { ListingFormat::Plain },
{
    if stage { ListingFormat::Stage }
    else if flags { ListingFormat::Flag }
    else { ListingFormat::Plain }
}

pub fn explicit_paths(separator: bool, paths: &[&[u8]]) -> (explicit: bool)
    ensures explicit == if !separator { paths.len() > 0 } else {
        exists|k: int| 0 <= k < paths.len() && !((#[trigger] paths[k])@ =~= seq![46u8]) &&
            !(paths[k].len() >= 2 && paths[k][0] == 58 && paths[k][1] == 40)
    },
{
    if !separator { return !paths.is_empty(); }
    let mut i = 0;
    while i < paths.len()
        invariant
            i <= paths.len(),
            forall|k:int| 0 <= k < i ==> (#[trigger] paths[k])@ == seq![46u8] ||
                (paths[k].len() >= 2 && paths[k][0] == 58 && paths[k][1] == 40),
        decreases paths.len() - i,
    {
        let s = paths[i];
        if s.len() == 1 && s[0] == b'.' {
            assert(s@ =~= seq![46u8]);
        } else if s.len() < 2 || s[0] != b':' || s[1] != b'(' {
            return true;
        }
        i += 1;
    }
    false
}

pub fn excluded_path(path: &[u8], prefixes: &[&[u8]]) -> (excluded: bool)
    ensures excluded == (exists|k:int| 0 <= k < prefixes.len() &&
        (#[trigger] prefixes[k]).len() <= path.len() && path@.take(prefixes[k].len() as int) == prefixes[k]@),
{
    let mut i = 0;
    while i < prefixes.len()
        invariant
            i <= prefixes.len(),
            forall|k:int| 0 <= k < i ==> (#[trigger] prefixes[k]).len() > path.len() ||
                path@.take(prefixes[k].len() as int) != prefixes[k]@,
        decreases prefixes.len() - i,
    {
        if literal_prefix(path, prefixes[i]) { return true; }
        i += 1;
    }
    false
}

pub fn list_source(others: bool, is_tracked: bool, standard: bool, ignored: bool, show_ignored: bool)
    -> (include: bool)
    ensures include == (!others || (!is_tracked && (!standard || ignored == show_ignored))),
{
    !(others && (is_tracked || (standard && ignored != show_ignored)))
}

pub fn list_path(explicit: bool, matched: bool, excluded: bool) -> (include: bool)
    ensures include == (!excluded && (!explicit || matched)),
{
    if explicit && !matched { false } else { !excluded }
}

fn attribute_line(fields: &[&str], path: &str, attribute: &str) -> (matches: bool)
    ensures matches == (fields.len() > 0 && fields@[0]@ == path@ &&
        exists|k:int| 1 <= k < fields.len() && #[trigger] fields@[k]@ == attribute@),
{
    if fields.len() == 0 || fields[0] != path { return false; }
    let mut i = 1usize;
    while i < fields.len()
        invariant 1 <= i <= fields.len(), fields@[0]@ == path@,
            forall|k:int| 1 <= k < i ==> #[trigger] fields@[k]@ != attribute@,
        decreases fields.len() - i,
    {
        if fields[i] == attribute { return true; }
        i += 1;
    }
    false
}

fn stage_conversion(bytes: Vec<u8>, hidden: bool, text: bool) -> (out: Vec<u8>)
    ensures ({
        let source = if hidden { "canonical\n".spec_bytes() } else { bytes@ };
        out@ == if text { normalized_prefix(source, source.len() as int) } else { source }
    }),
{
    let mut source = bytes;
    if hidden {
        source.clear();
        let fixed = "canonical\n".as_bytes();
        let mut i = 0usize;
        while i < fixed.len()
            invariant i <= fixed.len(), source@ == fixed@.take(i as int),
            decreases fixed.len() - i,
        {
            source.push(fixed[i]);
            assert(source@ =~= fixed@.take(i+1));
            i += 1;
        }
        assert(source@ =~= fixed@);
    }
    if text { normalize_text(&source) } else { source }
}

fn keep_index(selected: bool, exists: bool) -> (keep: bool)
    ensures keep == (!selected || exists),
{
    !selected || exists
}

pub fn stage_scope(stdin: bool, dot: bool, update_all: bool) -> (scope: (bool, bool))
    ensures scope.0 == (!stdin && (dot || update_all)),
        scope.1 == (update_all || (dot && !stdin)),
{
    let all = !stdin && (dot || update_all);
    (all, all || update_all)
}

fn merge_inputs<'a,T,E,F>(base: &'a str, ours: &'a str, theirs: &'a str, get: F)
    -> (out: Result<(T,T,T),E>)
    where F: Fn(&'a str) -> Result<T,E>,
    requires get.requires((base,)), get.requires((ours,)), get.requires((theirs,)),
    ensures match out {
        Ok((b,o,t)) => get.ensures((base,),Ok(b)) && get.ensures((ours,),Ok(o))
            && get.ensures((theirs,),Ok(t)),
        Err(e) => get.ensures((base,),Err(e)) ||
            ((exists|b:T| #[trigger] get.ensures((base,),Ok(b))) &&
                (get.ensures((ours,),Err(e)) ||
                    ((exists|o:T| #[trigger] get.ensures((ours,),Ok(o))) && get.ensures((theirs,),Err(e))))),
    },
{
    let b = get(base)?;
    let o = get(ours)?;
    let t = get(theirs)?;
    Ok((b,o,t))
}

pub fn read_tree_mode(n: usize, op: &str) -> (merge: Option<bool>)
    ensures merge == if n == 2 { Some(false) }
        else if n == 5 && op@ == "-m"@ { Some(true) } else { None },
{
    if n == 2 { Some(false) } else if n == 5 && op == "-m" { Some(true) } else { None }
}

pub fn valid_reflog(args: &[&str]) -> (valid: bool)
    ensures valid == ((args.len() == 3 || (args.len() == 4 && args@[3]@ == "HEAD"@))
        && argument(args@, 1) == "show"@ && argument(args@, 2) == "--format=%H"@),
{
    (args.len() == 3 || (args.len() == 4 && args[3] == "HEAD"))
        && args[1] == "show" && args[2] == "--format=%H"
}

pub fn newest_first<T>(mut entries: Vec<T>) -> (result: Vec<T>)
    ensures result.len() == entries.len(),
        forall|k: int| 0 <= k < entries.len() ==> #[trigger] result[k] == entries[entries.len() - 1 - k],
{
    entries.reverse();
    entries
}

pub fn checkout_hook<M, C, E>(file: bool, mode: M, call: C) -> (out: Result<Option<i32>, E>)
    where M: FnOnce() -> Result<u32, E>, C: FnOnce([&'static str; 3]) -> Result<Option<i32>, E>,
    requires
        file ==> mode.requires(()),
        call.requires((["fixture-old", "fixture-new", "1"],)),
    ensures if !file { out == Ok(None) }
        else { (exists|e:E| #[trigger] mode.ensures((), Err(e)) && out == Err(e)) ||
            exists|m:u32| #[trigger] mode.ensures((), Ok(m)) &&
                (if m & 0o111 == 0 { out == Ok(None) }
                else { call.ensures((["fixture-old", "fixture-new", "1"],),out) }) },
{
    if !file { return Ok(None); }
    let permissions = mode()?;
    if permissions & 0o111 == 0 { return Ok(None); }
    call(["fixture-old", "fixture-new", "1"])
}

pub fn hook_streams<O, E, W>(stdout: Vec<u8>, stderr: Vec<u8>, success: bool, code: Option<i32>, write_out: O, write_err: E)
    -> (out: Result<Option<i32>, W>)
    where O: FnOnce(Vec<u8>) -> Result<(), W>, E: FnOnce(Vec<u8>) -> Result<(), W>,
    requires write_out.requires((stdout,)),
        write_out.ensures((stdout,),Ok(())) ==> write_err.requires((stderr,)),
    ensures match out {
        Err(e) => write_out.ensures((stdout,), Err(e)) ||
            (write_out.ensures((stdout,), Ok(())) && write_err.ensures((stderr,), Err(e))),
        Ok(status) => write_out.ensures((stdout,), Ok(())) && write_err.ensures((stderr,), Ok(()))
            && status == if success { None } else { Some(match code { Some(n) => n, None => 128i32 }) },
    },
{
    write_out(stdout)?;
    write_err(stderr)?;
    if success { Ok(None) } else { Ok(Some(match code { Some(n) => n, None => 128 })) }
}

pub fn reads_input(arg: &str, batch: bool) -> (read: bool)
    ensures read == (batch || arg@ == "--pathspec-from-file=-"@ || arg@ == "apply"@),
{
    batch || arg == "--pathspec-from-file=-" || arg == "apply"
}

pub open spec fn option_rule(command: &str, arg: &str, dash: bool) -> bool {
    if command@ == "add"@ { !dash || arg@ == "-A"@ || arg@ == "--all"@ || arg@ == "-f"@ || arg@ == "--force"@ || arg@ == "--pathspec-from-file=-"@ || arg@ == "--pathspec-file-nul"@ || arg@ == "--"@ }
    else if command@ == "ls-files"@ { !dash || arg@ == "--stage"@ || arg@ == "-z"@ || arg@ == "--others"@ || arg@ == "--directory"@ || arg@ == "--no-empty-directory"@ || arg@ == "--exclude-standard"@ || arg@ == "--ignored"@ || arg@ == "-v"@ || arg@ == "--cached"@ || arg@ == "--unmerged"@ || arg@ == "--"@ }
    else if command@ == "status"@ { arg@ == "--porcelain"@ || arg@ == "--porcelain=v1"@ || arg@ == "--untracked-files=normal"@ || arg@ == "--untracked-files=all"@ || arg@ == "--ignore-submodules=none"@ || arg@ == "-z"@ || arg@ == "--short"@ || arg@ == "--ignored"@ }
    else if command@ == "restore"@ { !dash || arg@ == "--"@ } else { true }
}

pub fn option_allowed(command: &str, arg: &str, dash: bool) -> (ok: bool)
    ensures ok == option_rule(command, arg, dash),
{
    if command == "add" { !dash || arg == "-A" || arg == "--all" || arg == "-f" || arg == "--force" || arg == "--pathspec-from-file=-" || arg == "--pathspec-file-nul" || arg == "--" }
    else if command == "ls-files" { !dash || arg == "--stage" || arg == "-z" || arg == "--others" || arg == "--directory" || arg == "--no-empty-directory" || arg == "--exclude-standard" || arg == "--ignored" || arg == "-v" || arg == "--cached" || arg == "--unmerged" || arg == "--" }
    else if command == "status" { arg == "--porcelain" || arg == "--porcelain=v1" || arg == "--untracked-files=normal" || arg == "--untracked-files=all" || arg == "--ignore-submodules=none" || arg == "-z" || arg == "--short" || arg == "--ignored" }
    else if command == "restore" { !dash || arg == "--" } else { true }
}

pub open spec fn is_option(arg: &str) -> bool {
    arg.spec_bytes().len() > 0 && arg.spec_bytes()[0] == 45
}

pub fn check_options(command: &str, args: &[&str]) -> (ok: bool)
    ensures ok == (forall|i: int| 0 <= i < args.len() ==>
        option_rule(command, #[trigger] args@[i], is_option(args@[i]))),
{
    let mut i = 0usize;
    while i < args.len()
        invariant i <= args.len(), forall|j: int| 0 <= j < i ==>
            option_rule(command, #[trigger] args@[j], is_option(args@[j])),
        decreases args.len() - i,
    {
        let arg = args[i];
        let bytes = arg.as_bytes();
        if !option_allowed(command, arg, bytes.len() > 0 && bytes[0] == b'-') {
            assert(!option_rule(command, args@[i as int], is_option(args@[i as int])));
            return false;
        }
        i += 1;
    }
    true
}

pub enum CommitStep { Flag, Message, MissingMessage, Unsupported }

pub fn commit_step(arg: &str, has_next: bool) -> (step: CommitStep)
    ensures step == if arg@ == "-q"@ || arg@ == "--quiet"@ || arg@ == "-a"@ || arg@ == "-qa"@ || arg@ == "--allow-empty"@ || arg@ == "--allow-empty-message"@ || arg@ == "--amend"@ || arg@ == "--no-gpg-sign"@ { CommitStep::Flag }
        else if arg@ == "-m"@ || arg@ == "-qm"@ || arg@ == "-am"@ || arg@ == "-qam"@ || arg@ == "-aqm"@ {
            if has_next { CommitStep::Message } else { CommitStep::MissingMessage }
        } else { CommitStep::Unsupported },
{
    if arg == "-q" || arg == "--quiet" || arg == "-a" || arg == "-qa" || arg == "--allow-empty" || arg == "--allow-empty-message" || arg == "--amend" || arg == "--no-gpg-sign" { CommitStep::Flag }
    else if arg == "-m" || arg == "-qm" || arg == "-am" || arg == "-qam" || arg == "-aqm" {
        if has_next { CommitStep::Message } else { CommitStep::MissingMessage }
    } else { CommitStep::Unsupported }
}

pub enum CommitError { MissingMessage, Unsupported }

/// The first bad option terminates parsing. A message consumes exactly one
/// further argument even when that argument looks like a flag.
pub open spec fn commit_options(args: Seq<&str>, i: int) -> Result<(), CommitError>
    decreases args.len() - i,
{
    if i >= args.len() { Ok(()) }
    else {
        let t = args[i]@;
        if t == "-m"@ || t == "-qm"@ || t == "-am"@ || t == "-qam"@ || t == "-aqm"@ {
            if i + 1 == args.len() { Err(CommitError::MissingMessage) }
            else { commit_options(args, i + 2) }
        } else if t == "-q"@ || t == "--quiet"@ || t == "-a"@ || t == "-qa"@
            || t == "--allow-empty"@ || t == "--allow-empty-message"@ || t == "--amend"@ || t == "--no-gpg-sign"@ {
            commit_options(args, i + 1)
        } else { Err(CommitError::Unsupported) }
    }
}

pub fn check_commit(args: &[&str]) -> (r: Result<(), CommitError>)
    ensures r == commit_options(args@, 0),
{
    let mut i = 0usize;
    while i < args.len()
        invariant i <= args.len(), commit_options(args@, 0) == commit_options(args@, i as int),
        decreases args.len() - i,
    {
        match commit_step(args[i], i + 1 < args.len()) {
            CommitStep::Flag => i += 1,
            CommitStep::Message => i += 2,
            CommitStep::MissingMessage => return Err(CommitError::MissingMessage),
            CommitStep::Unsupported => return Err(CommitError::Unsupported),
        }
    }
    Ok(())
}

pub fn valid_ref(space: bool, double_dot: bool, trailing_slash: bool, lock_component: bool, slash: bool)
    -> (ok: bool)
    ensures ok == (slash && !space && !double_dot && !trailing_slash && !lock_component),
{
    slash && !space && !double_dot && !trailing_slash && !lock_component
}

pub fn valid_depth(depth: Option<usize>) -> (ok: bool)
    ensures ok == (depth != Some(0usize)),
{
    match depth { Some(n) => n > 0, None => true }
}

fn transfer_remote<'a>(args: &[&'a str]) -> (remote: Result<&'a str, &'static str>)
    ensures remote == if args.len() == 0 { Err("missing remote") } else { Ok(args@[0]) },
{
    if args.len() == 0 { Err("missing remote") } else { Ok(args[0]) }
}

fn fetch_spec<'a>(args: &[&'a str]) -> (spec: &'a str)
    ensures spec == if args.len() > 1 { args@[1] } else { "dev" },
{
    if args.len() > 1 { args[1] } else { "dev" }
}

fn transfer_pair<'a>(raw: &'a str, pair: Option<(&'a str, &'a str)>, fetch: bool)
    -> (out: (&'a str, &'a str))
    ensures out == match pair {
        Some(parts) => parts,
        None => (raw, if fetch { "FETCH_HEAD" } else { raw }),
    },
{
    match pair {
        Some(parts) => parts,
        None => if fetch { (raw, "FETCH_HEAD") } else { (raw, raw) },
    }
}

fn track_fetch(to: &str) -> (track: bool)
    ensures track == (to@ == "FETCH_HEAD"@),
{
    to == "FETCH_HEAD"
}

fn lease_pair<'a>(pair: Option<(&'a str, &'a str)>)
    -> (r: Result<(&'a str, &'a str), &'static str>)
    ensures r == match pair { Some(parts) => Ok(parts), None => Err("missing fixture lease") },
{
    match pair { Some(parts) => Ok(parts), None => Err("missing fixture lease") }
}

fn push_branch(to: &str) -> (short: bool)
    ensures short == !has_prefix(to, "refs/"),
{
    !literal_prefix(to.as_bytes(), "refs/".as_bytes())
}

fn push_flags(args: &[&str]) -> (flags: (bool, bool, bool))
    ensures
        flags.0 == (exists|k:int| 0 <= k < args.len() && (#[trigger] args@[k])@ == "--delete"@),
        flags.1 == (exists|k:int| 0 <= k < args.len() &&
            ((#[trigger] args@[k])@ == "--force"@ || args@[k]@ == "-f"@)),
        flags.2 == (exists|k:int| 0 <= k < args.len() && has_prefix(#[trigger] args@[k], "--force-with-lease=")),
{
    let mut delete = false;
    let mut force = false;
    let mut lease = false;
    let mut i = 0usize;
    while i < args.len()
        invariant i <= args.len(),
            delete == (exists|k:int| 0 <= k < i && (#[trigger] args@[k])@ == "--delete"@),
            force == (exists|k:int| 0 <= k < i &&
                ((#[trigger] args@[k])@ == "--force"@ || args@[k]@ == "-f"@)),
            lease == (exists|k:int| 0 <= k < i && has_prefix(#[trigger] args@[k], "--force-with-lease=")),
        decreases args.len() - i,
    {
        let arg = args[i];
        delete = delete || arg == "--delete";
        force = force || arg == "--force" || arg == "-f";
        lease = lease || literal_prefix(arg.as_bytes(), "--force-with-lease=".as_bytes());
        i += 1;
    }
    (delete, force, lease)
}

pub fn lease_allows(reference: &str, target: &str, current: &str, expected: &str) -> (ok: bool)
    ensures ok == (reference@ != target@ || current@ == expected@),
{
    reference != target || current == expected
}

pub fn push_effect(empty: bool, delete: bool, plus: bool, force: bool, lease: bool)
    -> (write: Option<bool>)
    ensures write == if empty || delete { None } else { Some(plus || force || lease) },
{
    if empty || delete { None } else { Some(plus || force || lease) }
}

pub fn ref_effect(name: &str, branch: &str, delete: bool, compare_ok: bool)
    -> (effect: Result<Option<bool>, &'static str>)
    ensures match effect {
        Err(reason) => !compare_ok && reason@ == "fixture update-ref compare failed"@,
        Ok(None) => compare_ok && delete,
        Ok(Some(head)) => compare_ok && !delete && head == (name@ == branch@ || name@ == "HEAD"@),
    },
{
    if !compare_ok { Err("fixture update-ref compare failed") }
    else if delete { Ok(None) }
    else { Ok(Some(name == branch || name == "HEAD")) }
}

/// Reconcile paths including deletions. Both changed differently means
/// conflict, with the current index entry preserved.
pub fn merge_entry<T>(ours: T, theirs: T, same: bool, ours_base: bool, theirs_base: bool)
    -> (selected: (T, bool))
    ensures selected.0 == if ours_base && !same && !theirs_base { theirs } else { ours },
        selected.1 == (!same && !ours_base && !theirs_base),
{
    if same || theirs_base { (ours, false) }
    else if ours_base { (theirs, false) }
    else { (ours, true) }
}

pub fn apply_change(same_base: bool, already_applied: bool) -> (ok: bool)
    ensures ok == (same_base || already_applied),
{
    same_base || already_applied
}

pub fn stage_path(all: bool, exact: bool, from_stdin: bool, descendant: bool) -> (selected: bool)
    ensures selected == (all || exact || (!from_stdin && descendant)),
{
    all || exact || (!from_stdin && descendant)
}

spec fn stage_match(path: Seq<u8>, selector: Seq<u8>, exact_only: bool) -> bool {
    path == selector || (!exact_only && selector.len() < path.len()
        && path.take(selector.len() as int) == selector && path[selector.len() as int] == SLASH)
}

fn stage_operand(path: &[u8], selector: &[u8], exact_only: bool) -> (selected: bool)
    ensures selected == stage_match(path@, selector@, exact_only),
{
    let below = !exact_only && selector.len() < path.len()
        && path[selector.len()] == SLASH && literal_prefix(path, selector);
    stage_path(false, same_bytes(path, selector), exact_only, below)
}

fn stage_selected(path: &[u8], args: &[&str], all: bool, exact_only: bool) -> (yes: bool)
    ensures yes == (all || (exists|i:int| 0 <= i < args.len()
        && stage_match(path@, #[trigger] args@[i].spec_bytes(), exact_only))),
{
    if all { return true; }
    let mut i = 0usize;
    while i < args.len()
        invariant i <= args.len(),
            forall|j:int| 0 <= j < i ==> !stage_match(path@, #[trigger] args@[j].spec_bytes(), exact_only),
        decreases args.len() - i,
    {
        if stage_operand(path, args[i].as_bytes(), exact_only) { return true; }
        i += 1;
    }
    false
}

pub fn accept_ignored(force: bool, ignored: bool, is_tracked: bool) -> (accept: bool)
    ensures accept == (force || !ignored || is_tracked),
{
    force || !ignored || is_tracked
}

pub open spec fn auto_flag(s: &str) -> bool {
    s@ == "-a"@ || s@ == "-am"@ || s@ == "-qam"@ || s@ == "-aqm"@ || s@ == "-qa"@
}

fn stage_tracked(args: &[&str]) -> (yes: bool)
    ensures yes == (exists|k:int| 0 <= k < args.len() && auto_flag(#[trigger] args@[k])),
{
    let mut i = 0usize;
    while i < args.len()
        invariant i <= args.len(), forall|k:int| 0 <= k < i ==> !auto_flag(#[trigger] args@[k]),
        decreases args.len() - i,
    {
        let arg = args[i];
        if arg == "-a" || arg == "-am" || arg == "-qam" || arg == "-aqm" || arg == "-qa" {
            assert(auto_flag(args@[i as int]));
            return true;
        }
        i += 1;
    }
    false
}

pub open spec fn parent_names<'a>(args: Seq<&'a str>, i: int, acc: Seq<&'a str>) -> Seq<&'a str>
    decreases args.len() - i,
{
    if i < 0 || i+1 >= args.len() { acc }
    else {
        parent_names(args, i+1, if args[i]@ == "-p"@ { acc.push(args[i+1]) } else { acc })
    }
}

fn tree_parents<'a>(args: &[&'a str]) -> (names: Vec<&'a str>)
    ensures names@ == parent_names(args@, 0, Seq::empty()),
{
    let mut names = Vec::new();
    let mut i = 0usize;
    while i < args.len() && i + 1 < args.len()
        invariant i <= args.len(),
            parent_names(args@, 0, Seq::empty()) == parent_names(args@, i as int, names@),
        decreases args.len() - i,
    {
        if args[i] == "-p" { names.push(args[i+1]); }
        i += 1;
    }
    names
}

pub fn commit_parents<T>(amend: bool, previous: Option<Vec<T>>, head: Option<T>)
    -> (parents: Result<Vec<T>, &'static str>)
    ensures match parents {
        Err(reason) => amend && previous.is_none() && reason@ == "cannot amend an unborn fixture HEAD"@,
        Ok(ids) => if amend { previous == Some(ids) } else {
            match head { None => ids.len() == 0, Some(oid) => ids@ == seq![oid] }
        },
    },
{
    if amend {
        match previous { Some(ids) => Ok(ids), None => Err("cannot amend an unborn fixture HEAD") }
    } else {
        let mut ids = Vec::new();
        if let Some(oid) = head { ids.push(oid); }
        Ok(ids)
    }
}

/// Repository operations after the initial version, init and clone cases.
/// Specialized requests take precedence over the general diff and worktree handlers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add, Commit, CommitTree, RevParse, Show, LsTree, CatFile, LsFiles,
    ConfigFormat, ConfigAdd, ConfigSet, ConfigGet, DiffNames, UpdateIndex, UpdateRef, Restore,
    Reset, Checkout, Status, AddWorktree, Tag, Apply, Symbolic, Branch,
    ShowRefs, Remote, LsRemote, Transfer, IsAncestor, Independent, RevList, Merge,
    WriteTree, ReadTree, Move, Remove, Replace, Diff, Reflog, Worktree,
    Unsupported,
}

pub open spec fn requested_operation(command: Seq<char>, n: usize, x: Seq<char>, y: Seq<char>,
    z: Seq<char>, w: Seq<char>, dash: bool, options: bool) -> Operation {
    use Operation::*;
    if command == "add"@ { Add }
        else if command == "commit"@ { Commit }
        else if command == "commit-tree"@ { CommitTree }
        else if command == "rev-parse"@ { RevParse }
        else if command == "show"@ && n == 2 { Show }
        else if command == "ls-tree"@ { LsTree }
        else if command == "cat-file"@ { CatFile }
        else if command == "ls-files"@ { LsFiles }
        else if command == "config"@ && n == 4 && x == "--local"@ && y == "--get"@ && z == "core.repositoryformatversion"@ { ConfigFormat }
        else if command == "config"@ && n == 4 && x == "--add"@ { ConfigAdd }
        else if command == "config"@ && n == 3 && !dash { ConfigSet }
        else if command == "config"@ && n == 3 && x == "--get"@ { ConfigGet }
        else if command == "diff"@ && n == 4 && x == "--name-only"@ && z == "--"@ { DiffNames }
        else if command == "update-index"@ { UpdateIndex }
        else if command == "update-ref"@ { UpdateRef }
        else if command == "restore"@ && n > 1 && options { Restore }
        else if command == "reset"@ && n == 3 && (x == "--mixed"@ || x == "--hard"@ || x == "--soft"@) { Reset }
        else if command == "checkout"@ || command == "switch"@ { Checkout }
        else if command == "status"@ && options { Status }
        else if command == "worktree"@ && n > 1 && x == "add"@ { AddWorktree }
        else if command == "tag"@ && n == 6 && x == "-a"@ && z == "-m"@ { Tag }
        else if command == "apply"@ && n == 5 && x == "--3way"@ && y == "--index"@ && z == "--binary"@ && w == "-"@ { Apply }
        else if command == "symbolic-ref"@ { Symbolic }
        else if command == "branch"@ { Branch }
        else if command == "show-ref"@ || command == "for-each-ref"@ { ShowRefs }
        else if command == "remote"@ { Remote }
        else if command == "ls-remote"@ { LsRemote }
        else if command == "push"@ || command == "fetch"@ { Transfer }
        else if command == "merge-base"@ && n == 4 && x == "--is-ancestor"@ { IsAncestor }
        else if command == "merge-base"@ && n >= 3 && x == "--independent"@ { Independent }
        else if command == "rev-list"@ { RevList }
        else if command == "merge"@ { Merge }
        else if command == "write-tree"@ && n == 1 { WriteTree }
        else if command == "read-tree"@ { ReadTree }
        else if command == "mv"@ && n == 3 { Move }
        else if command == "rm"@ && n == 2 { Remove }
        else if command == "replace"@ && n == 3 { Replace }
        else if command == "diff"@ { Diff }
        else if command == "reflog"@ { Reflog }
        else if command == "worktree"@ { Worktree }
        else { Unsupported }
}

pub open spec fn argument(a: Seq<&str>, i: int) -> Seq<char> {
    if 0 <= i < a.len() { a[i]@ } else { ""@ }
}

fn at<'a>(a: &[&'a str], i: usize) -> (value: &'a str)
    ensures value@ == argument(a@, i as int),
        i < a.len() ==> value == a@[i as int],
        i >= a.len() ==> value == "",
{
    if i < a.len() { a[i] } else { "" }
}

pub open spec fn valid_options(a: Seq<&str>) -> bool {
    if a.len() > 0 && (a[0]@ == "restore"@ || a[0]@ == "status"@) {
        forall|j: int| 1 <= j < a.len() ==> option_rule(a[0], #[trigger] a[j], is_option(a[j]))
    } else { true }
}

pub fn operation(args: &[&str]) -> (selected: Operation)
    ensures selected == requested_operation(argument(args@, 0), args.len(), argument(args@, 1),
        argument(args@, 2), argument(args@, 3), argument(args@, 4), is_option(if args.len() > 1 { args@[1] } else { "" }),
        valid_options(args@)),
{
    let command = at(args, 0);
    let options = if args.len() > 0 && (command == "restore" || command == "status") {
        let tail = vstd::slice::slice_subrange(args, 1, args.len());
        let valid = check_options(command, tail);
        proof {
            if valid {
                assert forall|j: int| 1 <= j < args.len() implies
                    option_rule(args@[0], #[trigger] args@[j], is_option(args@[j])) by {
                    assert(tail@[j-1] == args@[j]);
                }
            } else {
                let j = choose|i: int| 0 <= i < tail.len()
                    && !option_rule(command, #[trigger] tail@[i], is_option(tail@[i]));
                assert(tail@[j] == args@[j+1]);
            }
        }
        valid
    } else { true };
    assert(options == valid_options(args@));
    select_operation(command, args.len(), at(args, 1), at(args, 2), at(args, 3), at(args, 4), options)
}

fn select_operation(command: &str, n: usize, x: &str, y: &str, z: &str, w: &str,
    options: bool) -> (selected: Operation)
    ensures selected == requested_operation(command@, n, x@, y@, z@, w@, is_option(x), options),
{
    use Operation::*;
    let bytes = x.as_bytes();
    let dash = bytes.len() > 0 && bytes[0] == b'-';
    if command == "add" { Add }
        else if command == "commit" { Commit }
        else if command == "commit-tree" { CommitTree }
        else if command == "rev-parse" { RevParse }
        else if command == "show" && n == 2 { Show }
        else if command == "ls-tree" { LsTree }
        else if command == "cat-file" { CatFile }
        else if command == "ls-files" { LsFiles }
        else if command == "config" && n == 4 && x == "--local" && y == "--get" && z == "core.repositoryformatversion" { ConfigFormat }
        else if command == "config" && n == 4 && x == "--add" { ConfigAdd }
        else if command == "config" && n == 3 && !dash { ConfigSet }
        else if command == "config" && n == 3 && x == "--get" { ConfigGet }
        else if command == "diff" && n == 4 && x == "--name-only" && z == "--" { DiffNames }
        else if command == "update-index" { UpdateIndex }
        else if command == "update-ref" { UpdateRef }
        else if command == "restore" && n > 1 && options { Restore }
        else if command == "reset" && n == 3 && (x == "--mixed" || x == "--hard" || x == "--soft") { Reset }
        else if command == "checkout" || command == "switch" { Checkout }
        else if command == "status" && options { Status }
        else if command == "worktree" && n > 1 && x == "add" { AddWorktree }
        else if command == "tag" && n == 6 && x == "-a" && z == "-m" { Tag }
        else if command == "apply" && n == 5 && x == "--3way" && y == "--index" && z == "--binary" && w == "-" { Apply }
        else if command == "symbolic-ref" { Symbolic }
        else if command == "branch" { Branch }
        else if command == "show-ref" || command == "for-each-ref" { ShowRefs }
        else if command == "remote" { Remote }
        else if command == "ls-remote" { LsRemote }
        else if command == "push" || command == "fetch" { Transfer }
        else if command == "merge-base" && n == 4 && x == "--is-ancestor" { IsAncestor }
        else if command == "merge-base" && n >= 3 && x == "--independent" { Independent }
        else if command == "rev-list" { RevList }
        else if command == "merge" { Merge }
        else if command == "write-tree" && n == 1 { WriteTree }
        else if command == "read-tree" { ReadTree }
        else if command == "mv" && n == 3 { Move }
        else if command == "rm" && n == 2 { Remove }
        else if command == "replace" && n == 3 { Replace }
        else if command == "diff" { Diff }
        else if command == "reflog" { Reflog }
        else if command == "worktree" { Worktree }
        else { Unsupported }
}

pub open spec fn worktree_plan<'a>(a: Seq<&'a str>, i: int, paths: Seq<&'a str>,
    branch: Option<&'a str>, reason: Option<&'a str>)
    -> Result<(Seq<&'a str>, Option<&'a str>, Option<&'a str>), &'static str>
    decreases a.len() - i,
{
    if i < 0 || i >= a.len() { Ok((paths, branch, reason)) }
    else {
        let v = a[i]@;
        if v == "--"@ { Ok((a.skip(i+1), branch, reason)) }
        else if v == "-b"@ || v == "-B"@ || v == "-qb"@ {
            if i+1 == a.len() || a[i+1]@ == "--"@ { Err("missing worktree branch") }
            else { worktree_plan(a, i+2, paths, if branch.is_some() { branch } else { Some(a[i+1]) }, reason) }
        } else if v == "--reason"@ {
            if i+1 == a.len() || a[i+1]@ == "--"@ { Err("missing worktree reason") }
            else { worktree_plan(a, i+2, paths, branch, if reason.is_some() { reason } else { Some(a[i+1]) }) }
        } else if is_option(a[i]) { worktree_plan(a, i+1, paths, branch, reason) }
        else { worktree_plan(a, i+1, paths.push(a[i]), branch, reason) }
    }
}

/// A missing option value must fail before any directory, gitfile or lock is written.
pub fn parse_worktree<'a>(a: &[&'a str])
    -> (r: Result<(Vec<&'a str>, Option<&'a str>, Option<&'a str>), &'static str>)
    ensures worktree_plan(a@, 0, Seq::empty(), None, None) == match r {
        Err(e) => Err(e),
        Ok((paths, branch, reason)) => Ok((paths@, branch, reason)),
    },
{
    let mut paths = Vec::new();
    let mut branch = None;
    let mut reason = None;
    let mut i = 0usize;
    while i < a.len()
        invariant i <= a.len(), worktree_plan(a@, 0, Seq::empty(), None, None)
            == worktree_plan(a@, i as int, paths@, branch, reason),
        decreases a.len() - i,
    {
        let v = a[i];
        if v == "--" {
            let mut rest = Vec::new();
            let mut j = i + 1;
            while j < a.len()
                invariant i < j <= a.len(), rest@ == a@.subrange(i+1, j as int),
                decreases a.len() - j,
            {
                rest.push(a[j]);
                j += 1;
                assert(rest@ =~= a@.subrange(i+1, j as int));
            }
            assert(rest@ =~= a@.skip(i+1));
            return Ok((rest, branch, reason));
        } else if v == "-b" || v == "-B" || v == "-qb" {
            if i+1 == a.len() || a[i+1] == "--" { return Err("missing worktree branch"); }
            if branch.is_none() { branch = Some(a[i+1]); }
            i += 2;
        } else if v == "--reason" {
            if i+1 == a.len() || a[i+1] == "--" { return Err("missing worktree reason"); }
            if reason.is_none() { reason = Some(a[i+1]); }
            i += 2;
        } else {
            let bytes = v.as_bytes();
            if bytes.len() == 0 || bytes[0] != b'-' { paths.push(v); }
            i += 1;
        }
    }
    Ok((paths, branch, reason))
}

pub enum WorktreeAction { List, Add, Lock(bool), Remove, Prune, Repair, Move, Unknown }

pub fn worktree_action(name: &str) -> (action: WorktreeAction)
    ensures action == if name@ == "list"@ { WorktreeAction::List }
        else if name@ == "add"@ { WorktreeAction::Add }
        else if name@ == "lock"@ { WorktreeAction::Lock(true) }
        else if name@ == "unlock"@ { WorktreeAction::Lock(false) }
        else if name@ == "remove"@ { WorktreeAction::Remove }
        else if name@ == "prune"@ { WorktreeAction::Prune }
        else if name@ == "repair"@ { WorktreeAction::Repair }
        else if name@ == "move"@ { WorktreeAction::Move }
        else { WorktreeAction::Unknown },
{
    use WorktreeAction::*;
    if name == "list" { List }
    else if name == "add" { Add }
    else if name == "lock" { Lock(true) }
    else if name == "unlock" { Lock(false) }
    else if name == "remove" { Remove }
    else if name == "prune" { Prune }
    else if name == "repair" { Repair }
    else if name == "move" { Move }
    else { Unknown }
}

fn linked_target<'a>(args: &[&'a str]) -> (out: Result<(&'a str, &'a str), &'static str>)
    ensures out == if args.len() == 0 { Err("missing worktree path") }
        else if args.len() == 1 { Ok((args@[0], "HEAD")) }
        else { Ok((args@[0], args@[1])) },
{
    if args.is_empty() { return Err("missing worktree path"); }
    let revision = if args.len() == 1 { "HEAD" } else { args[1] };
    Ok((args[0], revision))
}

pub fn linked_branch<'a>(new: Option<&'a str>, detached: bool, revision: &'a str)
    -> (name: Option<&'a str>)
    ensures name == if new.is_some() { new } else if detached { None } else { Some(revision) },
{
    match new { Some(v) => Some(v), None => if detached { None } else { Some(revision) } }
}

pub fn file_mode(link: bool, executable: bool) -> (mode: &'static str)
    ensures mode@ == if link { "120000"@ } else if executable { "100755"@ } else { "100644"@ },
{
    if link { "120000" } else if executable { "100755" } else { "100644" }
}

pub fn traversal_entry(git: bool, root: bool, state: bool) -> (include: bool)
    ensures include == (!git && !(root && state)),
{
    !git && (!root || !state)
}

pub fn object_format(width: usize) -> (format: &'static str)
    ensures format@ == if width == 64 { "sha256"@ } else { "sha1"@ },
{
    if width == 64 { "sha256" } else { "sha1" }
}

pub fn materialization(mode: &str) -> (permissions: Option<u32>)
    ensures permissions == if mode@ == "120000"@ { None }
        else if mode@ == "100755"@ { Some(493u32) } else { Some(420u32) },
{
    if mode == "120000" { None } else if mode == "100755" { Some(0o755) } else { Some(0o644) }
}

#[verifier::prophetic]
spec fn performed<E,F: FnOnce() -> Result<(),E>>(operation: F) -> bool {
    exists|v:()| #[trigger] operation.ensures((), Ok(v))
}

fn install_entry<E, R, L, W, P>(mode: &str, present: bool, remove: R, link: L, write: W, chmod: P)
    -> (out: Result<(), E>)
    where R: FnOnce() -> Result<(), E>, L: FnOnce() -> Result<(), E>,
        W: FnOnce() -> Result<(), E>, P: FnOnce(u32) -> Result<(), E>,
    requires present ==> remove.requires(()),
        mode@ == "120000"@ ==> link.requires(()),
        mode@ != "120000"@ ==> write.requires(())
            && chmod.requires((if mode@ == "100755"@ { 493u32 } else { 420u32 },)),
    ensures (present && out.is_err() && remove.ensures((), out)) ||
        ((!present || performed(remove)) && if mode@ == "120000"@ {
            link.ensures((), out)
        } else {
            (out.is_err() && write.ensures((), out)) ||
                (performed(write) &&
                    chmod.ensures((if mode@ == "100755"@ { 493u32 } else { 420u32 },), out))
        }),
{
    if present { remove()?; }
    match materialization(mode) {
        None => link(),
        Some(bits) => {
            write()?;
            chmod(bits)
        }
    }
}

#[cfg_attr(not(verus_keep_ghost), derive(Clone, Default, serde::Deserialize, serde::Serialize, PartialEq, Eq))]
struct Entry {
    mode: String,
    oid: String,
}
impl Entry {
    fn fields(&self) -> (pair: (&str, &str))
        ensures pair.0@ == self.mode@, pair.1@ == self.oid@,
    {
        (self.mode.as_str(), self.oid.as_str())
    }
}

pub fn reset_effect(mode: &str) -> (state: (bool, bool))
    ensures state.0 == (mode@ == "--hard"@),
        state.1 == (mode@ != "--hard"@ && mode@ != "--soft"@),
{
    let hard = mode == "--hard";
    (hard, !hard && mode != "--soft")
}

pub enum ObjectKind { Commit, Tag, Tree, Blob }

pub fn object_kind(commit: bool, tag: bool, tree: bool) -> (kind: ObjectKind)
    ensures kind == if commit { ObjectKind::Commit } else if tag { ObjectKind::Tag }
        else if tree { ObjectKind::Tree } else { ObjectKind::Blob },
{
    if commit { ObjectKind::Commit } else if tag { ObjectKind::Tag }
    else if tree { ObjectKind::Tree } else { ObjectKind::Blob }
}

pub fn ref_name<'a, B, R>(name: &'a str, head: &'a str, direct: Option<&'a str>, branch: B, remote: R)
    -> (value: &'a str)
where B: FnOnce() -> Option<&'a str>, R: FnOnce() -> Option<&'a str>,
    requires branch.requires(()), remote.requires(()),
    ensures if name@ == "HEAD"@ { value == head }
        else if direct.is_some() { direct == Some(value) }
        else {
            exists|local: Option<&str>| #[trigger] branch.ensures((), local) && match local {
                Some(id) => value == id,
                None => exists|other: Option<&str>| #[trigger] remote.ensures((), other)
                    && value == match other { Some(id) => id, None => name },
            }
        },
{
    if name == "HEAD" { return head; }
    if let Some(id) = direct { return id; }
    if let Some(id) = branch() { return id; }
    match remote() { Some(id) => id, None => name }
}

pub fn tree_query<'a>(args: &[&'a str]) -> (reply: Option<(&'a str, Option<&'a str>)>)
    ensures reply == if args.len() == 4 && args@[1]@ == "-rz"@ && args@[2]@ == "--full-tree"@ {
            Some((args@[3], None))
        } else if args.len() == 5 && (args@[1]@ == "-z"@ || args@[1]@ == "-rz"@) && args@[3]@ == "--"@ {
            Some((args@[2], Some(args@[4])))
        } else { None },
{
    if args.len() == 4 && args[1] == "-rz" && args[2] == "--full-tree" {
        Some((args[3], None))
    } else if args.len() == 5 && (args[1] == "-z" || args[1] == "-rz") && args[3] == "--" {
        Some((args[2], Some(args[4])))
    } else { None }
}

pub const SLASH: u8 = 47;
pub const STAR: u8 = 42;
pub const DOT: u8 = 46;
pub const COMMENT: u8 = 35;
pub const CR: u8 = 13;
pub const LF: u8 = 10;

pub fn deletion_query(a: &[&str]) -> (yes: bool)
    ensures yes == (a.len() == 9 && a[1]@ == "--cached"@ && a[2]@ == "--name-only"@ &&
        a[3]@ == "-z"@ && a[4]@ == "--no-renames"@ && a[5]@ == "--ignore-submodules=none"@ &&
        a[6]@ == "--diff-filter=D"@ && a[7]@ == "--"@),
{
    a.len() == 9 && a[1] == "--cached" && a[2] == "--name-only" && a[3] == "-z" &&
        a[4] == "--no-renames" && a[5] == "--ignore-submodules=none" &&
        a[6] == "--diff-filter=D" && a[7] == "--"
}

pub fn deleted_path(present: bool, path: &[u8], selector: &[u8]) -> (show: bool)
    ensures ({
        let end = after_last_non_slash(selector@, 0, selector.len() as int);
        show == (!present && (path@ == selector@ || (end < path.len()
            && path@.take(end) == selector@.take(end) && path@[end] == SLASH)))
    }),
{
    !present && literal_path(path, selector)
}

pub enum DiffTarget { Working, Revision, Index, Invalid }

pub fn diff_target(revisions: usize, cached: bool) -> (target: DiffTarget)
    ensures target == if revisions == 0 { DiffTarget::Working }
        else if revisions == 2 { DiffTarget::Revision }
        else if cached { DiffTarget::Index }
        else { DiffTarget::Invalid },
{
    if revisions == 0 { DiffTarget::Working }
    else if revisions == 2 { DiffTarget::Revision }
    else if cached { DiffTarget::Index }
    else { DiffTarget::Invalid }
}

pub enum DiffRow { Skip, Patch, Name(u8), Invalid }

pub fn diff_row<F: FnOnce() -> bool>(same: bool, include: F, binary: bool, names: bool, nul: bool)
    -> (row: DiffRow)
    requires !same ==> include.requires(()),
    ensures match row {
        DiffRow::Skip => same || include.ensures((), false),
        DiffRow::Patch => !same && include.ensures((), true) && binary,
        DiffRow::Name(end) => !same && include.ensures((), true) && !binary && names &&
            end == if nul { 0u8 } else { 10u8 },
        DiffRow::Invalid => !same && include.ensures((), true) && !binary && !names,
    },
{
    if same || !include() { DiffRow::Skip }
    else if binary { DiffRow::Patch }
    else if names { DiffRow::Name(if nul { 0 } else { 10 }) }
    else { DiffRow::Invalid }
}

pub fn reject_conflicts(unmerged: usize, diagnostic: &'static str) -> (out: Result<(), &'static str>)
    ensures out == if unmerged == 0 { Ok(()) } else { Err(diagnostic) },
{
    if unmerged > 0 { Err(diagnostic) } else { Ok(()) }
}

pub enum DiffSource { Index, Hidden, Worktree }

pub fn diff_source(cached: bool, flag: Option<&str>) -> (source: DiffSource)
    ensures match source {
        DiffSource::Index => cached,
        DiffSource::Hidden => !cached && match flag {
            Some(f) => f@ == "h"@ || f@ == "S"@, None => false,
        },
        DiffSource::Worktree => !cached && match flag {
            Some(f) => f@ != "h"@ && f@ != "S"@, None => true,
        },
    },
{
    if cached { return DiffSource::Index; }
    if let Some(flag) = flag {
        if flag == "h" || flag == "S" {
            return DiffSource::Hidden;
        }
    }
    DiffSource::Worktree
}

pub open spec fn normalized_prefix(bytes: Seq<u8>, end: int) -> Seq<u8>
    decreases end,
{
    if 0 < end <= bytes.len() {
        let prefix = normalized_prefix(bytes, end - 1);
        if bytes[end - 1] == CR && end < bytes.len() && bytes[end] == LF {
            prefix
        } else { prefix.push(bytes[end - 1]) }
    } else { Seq::empty() }
}

/// Drop only the CR immediately before an LF when a fixture text attribute applies.
pub fn normalize_text(bytes: &[u8]) -> (result: Vec<u8>)
    ensures result@ == normalized_prefix(bytes@, bytes.len() as int),
{
    let mut result = Vec::new();
    let mut i = 0;
    while i < bytes.len()
        invariant i <= bytes.len(), result@ == normalized_prefix(bytes@, i as int),
        decreases bytes.len() - i,
    {
        if bytes[i] != CR || i + 1 == bytes.len() || bytes[i + 1] != LF {
            result.push(bytes[i]);
        }
        i += 1;
    }
    result
}

/// Each entry is the observed (mode, object ID). Configuration only affects mode.
pub fn diff_entry_changed(before: Option<(&str, &str)>, after: Option<(&str, &str)>,
                          cached: bool, symlinks: bool, filemode: bool) -> (changed: bool)
    ensures changed == match (before, after) {
        (None, None) => false,
        (Some((old_mode, old_oid)), Some((new_mode, new_oid))) =>
            old_oid@ != new_oid@ || (filemode && old_mode@ != new_mode@
                && (cached || symlinks || old_mode@ != "120000"@ || new_mode@ != "100644"@)),
        _ => true,
    },
{
    match (before, after) {
        (Some((old_mode, old_oid)), Some((new_mode, new_oid))) => {
            if old_oid != new_oid { return true; }
            if !filemode || old_mode == new_mode { return false; }
            cached || symlinks || old_mode != "120000" || new_mode != "100644"
        },
        (None, None) => false,
        _ => true,
    }
}

fn status_observation<T, E>(read: Result<T, (E, bool, bool, bool)>)
    -> (out: Result<Option<T>, E>)
    ensures match read {
        Ok(value) => out == Ok(Some(value)),
        Err((error, missing, not_dir, is_dir)) => if missing || not_dir || is_dir {
            out == Ok(None)
        } else { out == Err(error) },
    },
{
    match read {
        Ok(value) => Ok(Some(value)),
        Err((_, true, _, _)) | Err((_, _, true, _)) | Err((_, _, _, true)) => Ok(None),
        Err((error, _, _, _)) => Err(error),
    }
}

/// Porcelain reports independent HEAD-to-index and index-to-worktree changes.
pub fn status_tracked(
    head: Option<(&str, &str)>,
    index: Option<(&str, &str)>,
    observed: Option<(&str, &str)>,
    core_filemode: Option<&str>,
) -> (record: Option<(u8, u8)>)
    ensures ({
        let staged = match (head, index) {
            (None, Some(_)) => 'A' as u8,
            (Some(_), None) => 'D' as u8,
            (Some((old_mode, old_oid)), Some((new_mode, new_oid))) =>
                if old_oid@ != new_oid@ || old_mode@ != new_mode@ { 'M' as u8 } else { ' ' as u8 },
            (None, None) => ' ' as u8,
        };
        let honor_mode = match core_filemode {
            Some(value) => value@ != "false"@,
            None => true,
        };
        let working = match (index, observed) {
            (Some(_), None) => 'D' as u8,
            (Some((old_mode, old_oid)), Some((new_mode, new_oid))) =>
                if old_oid@ != new_oid@ || (honor_mode && old_mode@ != new_mode@) {
                    'M' as u8
                } else { ' ' as u8 },
            (None, _) => ' ' as u8,
        };
        if staged == ' ' as u8 && working == ' ' as u8 {
            record.is_none()
        } else {
            record == Some((staged, working))
        }
    }),
{
    let staged = match (head, index) {
        (None, Some(_)) => 'A' as u8,
        (Some(_), None) => 'D' as u8,
        _ if diff_entry_changed(head, index, true, true, true) => 'M' as u8,
        _ => ' ' as u8,
    };
    let honor_mode = match core_filemode {
        Some(value) => value != "false",
        None => true,
    };
    let working = match (index, observed) {
        (None, _) => ' ' as u8,
        (Some(_), None) => 'D' as u8,
        // Status observes the mode supplied by entry even for a symlink transition.
        _ if diff_entry_changed(index, observed, false, true, honor_mode) => 'M' as u8,
        _ => ' ' as u8,
    };
    if staged == ' ' as u8 && working == ' ' as u8 { None } else { Some((staged, working)) }
}

pub fn status_untracked(is_tracked: bool, ignored: bool, report_ignored: bool) -> (record: Option<(u8, u8)>)
    ensures
        record.is_none() == (is_tracked || (ignored && !report_ignored)),
        record.is_some() ==> record.unwrap().0 == (if ignored { '!' as u8 } else { '?' as u8 })
            && record.unwrap().1 == record.unwrap().0,
{
    if is_tracked || (ignored && !report_ignored) {
        None
    } else if ignored {
        Some(('!' as u8, '!' as u8))
    } else {
        Some(('?' as u8, '?' as u8))
    }
}

pub fn status_terminator(nul: bool) -> (terminator: u8)
    ensures terminator == if nul { 0 } else { LF },
{
    if nul { 0 } else { LF }
}

/// A visited commit is always retained. Its physical parents enter the walk
/// only away from the requested depth, and a root never marks a boundary.
pub fn depth_step(depth: Option<usize>, level: usize, has_parents: bool)
    -> (step: (bool, bool))
    ensures
        step.0 == (has_parents && depth != Some(level)),
        step.1 == (has_parents && depth == Some(level)),
{
    let at_depth = match depth {
        Some(limit) => limit == level,
        None => false,
    };
    (has_parents && !at_depth, has_parents && at_depth)
}

pub open spec fn parents_closed(graph: Map<Seq<char>, Seq<Seq<char>>>, ids: Set<Seq<char>>) -> bool {
    forall|k: Seq<char>, i: int| graph.contains_key(k) && ids.contains(k)
        && 0 <= i < graph[k].len() ==> ids.contains(#[trigger] graph[k][i])
}

/// Every closed set containing the tip contains exactly its ancestors or more.
pub open spec fn reached(graph: Map<Seq<char>, Seq<Seq<char>>>, tip: Seq<char>, id: Seq<char>) -> bool {
    forall|ids: Set<Seq<char>>| ids.contains(tip) && parents_closed(graph, ids) ==> ids.contains(id)
}

pub proof fn parent_reached(graph: Map<Seq<char>, Seq<Seq<char>>>, tip: Seq<char>, id: Seq<char>, i: int)
    requires reached(graph, tip, id), graph.contains_key(id), 0 <= i < graph[id].len(),
    ensures reached(graph, tip, graph[id][i]),
{
    assert forall|ids: Set<Seq<char>>| ids.contains(tip) && parents_closed(graph, ids)
        implies ids.contains(graph[id][i]) by { assert(ids.contains(id)); }
}

/// Search and shallow fetch share the same visited set. Only a fresh
/// registered commit can expand the stack, even for cyclic fixture data.
pub fn walk_history(parents: &BTreeMap<String, Vec<String>>, tip: &str, depth: Option<usize>, target: Option<&str>)
    -> (r: (BTreeSet<String>, BTreeSet<String>, bool))
    requires vstd::laws_cmp::obeys_cmp::<String>(), vstd::std_specs::btree::btree_map_inv(parents),
    ensures
        r.0.deep_view().contains(tip@),
        r.1.deep_view().subset_of(r.0.deep_view()),
        depth.is_none() ==> r.1.deep_view().is_empty(),
        forall|k: Seq<char>| #[trigger] r.0.deep_view().contains(k)
            ==> reached(parents.deep_view(), tip@, k),
        r.2 == (target matches Some(id) && r.0.deep_view().contains(id@)),
        !r.2 && depth.is_none() ==> parents_closed(parents.deep_view(), r.0.deep_view()),
{
    #[cfg(verus_keep_ghost)]
    use vstd::std_specs::btree::{btree_map_inv, btree_set_inv};
    proof {
        reveal(vstd::laws_cmp::obeys_cmp_ord);
        reveal(vstd::laws_cmp::obeys_cmp_partial_ord);
        vstd::std_specs::btree::lemma_btree_map_deepview_dom(*parents);
    }
    let ghost graph = parents.deep_view();
    let mut retained = BTreeSet::<String>::new();
    let mut boundary = BTreeSet::<String>::new();
    let mut pending = Vec::<(String, usize)>::new();
    pending.push((tip.to_string(), 1));
    assert(retained.deep_view() =~= Set::<Seq<char>>::empty());
    assert(boundary.deep_view() =~= Set::<Seq<char>>::empty());
    while pending.len() > 0
        invariant
            vstd::laws_cmp::obeys_cmp::<String>(), vstd::laws_cmp::obeys_cmp_deep_eq::<String>(),
            btree_map_inv(parents), btree_set_inv(&retained), btree_set_inv(&boundary),
            graph == parents.deep_view(),
            retained.deep_view().contains(tip@) || (pending.len() == 1 && pending@[0].0@ == tip@),
            boundary.deep_view().subset_of(retained.deep_view()),
            depth.is_none() ==> boundary.deep_view().is_empty(),
            target matches Some(id) ==> !retained.deep_view().contains(id@),
            forall|k: Seq<char>| #[trigger] retained.deep_view().contains(k) ==> reached(graph, tip@, k),
            forall|i: int| 0 <= i < pending.len() ==> reached(graph, tip@, (#[trigger] pending@[i]).0@),
            depth.is_none() ==> frontier(graph, retained.deep_view(), pending@),
        decreases graph.dom().difference(retained.deep_view()).len(), pending.len(),
    {
        let ghost start = pending@;
        let ghost before = retained.deep_view();
        let (oid, level) = pending.pop().unwrap();
        assert(start =~= pending@.push((oid,level)));
        let fresh = retained.insert(oid.clone());
        assert(retained.deep_view() == before.insert(oid@));
        assert(reached(graph, tip@, oid@));
        if let Some(goal) = target {
            if oid.as_str() == goal { return (retained, boundary, true); }
        }
        if !fresh {
            assert(before =~= retained.deep_view());
            proof { advance_frontier(graph, before, start, pending@, oid@, depth); }
            continue;
        }
        let Some(physical) = parents.get(&oid) else {
            assert(!graph.contains_key(oid@));
            assert(graph.dom().difference(retained.deep_view()) =~= graph.dom().difference(before));
            proof { advance_frontier(graph, before, start, pending@, oid@, depth); }
            continue;
        };
        assert(graph.contains_key(oid@));
        assert(physical.deep_view() == graph[oid@]);
        let (follow, mark) = depth_step(depth, level, !physical.is_empty());
        if mark { boundary.insert(oid.clone()); }
        let ghost prefix = pending@;
        let mut i = 0usize;
        let n = if follow { physical.len() } else { 0 };
        while i < n
            invariant i <= n <= physical.len(), graph.contains_key(oid@), graph[oid@] == physical.deep_view(),
                reached(graph, tip@, oid@), pending@.len() == prefix.len() + i,
                pending@.take(prefix.len() as int) == prefix,
                forall|j: int| 0 <= j < i ==> (#[trigger] pending@[prefix.len() + j]).0@ == graph[oid@][j],
                forall|j: int| 0 <= j < pending.len() ==> reached(graph, tip@, (#[trigger] pending@[j]).0@),
            decreases n - i,
        {
            proof { parent_reached(graph, tip@, oid@, i as int); }
            assert(physical@[i as int]@ == graph[oid@][i as int]);
            pending.push((physical[i].clone(), if level < usize::MAX { level + 1 } else { level }));
            assert(pending@.take(prefix.len() as int) =~= prefix);
            i += 1;
        }
        proof {
            advance_frontier(graph, before, start, pending@, oid@, depth);
            assert(graph.dom().difference(retained.deep_view()) =~= graph.dom().difference(before).remove(oid@));
        }
    }
    let ghost ids = retained.deep_view();
    if target.is_none() && depth.is_none() { assert(parents_closed(graph, ids)); }
    (retained, boundary, false)
}

pub open spec fn frontier(graph: Map<Seq<char>, Seq<Seq<char>>>, seen: Set<Seq<char>>, pending: Seq<(String,usize)>) -> bool {
    forall|k: Seq<char>, i: int| graph.contains_key(k) && seen.contains(k) && 0 <= i < graph[k].len() ==>
        seen.contains(#[trigger] graph[k][i]) || exists|j: int| 0 <= j < pending.len() && pending[j].0@ == graph[k][i]
}

pub proof fn advance_frontier(graph: Map<Seq<char>, Seq<Seq<char>>>, seen: Set<Seq<char>>,
    old_stack: Seq<(String,usize)>, stack: Seq<(String,usize)>, id: Seq<char>, depth: Option<usize>)
    requires
        depth.is_none() ==> frontier(graph, seen, old_stack),
        old_stack.len() > 0, old_stack.last().0@ == id,
        stack.len() >= old_stack.len() - 1,
        forall|i: int| 0 <= i < old_stack.len() - 1 ==> #[trigger] stack[i] == old_stack[i],
        !seen.contains(id) && graph.contains_key(id) && depth.is_none() ==> (
            stack.len() == old_stack.len() - 1 + graph[id].len()
            && forall|i:int| 0 <= i < graph[id].len() ==> (#[trigger] stack[old_stack.len()-1+i]).0@ == graph[id][i]),
    ensures depth.is_none() ==> frontier(graph, seen.insert(id), stack),
{
    if depth.is_some() { return; }
    assert forall|k: Seq<char>, i:int| graph.contains_key(k) && seen.insert(id).contains(k) && 0 <= i < graph[k].len()
        implies seen.insert(id).contains(#[trigger] graph[k][i]) || exists|j:int| 0 <= j < stack.len() && stack[j].0@ == graph[k][i] by {
        if !seen.contains(k) {
            assert(stack[old_stack.len()-1+i].0@ == graph[k][i]);
        } else if !seen.insert(id).contains(graph[k][i]) {
            let j = choose|j: int| 0 <= j < old_stack.len() && old_stack[j].0@ == graph[k][i];
            assert(j < old_stack.len() - 1);
            assert(stack[j] == old_stack[j]);
        }
    }
}

/// A shallow commit still carries its physical parents, but rev-list neither
/// follows nor emits them.
pub fn revision_parents<T>(shallow: bool, physical: Option<&Vec<T>>)
    -> (visible: Option<&Vec<T>>)
    ensures visible == if shallow { None } else { physical },
{
    if shallow { None } else { physical }
}

/// The two effects are ordered by the caller: clear the old boundary first,
/// then write a nonempty new boundary if a depth was requested.
pub fn fetch_shallow_effect(unshallow: bool, has_depth: bool, new_boundary_empty: bool)
    -> (effect: (bool, bool))
    ensures
        effect.0 == unshallow,
        effect.1 == (has_depth && !new_boundary_empty),
{
    (unshallow, has_depth && !new_boundary_empty)
}

/// No destination observation is needed when the object was already handled
/// in this fetch. An observed existing object needs no write.
pub fn fetch_object_destination<T>(observation: Option<(T, bool)>) -> (write: Option<T>)
    ensures write == match observation {
        Some((target, false)) => Some(target),
        _ => None,
    },
{
    match observation {
        Some((target, exists)) if !exists => Some(target),
        _ => None,
    }
}

pub enum CatFileOutput {
    Silent,
    Kind,
    Bytes,
}

/// None rejects a typed read before opening the object. Every accepted mode
/// still requires the object to be readable, including -e and -t.
pub fn cat_file_output(mode: &str, kind: &str) -> (output: Option<CatFileOutput>)
    ensures
        output == if mode@ == "-e"@ {
            Some(CatFileOutput::Silent)
        } else if mode@ == "-t"@ {
            Some(CatFileOutput::Kind)
        } else if mode@ == "-p"@ || mode@ == kind@ {
            Some(CatFileOutput::Bytes)
        } else {
            None
        },
{
    if mode == "-e" {
        Some(CatFileOutput::Silent)
    } else if mode == "-t" {
        Some(CatFileOutput::Kind)
    } else if mode == "-p" || mode == kind {
        Some(CatFileOutput::Bytes)
    } else {
        None
    }
}

pub open spec fn zero_ref(value: Seq<u8>) -> bool {
    forall|i: int| 0 <= i < value.len() ==> #[trigger] value[i] == 48u8
}

fn is_zero_ref(value: &[u8]) -> (zero: bool)
    ensures zero == zero_ref(value@),
{
    let mut index = 0;
    while index < value.len()
        invariant
            index <= value.len(),
            forall|i: int| 0 <= i < index ==> value@[i] == 48u8,
        decreases value.len() - index,
    {
        if value[index] != 48 {
            proof {
                assert(!zero_ref(value@)) by {
                    if zero_ref(value@) {
                        assert(value@[index as int] == 48u8);
                    }
                }
            }
            return false;
        }
        index += 1;
    }
    true
}

fn ref_operands<'a>(args: &[&'a str])
    -> (out: Result<(&'a str, bool, Option<&'a str>, Option<&'a str>), &'static str>)
    ensures out == if args.len() == 0 || (args@[0]@ == "-d"@ && args.len() == 1) {
            Err("missing update-ref name")
        } else {
            let delete = args@[0]@ == "-d"@;
            Ok((if delete { args@[1] } else { args@[0] }, delete,
                if delete || args.len() < 2 { None } else { Some(args@[1]) },
                if args.len() < 3 { None } else { Some(args@[2]) }))
        },
{
    let delete = args.len() > 0 && args[0] == "-d";
    let at = if delete { 1usize } else { 0usize };
    if at >= args.len() { return Err("missing update-ref name"); }
    let replacement = if !delete && args.len() > 1 { Some(args[1]) } else { None };
    let previous = if args.len() > 2 { Some(args[2]) } else { None };
    Ok((args[at], delete, replacement, previous))
}

fn observed_ref<'a>(name: &str, head: &'a str, stored: Option<&'a str>) -> (current: &'a str)
    ensures current == if name@ == "HEAD"@ { head }
        else { match stored { Some(value) => value, None => "" } },
{
    if name == "HEAD" { head } else { match stored { Some(value) => value, None => "" } }
}

/// A rejected compare takes precedence over decoding the replacement object.
pub fn ref_compare_allows(current: &[u8], expected: Option<&[u8]>) -> (allowed: bool)
    ensures allowed == match expected {
        None => true,
        Some(value) => current@ == value@ || (current.len() == 0 && zero_ref(value@)),
    },
{
    match expected {
        None => true,
        Some(value) => same_bytes(current, value) || (current.is_empty() && is_zero_ref(value)),
    }
}

pub fn ref_update_target<'a>(selected: &'a str, branch: &'a str, no_deref: bool) -> (target: &'a str)
    ensures target@ == if selected@ == "HEAD"@ && !no_deref && branch@ != ""@ { branch@ } else { selected@ },
{
    if selected == "HEAD" && !no_deref && branch != "" { branch }
    else { selected }
}

/// Only non-forced updates to an existing destination need ancestry evidence.
pub fn push_tip_to_check<T>(forced: bool, previous: Option<T>) -> (check: Option<T>)
    ensures check == if forced { None } else { previous },
{
    if forced { None } else { previous }
}

pub fn ancestor_result(found: bool) -> (result: Result<(), &'static str>)
    ensures result == if found { Ok(()) } else { Err("not a fixture ancestor") },
{
    if found { Ok(()) } else { Err("not a fixture ancestor") }
}

/// A tip is independent when no other supplied tip contains it.
pub fn independent_tip<F>(tip: &str, tips: &[String], ancestor: F) -> (keep: bool)
    where F: Fn(&str, &str) -> bool,
    requires forall|s: &str| #[trigger] ancestor.requires((tip, s)),
    ensures if keep {
        forall|k: int| 0 <= k < tips.len() ==> tip@ == (#[trigger] tips[k])@ ||
            (exists|s: &str| s@ == tips[k]@ && #[trigger] ancestor.ensures((tip, s), false))
    } else {
        exists|k: int, s: &str| 0 <= k < tips.len() && s@ == (#[trigger] tips[k])@ &&
            s@ != tip@ && #[trigger] ancestor.ensures((tip, s), true)
    },
{
    let mut i = 0;
    while i < tips.len()
        invariant
            i <= tips.len(),
            forall|s: &str| #[trigger] ancestor.requires((tip, s)),
            forall|k: int| 0 <= k < i ==> tip@ == (#[trigger] tips[k])@ ||
                (exists|s: &str| s@ == tips[k]@ && #[trigger] ancestor.ensures((tip, s), false)),
        decreases tips.len() - i,
    {
        let other = tips[i].as_str();
        if other != tip && ancestor(tip, other) { return false; }
        i += 1;
    }
    true
}

/// Excluded history never advances the visited set.
pub fn select_revision(seen: &mut BTreeSet<String>, next: &String, excluded: bool)
    -> (selected: bool)
    requires vstd::laws_cmp::obeys_cmp::<String>(), vstd::std_specs::btree::btree_set_inv(old(seen)),
    ensures
        selected == (!excluded && !old(seen).deep_view().contains(next@)),
        final(seen).deep_view() == if excluded { old(seen).deep_view() } else { old(seen).deep_view().insert(next@) },
        vstd::std_specs::btree::btree_set_inv(final(seen)),
{
    proof {
        reveal(vstd::laws_cmp::obeys_cmp_ord);
        reveal(vstd::laws_cmp::obeys_cmp_partial_ord);
    }
    !excluded && seen.insert(next.clone())
}

/// None selects the count. Only the list form consumes a numeric limit.
pub fn revision_limit<F>(count: bool, one: bool, parse: F)
    -> (out: Result<Option<usize>, &'static str>)
    where F: FnOnce() -> Option<Option<usize>>,
    requires !count && !one ==> parse.requires(()),
    ensures if count { out == Ok(None) }
        else if one { out == Ok(Some(1usize)) }
        else { match out {
            Ok(Some(n)) => parse.ensures((), Some(Some(n))) ||
                (n == usize::MAX && parse.ensures((), None)),
            Ok(None) => false,
            Err(e) => e@ == "invalid fixture revision limit"@ && parse.ensures((), Some(None)),
        } },
{
    if count { return Ok(None); }
    if one { return Ok(Some(1)); }
    match parse() {
        None => Ok(Some(usize::MAX)),
        Some(None) => Err("invalid fixture revision limit"),
        Some(Some(n)) => Ok(Some(n)),
    }
}

pub fn push_accepts_ancestry(ancestor: Option<bool>) -> (accepted: bool)
    ensures accepted == (ancestor != Some(false)),
{
    match ancestor { Some(value) => value, None => true }
}

/// The linked worktree can have metadata and a lock without an index or checkout.
pub fn worktree_add_effect<'a>(no_checkout: bool, lock: bool, reason: Option<&'a str>)
    -> (effect: (bool, Option<&'a str>))
    ensures effect.0 == !no_checkout,
        match effect.1 {
            None => !lock,
            Some(value) => lock && value@ == match reason { Some(text) => text@, None => "initializing"@ },
        },
{
    (!no_checkout, if lock {
        Some(match reason { Some(text) => text, None => "initializing" })
    } else { None })
}

pub enum CheckoutNote<T> { Locked(T), Prunable, None }

pub fn checkout_note<T, F: FnOnce() -> bool>(lock: Option<T>, missing_link: F, main: bool)
    -> (note: CheckoutNote<T>)
    requires lock.is_none() ==> missing_link.requires(()),
    ensures match lock {
        Some(reason) => note == CheckoutNote::Locked(reason),
        None => (note == CheckoutNote::Prunable && !main && missing_link.ensures((), true)) ||
            (note == CheckoutNote::None && (main || missing_link.ensures((), false))),
    },
{
    match lock {
        Some(reason) => CheckoutNote::Locked(reason),
        None if missing_link() && !main => CheckoutNote::Prunable,
        None => CheckoutNote::None,
    }
}

pub fn checkout_location<T>(dir: T, exists: bool) -> (out: Result<T, &'static str>)
    ensures out == if exists { Err("fixture metadata already exists") } else { Ok(dir) },
{
    if exists { Err("fixture metadata already exists") } else { Ok(dir) }
}

pub fn lock_reason<'a>(lock: bool, reason: Option<&'a str>) -> (out: Option<&'a str>)
    ensures out == if lock { Some(match reason { Some(r) => r, None => "locked" }) } else { None },
{
    if lock { Some(match reason { Some(r) => r, None => "locked" }) } else { None }
}

pub fn move_paths<'a>(argv: &[&'a str]) -> (out: Result<(&'a str, &'a str), &'static str>)
    ensures out == if argv.len() == 4 { Ok((argv[2], argv[3])) } else { Err("unsupported fixture move") },
{
    if argv.len() != 4 { return Err("unsupported fixture move"); }
    Ok((argv[2], argv[3]))
}

pub fn retain_checkout<F: FnOnce()>(linked: bool, discard: F) -> (keep: bool)
    requires !linked ==> discard.requires(()),
    ensures keep == linked, !keep ==> discard.ensures((), ()),
{
    if linked { return true; }
    discard();
    false
}

pub fn worktree_removal(locked: bool) -> (result: Result<(), &'static str>)
    ensures match result {
        Ok(()) => !locked,
        Err(error) => locked && error@ == "fixture worktree is locked"@,
    },
{
    if locked { Err("fixture worktree is locked") } else { Ok(()) }
}

/// Explicit no-replace reads must expose the physical commit to initial inventory.
pub fn commit_object_oid<'a>(original: &'a str, replacement: Option<&'a str>, apply_replace: bool)
    -> (selected: &'a str)
    ensures selected@ == match replacement {
        Some(oid) if apply_replace => oid@,
        _ => original@,
    },
{
    match replacement {
        Some(oid) if apply_replace => oid,
        _ => original,
    }
}

fn ref_output<'a, T, S, D>(symbolic: Option<&'a str>, oid: &'a str, name: S, direct: D)
    -> (out: T)
    where S: FnOnce(&'a str) -> T, D: FnOnce(&'a str) -> T,
    requires symbolic matches Some(s) ==> name.requires((s,)),
        symbolic == None ==> direct.requires((oid,)),
    ensures match symbolic {
        Some(s) => name.ensures((s,), out),
        None => direct.ensures((oid,), out),
    },
{
    match symbolic { Some(s) => name(s), None => direct(oid) }
}

/// A donor with empty staged state retains the absence of its index.
pub fn save_index(existing: bool, entries: usize) -> (write: bool)
    ensures write == (existing || entries > 0),
{
    existing || entries > 0
}

/// Repeated metadata writes must not add another entry for the same HEAD.
pub fn append_reflog(head: &[u8], previous: &[u8], empty_log: bool) -> (append: bool)
    ensures append == (head.len() > 0 && (head@ != previous@ || empty_log)),
{
    !head.is_empty() && (!same_bytes(head, previous) || empty_log)
}

fn decimal_suffix(bytes: &[u8]) -> (ok: bool)
    ensures ok == (forall|j:int| 0 <= j < bytes.len() ==> 48 <= #[trigger] bytes@[j] <= 57),
{
    let mut i = 0usize;
    while i < bytes.len()
        invariant i <= bytes.len(), forall|j:int| 0 <= j < i ==> 48 <= #[trigger] bytes@[j] <= 57,
        decreases bytes.len() - i,
    {
        if bytes[i] < b'0' || bytes[i] > b'9' { return false; }
        i += 1;
    }
    true
}

fn revision_count(parsed: Option<usize>) -> (n: usize)
    ensures n == match parsed { None => 1usize, Some(n) => n },
{
    match parsed { None => 1, Some(value) => value }
}

fn parent_at<'a,T>(parents: Option<&'a Vec<T>>, index: usize) -> (item: Option<&'a T>)
    ensures match parents {
        None => item == None,
        Some(list) => if index < list.len() { item == Some(&list@[index as int]) } else { item == None },
    },
{
    match parents {
        Some(list) if index < list.len() => Some(&list[index]),
        _ => None,
    }
}

fn path_tree<'a,T,F>(revision: &str, index: &'a T, lookup: F)
    -> (selected: Result<&'a T, String>)
    where F: FnOnce() -> Result<&'a T, String>,
    requires revision@ != ""@ ==> lookup.requires(()),
    ensures if revision@ == ""@ { selected == Ok(index) } else { lookup.ensures((), selected) },
{
    if revision == "" { Ok(index) } else { lookup() }
}

fn tree_source<'a,T,F>(direct: Option<&'a T>, lookup: F) -> (chosen: Result<&'a T, String>)
    where F: FnOnce() -> Result<&'a T, String>,
    requires direct.is_none() ==> lookup.requires(()),
    ensures match direct {
        None => lookup.ensures((), chosen),
        Some(tree) => chosen == Ok(tree),
    },
{
    match direct { Some(tree) => Ok(tree), None => lookup() }
}

pub fn parent_slot(one_based: usize) -> (slot: usize)
    ensures slot == if one_based == 0 { 0 } else { one_based - 1 },
{
    if one_based == 0 { 0 } else { one_based - 1 }
}

pub enum ObjectRead { Batch(u8), Single, Invalid }

fn object_read(args: &[&str]) -> (request: ObjectRead)
    ensures ({
        let mode = argument(args@, 1);
        request == if (mode == "--batch"@ || (args.len() > 1 && has_prefix(args@[1], "--batch-check")))
            && (args.len() == 2 || (args.len() == 3 && args@[2]@ == "-z"@)) {
                ObjectRead::Batch(if args.len() == 3 { 0u8 } else { 10u8 })
            } else if args.len() == 3 && (mode == "-e"@ || mode == "-t"@ || mode == "-p"@
                    || mode == "blob"@ || mode == "commit"@) { ObjectRead::Single }
            else { ObjectRead::Invalid }
    }),
{
    let mode = at(args, 1);
    let zero = args.len() == 3 && args[2] == "-z";
    if args.len() > 1 && (mode == "--batch" || literal_prefix(mode.as_bytes(), "--batch-check".as_bytes()))
        && (args.len() == 2 || zero) {
        ObjectRead::Batch(batch_query_separator(zero))
    } else if args.len() == 3 && (mode == "-e" || mode == "-t" || mode == "-p"
        || mode == "blob" || mode == "commit") { ObjectRead::Single }
    else { ObjectRead::Invalid }
}

pub enum BatchRecord {
    Missing,
    Type,
    Size,
    Content,
}

pub fn batch_record(mode: &str, found: bool) -> (record: BatchRecord)
    ensures record == if !found { BatchRecord::Missing }
        else if mode@ == "--batch-check=%(objectname) %(objecttype)"@ { BatchRecord::Type }
        else if mode@ == "--batch"@ { BatchRecord::Content } else { BatchRecord::Size },
{
    if !found { BatchRecord::Missing }
    else if mode == "--batch-check=%(objectname) %(objecttype)" { BatchRecord::Type }
    else if mode == "--batch" { BatchRecord::Content }
    else { BatchRecord::Size }
}

pub fn batch_query_separator(zero: bool) -> (separator: u8)
    ensures separator == if zero { 0u8 } else { 10u8 },
{
    if zero { 0 } else { 10 }
}

pub fn literal_prefix(path: &[u8], prefix: &[u8]) -> (matches: bool)
    ensures matches == (prefix.len() <= path.len() && path@.take(prefix.len() as int) == prefix@),
{
    use vstd::slice::slice_subrange;
    prefix.len() <= path.len() && same_bytes(slice_subrange(path, 0, prefix.len()), prefix)
}

/// The finite path selection used by tree, index and staged deletion listings.
pub fn literal_path(path: &[u8], selector: &[u8]) -> (matches: bool)
    ensures ({
        let prefix_end = after_last_non_slash(selector@, 0, selector.len() as int);
        matches == (path@ == selector@ || (prefix_end < path.len()
            && path@.take(prefix_end) == selector@.take(prefix_end) && path@[prefix_end] == SLASH))
    }),
{
    use vstd::slice::slice_subrange;
    if same_bytes(path, selector) { return true; }
    let mut end = selector.len();
    while end > 0 && selector[end - 1] == SLASH
        invariant
            end <= selector.len(),
            after_last_non_slash(selector@, 0, end as int)
                == after_last_non_slash(selector@, 0, selector.len() as int),
        decreases end,
    {
        end -= 1;
    }
    assert(after_last_non_slash(selector@, 0, end as int) == end);
    end < path.len() && path[end] == SLASH && literal_prefix(path, slice_subrange(selector, 0, end))
}

pub fn untracked_directory(tracked_descendant: bool) -> (collapse: bool)
    ensures collapse == !tracked_descendant,
{
    !tracked_descendant
}

spec fn tracked_prefix(prefix: Seq<u8>, indexed: &[&[u8]]) -> bool {
    exists|k: int| 0 <= k < indexed.len() && prefix.len() <= (#[trigger] indexed[k]).len()
        && indexed[k]@.take(prefix.len() as int) == prefix
}

fn has_descendant(prefix: &[u8], indexed: &[&[u8]]) -> (found: bool)
    ensures found == tracked_prefix(prefix@, indexed),
{
    let mut i = 0;
    while i < indexed.len()
        invariant
            i <= indexed.len(),
            forall|k: int| 0 <= k < i ==> prefix.len() > (#[trigger] indexed[k]).len()
                || indexed[k]@.take(prefix.len() as int) != prefix@,
        decreases indexed.len() - i,
    {
        if literal_prefix(indexed[i], prefix) { return true; }
        i += 1;
    }
    false
}

fn directory_end(path: &[u8], indexed: &[&[u8]]) -> (end: usize)
    ensures
        end <= path.len(),
        end < path.len() ==> end > 0 && path@[end - 1] == SLASH
            && !tracked_prefix(path@.take(end as int), indexed),
        forall|j: int| 0 <= j && j + 1 < end && path@[j] == SLASH ==>
            tracked_prefix(path@.take(j + 1), indexed),
{
    use vstd::slice::slice_subrange;
    let mut i = 0;
    while i < path.len()
        invariant
            i <= path.len(),
            forall|j: int| 0 <= j < i && path@[j] == SLASH ==>
                tracked_prefix(path@.take(j + 1), indexed),
        decreases path.len() - i,
    {
        if path[i] == SLASH {
            let prefix = slice_subrange(path, 0, i + 1);
            if untracked_directory(has_descendant(prefix, indexed)) { return i + 1; }
        }
        i += 1;
    }
    path.len()
}

pub open spec fn first_non_slash(line: Seq<u8>, i: int) -> int
    decreases line.len() - i,
{
    if 0 <= i < line.len() && line[i] == SLASH { first_non_slash(line, i + 1) } else { i }
}

pub open spec fn after_last_non_slash(line: Seq<u8>, start: int, end: int) -> int
    decreases end - start,
{
    if 0 <= start < end <= line.len() && line[end - 1] == SLASH {
        after_last_non_slash(line, start, end - 1)
    } else { end }
}

pub open spec fn matches_ignore_line(line: Seq<u8>, path: Seq<u8>) -> bool {
    let start = first_non_slash(line, 0);
    let pattern = line.subrange(start, line.len() as int);
    let end = after_last_non_slash(line, start, line.len() as int);
    line.len() > 0 && line[0] != COMMENT && (
        (pattern.len() >= 2 && pattern[0] == STAR && pattern[1] == DOT
            && pattern.len() - 1 <= path.len()
            && path.skip(path.len() - (pattern.len() - 1)) == pattern.skip(1))
        || path == line.subrange(start, end)
        || (pattern.len() > 0 && pattern.last() == SLASH && pattern.len() <= path.len()
            && path.take(pattern.len() as int) == pattern))
}

fn same_bytes(a: &[u8], b: &[u8]) -> (same: bool)
    ensures same == (a@ == b@),
{
    if a.len() != b.len() { return false; }
    let mut i = 0;
    while i < a.len()
        invariant i <= a.len(), a.len() == b.len(), forall|k: int| 0 <= k < i ==> a@[k] == b@[k],
        decreases a.len() - i,
    {
        if a[i] != b[i] { return false; }
        i += 1;
    }
    proof { assert(a@ =~= b@); }
    true
}

pub fn ignore_line(line: &[u8], path: &[u8]) -> (matched: bool)
    ensures matched == matches_ignore_line(line@, path@),
{
    use vstd::slice::slice_subrange;
    if line.is_empty() || line[0] == COMMENT { return false; }
    let mut start = 0;
    while start < line.len() && line[start] == SLASH
        invariant start <= line.len(), first_non_slash(line@, start as int) == first_non_slash(line@, 0),
        decreases line.len() - start,
    { start += 1; }
    let mut end = line.len();
    while start < end && line[end - 1] == SLASH
        invariant start <= end <= line.len(),
            after_last_non_slash(line@, start as int, end as int)
                == after_last_non_slash(line@, start as int, line.len() as int),
        decreases end - start,
    { end -= 1; }
    let pattern = slice_subrange(line, start, line.len());
    if pattern.len() >= 2 && pattern[0] == STAR && pattern[1] == DOT {
        let suffix = slice_subrange(pattern, 1, pattern.len());
        if suffix.len() <= path.len()
            && same_bytes(slice_subrange(path, path.len() - suffix.len(), path.len()), suffix) {
            return true;
        }
    }
    same_bytes(path, slice_subrange(line, start, end))
        || (pattern.len() > 0 && pattern[pattern.len() - 1] == SLASH && pattern.len() <= path.len()
            && same_bytes(slice_subrange(path, 0, pattern.len()), pattern))
}

pub open spec fn newline_at(text: Seq<u8>, i: int) -> int
    decreases text.len() - i,
{
    if 0 <= i < text.len() && text[i] != LF { newline_at(text, i + 1) } else { i }
}

pub open spec fn ignored_from(text: Seq<u8>, path: Seq<u8>, i: int) -> bool
    decreases text.len() - i,
{
    if !(0 <= i < text.len()) { false } else {
        let end = newline_at(text, i);
        let crlf = i < end < text.len() && text[end - 1] == CR;
        matches_ignore_line(text.subrange(i, if crlf { end - 1 } else { end }), path)
            || (i <= end < text.len() && ignored_from(text, path, end + 1))
    }
}

/// Read LF and CRLF as str::lines does. A final unpaired CR is part of the pattern.
pub fn ignored_text(text: &[u8], path: &[u8]) -> (matched: bool)
    ensures matched == ignored_from(text@, path@, 0),
{
    use vstd::slice::slice_subrange;
    let mut start = 0;
    while start < text.len()
        invariant start <= text.len(), ignored_from(text@, path@, 0) == ignored_from(text@, path@, start as int),
        decreases text.len() - start,
    {
        let mut end = start;
        while end < text.len() && text[end] != LF
            invariant start <= end <= text.len(), newline_at(text@, end as int) == newline_at(text@, start as int),
            decreases text.len() - end,
        { end += 1; }
        let content_end = if start < end && end < text.len() && text[end - 1] == CR { end - 1 } else { end };
        if ignore_line(slice_subrange(text, start, content_end), path) { return true; }
        if end == text.len() { return false; }
        start = end + 1;
    }
    false
}
}

#[cfg(not(any(verus_keep_ghost, test)))]
mod runtime {
    use super::{
        CatFileOutput, cat_file_output, fetch_object_destination, fetch_shallow_effect,
        revision_parents,
    };
    use serde::{Deserialize, Serialize};
    use sha1::{Digest, Sha1};
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        io::{self, Read},
        os::unix::{ffi::OsStrExt, fs::PermissionsExt},
        path::{Path, PathBuf},
    };

    use super::Entry;
    type Tree = BTreeMap<String, Entry>;
    #[derive(Default, Deserialize, Serialize)]
    #[serde(default)]
    struct Repository {
        branch: String,
        remotes: BTreeMap<String, String>,
        worktrees: BTreeMap<String, String>,
        parents: BTreeMap<String, Vec<String>>,
        trees: BTreeMap<String, Tree>,
        tags: BTreeMap<String, String>,
        bare: bool,
        main_root: String,
        width: usize,
        unmerged: BTreeSet<String>,
        head: String,
        index: Tree,
        commits: BTreeMap<String, Tree>,
        refs: BTreeMap<String, String>,
        symbolic: BTreeMap<String, String>,
        flags: BTreeMap<String, String>,
        config: BTreeMap<String, String>,
    }

    // verus-boundary cd14a54ebe9e5fdd8fbdaecaccfc27d55e211571f6969e47a7e6a67ce920c13c Git object framing and digest bytes depend on the native digest libraries and object_format.
    fn hash(kind: &str, bytes: &[u8], width: usize) -> String {
        let mut framed = format!("{kind} {}\0", bytes.len()).into_bytes();
        framed.extend_from_slice(bytes);
        // verus-boundary 719c5915d235f79a016c0663823b45f4a3d65d30abaa18c440d0d5009f8efe19 The digest adapter relies on Rust hexadecimal formatting for each byte.
        fn lowercase_hex(bytes: &[u8]) -> String {
            use std::fmt::Write;
            let mut text = String::with_capacity(bytes.len() * 2);
            for byte in bytes {
                write!(text, "{byte:02x}").expect("writing to a String cannot fail");
            }
            text
        }
        if super::object_format(width) == "sha256" {
            lowercase_hex(&sha2::Sha256::digest(&framed))
        } else {
            lowercase_hex(&Sha1::digest(&framed))
        }
    }
    // verus-boundary 153712c3a450f5fc5315085226a341cfe512d5df6399e688633294812cb5bbdf Host path display and OS error text are supplied by std::io.
    fn traversal_error(path: &Path, error: io::Error) -> io::Error {
        io::Error::new(
            error.kind(),
            format!("Git fixture traversal {}: {error}", path.display()),
        )
    }
    // verus-boundary 9f47c9abfb77ec26a991c449ce8929891a62385974ddfe768dcbea23c76525f6 Filesystem enumeration and symlink metadata supply traversal_entry and ignored_text.
    fn walk(root: &Path, path: &Path, out: &mut Vec<String>, skip_ignored: bool) -> io::Result<()> {
        for entry in fs::read_dir(path).map_err(|error| traversal_error(path, error))? {
            let entry = entry.map_err(|error| traversal_error(path, error))?;
            let name = entry.file_name();
            if !super::traversal_entry(name == ".git", path == root, name == "fixture.json") {
                continue;
            }
            let physical = entry.path();
            let relative = physical.strip_prefix(root).unwrap().to_str().unwrap();
            if skip_ignored && ignored(root, relative) {
                continue;
            }
            let metadata = fs::symlink_metadata(&physical)
                .map_err(|error| traversal_error(&physical, error))?;
            if metadata.is_dir() {
                walk(root, &physical, out, skip_ignored)?;
            } else {
                out.push(relative.into());
            }
        }
        Ok(())
    }
    // verus-boundary 64a8056223db918efa5c4a7695730f888147a66d678ea6a15a616ed1c71733b2 Read both repository ignore files for the verified ignored_text matcher.
    fn ignored(root: &Path, path: &str) -> bool {
        let rules = fs::read_to_string(root.join(".gitignore")).unwrap_or_default()
            + "\n"
            + &fs::read_to_string(common(root).join("info/exclude")).unwrap_or_default();
        super::ignored_text(rules.as_bytes(), path.as_bytes())
    }
    // verus-boundary 707b3f21925a652579fc642f489bf0debe8d30c92728977a0e612981b9edccd3 Read link targets or file bytes and Unix permissions for file_mode and blob hashing.
    fn entry(root: &Path, path: &str, width: usize) -> io::Result<(Entry, Vec<u8>)> {
        let physical = root.join(path);
        let metadata = fs::symlink_metadata(&physical)?;
        let link = metadata.file_type().is_symlink();
        let mode = super::file_mode(link, metadata.permissions().mode() & 0o111 != 0);
        let bytes = if link {
            fs::read_link(physical)?.as_os_str().as_bytes().to_vec()
        } else {
            fs::read(physical)?
        };
        Ok((
            Entry {
                mode: mode.into(),
                oid: hash("blob", &bytes, width),
            },
            bytes,
        ))
    }
    // verus-boundary dc09ee69471c72a07ca93d077b1d0badf84d98aac0b1a7f33bae654cbc608fcd Native directory iteration and file copies populate a clone.
    fn copy_directory(source: &Path, target: &Path) -> io::Result<()> {
        fs::create_dir_all(target)?;
        for item in fs::read_dir(source)? {
            let item = item?;
            let target = target.join(item.file_name());
            if item.file_type()?.is_dir() {
                copy_directory(&item.path(), &target)?;
            } else {
                fs::copy(item.path(), target)?;
            }
        }
        Ok(())
    }
    // verus-boundary 98b82afa71ba33ff11b71170c7dfbc3266940f2ae6383d3c5cbd084fa8738a88 Supply OS file type, gitfile decoding and path joins to metadata_dir and rooted_path.
    fn metadata(root: &Path) -> PathBuf {
        let path = root.join(".git");
        super::metadata_dir(
            path.is_file(),
            |gitfile| {
                let text = fs::read_to_string(gitfile).unwrap();
                let selected = PathBuf::from(
                    text.trim()
                        .strip_prefix("gitdir: ")
                        .expect("fixture gitdir"),
                );
                let absolute = selected.is_absolute();
                super::rooted_path(selected, absolute, |p| root.join(p))
            },
            |p| p.is_dir(),
            path,
            || root.to_path_buf(),
        )
    }
    // verus-boundary 636b0f891c0c2d3908f5265f5ecdef6aaf49c9c3c0e6f3d856a9bb3b710128c5 Read commondir and canonicalize its path for common_dir relative to the metadata directory.
    fn common(root: &Path) -> PathBuf {
        let dir = metadata(root);
        let entry = fs::read_to_string(dir.join("commondir"));
        super::common_dir(dir, entry, |dir, path| {
            fs::canonicalize(dir.join(path.trim())).unwrap()
        })
    }
    // verus-boundary d78b1fe3d44802802ae16a506eae0d867691e80de1acd23d20ff641c8e67f8c9 Pass GIT_INDEX_FILE, native path operations and the metadata fallback to selected_index.
    fn index_path(root: &Path) -> PathBuf {
        super::selected_index(
            std::env::var_os("GIT_INDEX_FILE").map(PathBuf::from),
            |p| p.is_absolute(),
            |p| root.join(p),
            || metadata(root).join("index"),
        )
    }
    // verus-boundary a08949f8b49b10d8ccfd4daa43d561001419d3e2d4f2740ca001abf36a1c0e91 Read the fixture and its index through load_index.
    fn load(root: &Path) -> Result<Repository, String> {
        load_index(root, true)
    }
    // verus-boundary 6ea642153fb4a454ce3ed4639b4570b2b29c78baa037601a0c89febc4fcf8d04 Supply IO, symbolic target parsing, reference maps and serde decoding to optional_record, ref_record, head_record and load_records.
    fn load_index(root: &Path, with_index: bool) -> Result<Repository, String> {
        let dir = metadata(root);
        let mut repo: Repository = serde_json::from_slice(
            &fs::read(common(root).join("fixture.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        for name in repo.refs.clone().keys() {
            let observed = fs::read_to_string(common(root).join(name))
                .map_err(|e| (e.kind() == io::ErrorKind::NotFound, e));
            let record = super::optional_record(observed).map_err(|e| e.to_string())?;
            match super::ref_record(record.as_deref()) {
                super::RefRecord::Symbolic(text) => {
                    let target = text.trim().trim_start_matches("ref: ");
                    repo.symbolic.insert(name.clone(), target.into());
                    repo.refs.insert(name.clone(), resolve(&repo, target));
                }
                super::RefRecord::Direct(text) => {
                    repo.refs.insert(name.clone(), text.trim().into());
                }
                super::RefRecord::Remove => {
                    repo.refs.remove(name);
                }
            }
        }
        if let Ok(head) = fs::read_to_string(dir.join("HEAD")) {
            let line = head.trim();
            let (branch, oid) = super::head_record(line, line.strip_prefix("ref: "), |name| {
                repo.refs.get(name).map(String::as_str)
            });
            repo.branch = branch.into();
            repo.head = oid.into();
        }
        if let Some(index) = super::load_records(
            with_index,
            || {
                fs::read(index_path(root))
                    .map_err(|e| (e.kind() == io::ErrorKind::NotFound, e.to_string()))
            },
            |bytes| serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
            Tree::new,
        )? {
            repo.index = index;
        }
        Ok(repo)
    }
    // verus-boundary 2d6ea11311c353386b1030e0d01403e9519d2eeaa18d5d743ccaacbf9cb4e7b9 Split revision suffixes and look up parents for decimal_suffix, revision_count, parent_slot, parent_at and ref_name.
    fn resolve(repo: &Repository, name: &str) -> String {
        let name = name.trim_end_matches("^{commit}");
        if let Some((base, count)) = name.rsplit_once('~') {
            let mut oid = resolve(repo, base);
            for _ in 0..super::revision_count(count.parse().ok()) {
                oid = super::parent_at(repo.parents.get(&oid), 0)
                    .cloned()
                    .unwrap_or_default();
            }
            return oid;
        }
        if let Some((base, count)) = name.rsplit_once('^') {
            if super::decimal_suffix(count.as_bytes()) {
                return super::parent_at(
                    repo.parents.get(&resolve(repo, base)),
                    super::parent_slot(super::revision_count(count.parse().ok())),
                )
                .cloned()
                .unwrap_or_default();
            }
        }
        super::ref_name(
            name,
            &repo.head,
            repo.refs.get(name).map(String::as_str),
            || {
                repo.refs
                    .get(&format!("refs/heads/{name}"))
                    .map(String::as_str)
            },
            || {
                repo.refs
                    .get(&format!("refs/remotes/{name}"))
                    .map(String::as_str)
            },
        )
        .to_owned()
    }
    // verus-boundary 0b46c1845449855d27839367b7af32e8b5c03180824abfb68dcf50c7971ca741 Borrow a deserialized snapshot by resolved revision and report missing records.
    fn tree<'a>(repo: &'a Repository, name: &str) -> Result<&'a Tree, String> {
        repo.commits
            .get(&resolve(repo, name))
            .ok_or_else(|| format!("missing fixture commit {name}"))
    }

    // verus-boundary 162c36a0dd5bc11f22e64a8b5861189e1a12684f1f07249027393976007990fe Read repository references for path_tree, object_kind and commit_object_oid.
    fn object(
        repo: &Repository,
        query: &str,
        apply_replace: bool,
    ) -> Result<(String, &'static str), String> {
        if let Some((revision, path)) = query.split_once(':') {
            let e = super::path_tree(revision, &repo.index, || tree(repo, revision))?
                .get(path)
                .ok_or("missing fixture path")?;
            return Ok((e.oid.clone(), "blob"));
        }
        use super::ObjectKind;
        let oid = resolve(repo, query);
        match super::object_kind(
            repo.commits.contains_key(&oid),
            repo.tags.contains_key(&oid),
            repo.trees.contains_key(query),
        ) {
            ObjectKind::Commit => {
                let replacement = if apply_replace {
                    repo.refs
                        .get(&format!("refs/replace/{oid}"))
                        .map(String::as_str)
                } else {
                    None
                };
                let selected = super::commit_object_oid(&oid, replacement, apply_replace);
                Ok((selected.to_owned(), "commit"))
            }
            ObjectKind::Tag => Ok((oid, "tag")),
            ObjectKind::Tree => Ok((query.into(), "tree")),
            ObjectKind::Blob => Ok((query.into(), "blob")),
        }
    }
    // verus-boundary a30bb3b57e4f0a337d949753d5c0d901629270cd8244ce4354ab91d439e08f0e Serialize repository data and supply filesystem observations and ref formats to save_index, append_reflog, branch_write and ref_output.
    fn save(root: &Path, repo: &Repository) -> Result<(), String> {
        let dir = metadata(root);
        let common = common(root);
        fs::write(
            common.join("fixture.json"),
            serde_json::to_vec(repo).unwrap(),
        )
        .map_err(|e| e.to_string())?;
        // Metadata-only commands must not create an index in a --no-checkout
        // allocation. Its first read-tree/add operation supplies the index.
        let index = index_path(root);
        if super::save_index(index.exists(), repo.index.len()) {
            fs::write(index, serde_json::to_vec(&repo.index).unwrap())
                .map_err(|e| e.to_string())?;
        }
        let previous = fs::read_to_string(dir.join("HEAD")).unwrap_or_default();
        let mut reflog: Vec<String> = fs::read(dir.join("fixture-reflog.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let previous_oid = if previous.starts_with("ref: ") {
            fs::read_to_string(common.join(previous.trim().trim_start_matches("ref: ")))
                .unwrap_or_default()
                .trim()
                .to_owned()
        } else {
            previous.trim().to_owned()
        };
        if super::append_reflog(
            repo.head.as_bytes(),
            previous_oid.as_bytes(),
            reflog.is_empty(),
        ) {
            reflog.push(repo.head.clone());
        }
        fs::write(
            dir.join("fixture-reflog.json"),
            serde_json::to_vec(&reflog).unwrap(),
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            dir.join("HEAD"),
            super::ref_output(
                super::branch_write(&repo.branch),
                &repo.head,
                |name| format!("ref: {name}\n"),
                |oid| format!("{oid}\n"),
            ),
        )
        .map_err(|e| e.to_string())?;
        for (name, oid) in &repo.refs {
            let path = common.join(name);
            fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            let value = super::ref_output(
                repo.symbolic.get(name).map(String::as_str),
                oid,
                |target| format!("ref: {target}\n"),
                |id| format!("{id}\n"),
            );
            fs::write(path, value).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    // verus-boundary 1f928bf3b2b4ed7e9381173a0f2da72a0e1da647dc47ab478558c8e3338ebab7 Load object bytes and supply native file removal, link, write and permissions operations to install_entry.
    fn materialize(root: &Path, path: &str, e: &Entry) -> Result<(), String> {
        let physical = root.join(path);
        fs::create_dir_all(physical.parent().unwrap()).map_err(|e| e.to_string())?;
        let bytes =
            fs::read(common(root).join("objects").join(&e.oid)).map_err(|e| e.to_string())?;
        super::install_entry(
            &e.mode,
            fs::symlink_metadata(&physical).is_ok(),
            || fs::remove_file(&physical),
            || std::os::unix::fs::symlink(std::ffi::OsStr::from_bytes(&bytes), &physical),
            || fs::write(&physical, &bytes),
            |bits| fs::set_permissions(&physical, fs::Permissions::from_mode(bits)),
        )
        .map_err(|e| e.to_string())
    }
    // verus-boundary 2a71d5e2be31563ea46087bd1e4cb63779fd045154ca4e7b3524e1039bfb50f5 Supply tree iteration, best-effort old path removal and first-error materialization to retain_checkout and after_file_change before saving.
    fn checkout(root: &Path, repo: &mut Repository, revision: &str) -> Result<(), String> {
        let snapshot = tree(repo, revision)?.clone();
        for path in repo.index.keys() {
            super::retain_checkout(snapshot.contains_key(path), || {
                let _ = fs::remove_file(root.join(path));
            });
        }
        let written = snapshot
            .iter()
            .try_for_each(|(path, e)| materialize(root, path, e));
        super::after_file_change(written, || {
            repo.head = resolve(repo, revision);
            repo.index = snapshot;
            save(root, repo)
        })
    }
    // verus-boundary 95c5267116e65b5752dcdcfeccf58be1176acc8f5a86ef4022757430bf22f186 Serialize tree and parent headers, store the object and update repository tables.
    fn commit(
        root: &Path,
        repo: &mut Repository,
        snapshot: Tree,
        parents: Vec<String>,
    ) -> Result<String, String> {
        let content = serde_json::to_vec(&snapshot).unwrap();
        let tree_oid = hash("tree", &content, repo.width);
        repo.trees.insert(tree_oid.clone(), snapshot.clone());
        fs::write(common(root).join("objects").join(&tree_oid), &content)
            .map_err(|e| e.to_string())?;
        let mut bytes = format!("tree {tree_oid}\n");
        for parent in &parents {
            bytes.push_str(&format!("parent {parent}\n"));
        }
        bytes.push_str(&format!("\nfixture {}\n", repo.commits.len()));
        let oid = hash("commit", bytes.as_bytes(), repo.width);
        fs::write(common(root).join("objects").join(&oid), bytes).map_err(|e| e.to_string())?;
        repo.commits.insert(oid.clone(), snapshot);
        repo.parents.insert(oid.clone(), parents);
        Ok(oid)
    }
    // verus-boundary 819287570c532e2f066b516556a5a6acb0c8aee1cc9647624ba8ed16fe7e2f4b Copy remote object files and deserialize imported repository tables.
    fn import(root: &Path, repo: &mut Repository, source: &Path) -> Result<Repository, String> {
        let other = load(source)?;
        copy_directory(
            &common(source).join("objects"),
            &common(root).join("objects"),
        )
        .map_err(|e| e.to_string())?;
        repo.commits.extend(other.commits.clone());
        repo.trees.extend(other.trees.clone());
        repo.parents.extend(other.parents.clone());
        Ok(other)
    }
    // verus-boundary 9494018f12f41d93f55cd760cf4a59b59c11fead5e66753cb5453fbe9aaa2663 Pass repository lookup to remote_source and convert the selected file URL to an OS path.
    fn remote(repo: &Repository, name: &str) -> PathBuf {
        let source = super::remote_source(name, repo.remotes.get(name).map(String::as_str));
        PathBuf::from(source.trim_start_matches("file://"))
    }

    // verus-boundary 5514bff9d433443dfdf0d47d7fad429028be9899ea07c26a316e942530433e6e Supply repository markers to search_parent, apply parse_globals and parse_worktree, acquire the native lock and dispatch operation, config_pair and restore_paths effects.
    pub fn run(mut root: PathBuf, raw: &[String], input: &[u8]) -> Result<Vec<u8>, String> {
        use super::{CommitError, EntryPoint, RootChange};
        let args: Vec<_> = raw.iter().map(String::as_str).collect();
        let (start, no_replace_objects, changes) = super::parse_globals(&args)?;
        for change in changes {
            match change {
                RootChange::Directory(p) => root.push(p),
                RootChange::GitDir(p) => root = PathBuf::from(p.trim_start_matches("--git-dir=")),
            }
        }
        let a = &args[start..];
        let command = a[0];
        if !super::known_git_command(command) {
            return Err(format!("unhandled Git fixture command: {a:?}"));
        }
        match super::entry_point(command, a.len()) {
            EntryPoint::Version => return Ok(b"git version fixture\n".to_vec()),
            EntryPoint::Options => {
                if !super::check_options(command, &a[1..]) {
                    return Err(format!("unhandled Git fixture argv: {a:?}"));
                }
            }
            EntryPoint::Commit => {
                super::check_commit(&a[1..]).map_err(|failure| match failure {
                    CommitError::MissingMessage => "missing fixture commit message".to_owned(),
                    CommitError::Unsupported => format!("unhandled Git fixture argv: {a:?}"),
                })?
            }
            EntryPoint::Init => return init(root, a),
            EntryPoint::Clone => return clone_repository(&root, a),
            EntryPoint::Repository => (),
            EntryPoint::CheckRef => {
                let value = a.last().ok_or("missing ref")?;
                if !super::valid_ref(
                    value.contains(' '),
                    value.contains(".."),
                    value.ends_with('/'),
                    value
                        .split('/')
                        .any(|component| component.ends_with(".lock")),
                    value.contains('/'),
                ) {
                    return Err("invalid fixture reference".into());
                }
                return Ok(vec![]);
            }
        }
        // Current consumers sometimes invoke legacy acquisition from a subdirectory.
        while super::search_parent(root.join(".git").exists(), || {
            root.join("fixture.json").exists()
        }) {
            if !root.pop() {
                return Err("outside fixture repository".into());
            }
        }
        use super::{Operation, WorktreeAction};
        let operation = super::operation(a);
        let worktree_args = match operation {
            Operation::Worktree | Operation::AddWorktree => {
                let action =
                    super::worktree_action(a.get(1).copied().ok_or("missing worktree operation")?);
                let values = match action {
                    WorktreeAction::Add | WorktreeAction::Lock(_) => {
                        super::parse_worktree(&a[2..])?
                    }
                    _ => Default::default(),
                };
                (action, values)
            }
            _ => (WorktreeAction::Unknown, Default::default()),
        };
        let command_lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(common(&root).join("fixture-command.lock"))
            .map_err(|e| e.to_string())?;
        command_lock.lock().map_err(|e| e.to_string())?;
        let mut repo = load(&root)?;
        let mut out = Vec::new();
        match operation {
            Operation::Add => return stage(&root, &mut repo, a, input),
            Operation::Commit => return record_commit(&root, &mut repo, a),
            Operation::CommitTree => return commit_tree(&root, &mut repo, a),
            Operation::RevParse => return rev_parse(&root, &mut repo, a, no_replace_objects),
            Operation::Show => {
                let (oid, _) = object(&repo, a.last().unwrap(), !no_replace_objects)?;
                out =
                    fs::read(common(&root).join("objects").join(oid)).map_err(|e| e.to_string())?;
            }
            Operation::LsTree => return ls_tree(&mut repo, a),
            Operation::CatFile => return cat_file(&root, &mut repo, a, input, no_replace_objects),
            Operation::LsFiles => return ls_files(&root, &mut repo, a),
            Operation::ConfigFormat => out = b"0\n".to_vec(),
            Operation::ConfigAdd | Operation::ConfigSet => {
                let (key, value) = super::config_pair(a, matches!(operation, Operation::ConfigAdd))
                    .ok_or_else(|| format!("unhandled Git fixture argv: {a:?}"))?;
                repo.config.insert(key.into(), value.into());
                save(&root, &repo)?;
            }
            Operation::ConfigGet => {
                out = format!(
                    "{}\n",
                    repo.config
                        .get(a[2])
                        .ok_or("missing fixture configuration")?
                )
                .into_bytes();
            }
            Operation::DiffNames => {
                tree(&repo, a[2])?;
                out = changed_paths(&root, &repo, tree(&repo, a[2])?, false)?.into_bytes();
            }
            Operation::UpdateIndex => return update_index(&root, &mut repo, a),
            Operation::UpdateRef => return update_ref(&root, &mut repo, a),
            Operation::Restore => {
                super::restore_paths(&a[1..], |path| {
                    let e = repo.index.get(path).ok_or("missing restore fixture path")?;
                    materialize(&root, path, e)
                })?;
            }
            Operation::Reset => return reset(&root, &mut repo, a),
            Operation::Checkout => return checkout_branch(&root, &mut repo, a, command_lock),
            Operation::Status => return status(&root, &mut repo, a),
            Operation::Worktree => return worktree(&root, &mut repo, a, worktree_args),
            Operation::AddWorktree => {
                let previous = repo.worktrees.clone();
                let output = worktree(&root, &mut repo, a, worktree_args)?;
                let added = repo
                    .worktrees
                    .keys()
                    .find(|path| !previous.contains_key(*path))
                    .cloned()
                    .ok_or("missing new fixture worktree")?;
                drop(command_lock);
                run_hook(Path::new(&added))?;
                return Ok(output);
            }
            other => return extra(other, &root, &mut repo, a, input),
        }
        Ok(out)
    }

    // verus-boundary 43a7dd8b2cd3d37852bc5ca7341ad17862b66ef362df3f82ad32685e8f47c06f Create repository_dir results and config from initial_path, initial_branch and initial_settings.
    fn init(mut root: PathBuf, a: &[&str]) -> Result<Vec<u8>, String> {
        if let Some(path) = super::initial_path(a) {
            root = root.join(path);
        }
        let bare = a.contains(&"--bare");
        let dir = super::repository_dir(bare, || root.clone(), || root.join(".git"));
        fs::create_dir_all(dir.join("objects")).map_err(|e| e.to_string())?;
        fs::create_dir_all(dir.join("hooks")).map_err(|e| e.to_string())?;
        fs::create_dir_all(dir.join("info")).map_err(|e| e.to_string())?;
        fs::write(dir.join("config"), b"[core]\nrepositoryformatversion = 0\n")
            .map_err(|e| e.to_string())?;
        let (branch, width) = super::initial_settings(
            a.iter()
                .find_map(|arg| arg.strip_prefix("--initial-branch=")),
            super::initial_branch(a),
            a.contains(&"--object-format=sha256"),
        );
        let repo = Repository {
            width,
            branch: format!("refs/heads/{branch}"),
            bare,
            main_root: fs::canonicalize(&root)
                .map_err(|e| e.to_string())?
                .to_str()
                .unwrap()
                .into(),
            ..Default::default()
        };
        save(&root, &repo)?;
        Ok(vec![])
    }

    // verus-boundary d88d6511916e7e322a6068fd2f19a5e77d1bb92e3b47f7f4c1ebb5d7dd5af75b Copy and materialize clone_paths and repository_dir selections, then filter object and reference tables with clone_member after walk_history.
    fn clone_repository(root: &Path, a: &[&str]) -> Result<Vec<u8>, String> {
        use super::{CloneDepth, CloneError};
        let (operands, branch, depth) = super::parse_clone(&a[1..]).map_err(|e| match e {
            CloneError::Branch => "missing clone branch".to_owned(),
            CloneError::Depth => "missing clone depth".to_owned(),
            CloneError::Unsupported(v) => format!("unsupported fixture clone option {v}"),
        })?;
        let depth = depth.map(|d| match d {
            CloneDepth::Separate(value) => value,
            CloneDepth::Inline(value) => value.trim_start_matches("--depth="),
        });
        let bare = a.contains(&"--bare");
        let (source, target, checkout_files) =
            super::clone_paths(&operands, bare, a.contains(&"--no-checkout"))
                .ok_or_else(|| format!("unhandled clone {a:?}"))?;
        let source = PathBuf::from(source.trim_start_matches("file://"));
        let target = root.join(target);
        fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        copy_directory(
            &common(&source),
            &super::repository_dir(bare, || target.clone(), || target.join(".git")),
        )
        .map_err(|e| e.to_string())?;
        let mut repo = load(&target)?;
        repo.bare = bare;
        repo.main_root = fs::canonicalize(&target)
            .map_err(|e| e.to_string())?
            .to_str()
            .unwrap()
            .into();
        repo.worktrees.clear();
        repo.remotes
            .insert("origin".into(), source.to_str().unwrap().into());
        for (name, oid) in repo.refs.clone() {
            if let Some(branch) = name.strip_prefix("refs/heads/") {
                repo.refs
                    .insert(format!("refs/remotes/origin/{branch}"), oid);
            }
        }
        if let Some(branch) = branch {
            repo.branch = format!("refs/heads/{branch}");
            repo.head = resolve(&repo, branch);
            tree(&repo, &repo.head)?;
        }
        if checkout_files {
            let head = repo.head.clone();
            repo.index.clear();
            checkout(&target, &mut repo, &head)?;
        }
        if let Some(depth) = depth {
            let depth = depth.parse::<usize>().map_err(|e| e.to_string())?;
            if !super::valid_depth(Some(depth)) {
                return Err("fixture clone depth must be positive".into());
            }
            let (retained, boundary, _) =
                super::walk_history(&repo.parents, &repo.head, Some(depth), None);
            // Boundary commit bytes retain their physical parent headers,
            // but unavailable ancestors must not pass cat-file before fetch.
            for oid in repo
                .commits
                .keys()
                .filter(|oid| !super::clone_member(&retained, oid))
            {
                fs::remove_file(common(&target).join("objects").join(oid))
                    .map_err(|e| e.to_string())?;
            }
            repo.commits
                .retain(|oid, _| super::clone_member(&retained, oid));
            repo.parents
                .retain(|oid, _| super::clone_member(&retained, oid));
            repo.refs
                .retain(|_, oid| super::clone_member(&retained, oid));
            if !boundary.is_empty() {
                fs::write(
                    common(&target).join("shallow"),
                    boundary
                        .into_iter()
                        .map(|oid| format!("{oid}\n"))
                        .collect::<String>(),
                )
                .map_err(|e| e.to_string())?;
            }
        }
        save(&target, &repo)?;
        Ok(vec![])
    }

    // verus-boundary ff6693dd06cb8c78ffff9345e6d549f0fc07cf36bf7b7ea3897e7be29e6e896e Decode pathspec bytes and supply file observations to stage_scope, stage_selected, keep_index, accept_ignored and stage_conversion before writing blobs.
    fn stage(
        root: &Path,
        repo: &mut Repository,
        a: &[&str],
        input: &[u8],
    ) -> Result<Vec<u8>, String> {
        let force = a.contains(&"-f") || a.contains(&"--force");
        let from_input = a.contains(&"--pathspec-from-file=-");
        let paths = if from_input {
            input
                .split(|b| *b == 0)
                .filter(|p| !p.is_empty())
                .map(|p| std::str::from_utf8(p).map_err(|e| e.to_string()))
                .collect::<Result<Vec<_>, _>>()?
        } else {
            super::filtered_args(&a[1..], super::Skip::Options)
        };
        let (all, update_missing) = super::stage_scope(
            from_input,
            paths.contains(&"."),
            a.contains(&"--all") || a.contains(&"-A"),
        );
        let mut files = Vec::new();
        walk(root, root, &mut files, false).map_err(|e| e.to_string())?;
        if update_missing {
            repo.index.retain(|p, _| {
                let selected = super::stage_selected(p.as_bytes(), &paths, all, false);
                super::keep_index(
                    selected,
                    selected && fs::symlink_metadata(root.join(p)).is_ok(),
                )
            });
        }
        repo.unmerged
            .retain(|path| !super::stage_selected(path.as_bytes(), &paths, all, false));
        for path in files {
            if !super::stage_selected(path.as_bytes(), &paths, all, from_input) {
                continue;
            }
            if !super::accept_ignored(
                force,
                !force && ignored(root, &path),
                repo.index.contains_key(&path),
            ) {
                continue;
            }
            let (mut e, mut bytes) = entry(root, &path, repo.width).map_err(|e| e.to_string())?;
            // These explicit fixture controls model Git's conversion result;
            // the production checkout must still inspect physical raw bytes.
            if path == "payload" {
                let attrs = fs::read_to_string(root.join(".gitattributes")).unwrap_or_default();
                bytes = super::stage_conversion(
                    bytes,
                    attrs.contains("payload filter=hide"),
                    attrs.contains("payload text"),
                );
                e.oid = hash("blob", &bytes, repo.width);
            }
            fs::write(common(root).join("objects").join(&e.oid), bytes)
                .map_err(|e| e.to_string())?;
            repo.index.insert(path, e);
        }
        save(root, repo)?;

        Ok(Vec::new())
    }

    // verus-boundary d8f1e8007ced0ba09a06a28344350da6a1ff64b5e73dbcf15ee3f3058639ab8b Observe tracked files for stage_tracked and persist commit_parents and branch_write results.
    fn record_commit(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        if super::stage_tracked(a) {
            let paths: Vec<_> = repo.index.keys().cloned().collect();
            for path in paths {
                if fs::symlink_metadata(root.join(&path)).is_ok() {
                    let (entry, bytes) =
                        entry(root, &path, repo.width).map_err(|e| e.to_string())?;
                    fs::write(common(root).join("objects").join(&entry.oid), bytes)
                        .map_err(|e| e.to_string())?;
                    repo.index.insert(path, entry);
                } else {
                    repo.index.remove(&path);
                }
            }
        }
        let amend = a.contains(&"--amend");
        let parents = super::commit_parents(
            amend,
            if amend {
                repo.parents.get(&repo.head).cloned()
            } else {
                None
            },
            (!amend && !repo.head.is_empty()).then(|| repo.head.clone()),
        )?;
        let snapshot = repo.index.clone();
        let oid = commit(root, repo, snapshot, parents)?;
        repo.head = oid.clone();
        if let Some(target) = super::branch_write(&repo.branch) {
            repo.refs.insert(target.to_owned(), oid);
        }
        save(root, repo)?;

        Ok(Vec::new())
    }

    // verus-boundary 6d18d9d5cdd7c56713ebf95300af8ec8032407e2cbd964881c51df9ac8d9ba1f Resolve tree_parents in order and serialize the commit object.
    fn commit_tree(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let snapshot = repo
            .trees
            .get(*a.get(1).ok_or("missing tree")?)
            .cloned()
            .ok_or("missing fixture tree")?;
        let parents = super::tree_parents(a)
            .into_iter()
            .map(|p| resolve(repo, p))
            .collect();
        let oid = commit(root, repo, snapshot, parents)?;
        save(root, repo)?;
        let out = format!("{oid}\n").into_bytes();

        Ok(out)
    }

    // verus-boundary 04778c56964c43988fa96ddb94e04ea34126e249015317c3534ab7f380d975ad Render revision_query selections with native path, object and reference observations and pass the collected bytes to finish_revision.
    fn rev_parse(
        root: &Path,
        repo: &mut Repository,
        a: &[&str],
        no_replace_objects: bool,
    ) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        let mut symbolic = false;
        let mut abbrev = false;
        let mut git_path = false;
        use super::RevisionQuery as Query;
        for &value in &a[1..] {
            let query = super::revision_query(
                value,
                git_path,
                abbrev,
                symbolic,
                repo.branch.is_empty(),
                value.ends_with("^{tree}"),
                value.starts_with('-'),
                value.contains(':'),
            );
            let text = match query {
                Query::BadPath => return Err(format!("unhandled rev-parse Git path {a:?}")),
                Query::ShallowPath => {
                    git_path = false;
                    common(root).join(value).display().to_string()
                }
                Query::Path => {
                    git_path = true;
                    continue;
                }
                Query::Symbolic => {
                    symbolic = true;
                    continue;
                }
                Query::Abbrev => {
                    abbrev = true;
                    continue;
                }
                Query::Skip => continue,
                Query::Root => root.to_str().unwrap().into(),
                Query::Common => common(root).to_str().unwrap().into(),
                Query::Metadata => metadata(root).to_str().unwrap().into(),
                Query::Bare => repo.bare.to_string(),
                Query::Inside => (!repo.bare).to_string(),
                Query::Shallow => common(root).join("shallow").is_file().to_string(),
                Query::Format => super::object_format(repo.width).into(),
                Query::Head => "HEAD".into(),
                Query::Short => repo.branch.trim_start_matches("refs/heads/").into(),
                Query::Full => repo.branch.clone(),
                Query::Tree if repo.trees.contains_key(value.trim_end_matches("^{tree}")) => {
                    value.trim_end_matches("^{tree}").into()
                }
                Query::Tree => hash(
                    "tree",
                    &serde_json::to_vec(tree(repo, value.trim_end_matches("^{tree}"))?).unwrap(),
                    repo.width,
                ),
                Query::Unsupported => {
                    return Err(format!("unhandled rev-parse {a:?}"));
                }
                Query::AtPath => object(repo, value, !no_replace_objects)?.0,
                Query::Object => {
                    let (oid, _) = object(repo, value, !no_replace_objects)?;
                    if !common(root).join("objects").join(&oid).is_file() {
                        return Err(format!("missing fixture object {value}"));
                    }
                    oid
                }
            };
            out.extend_from_slice(format!("{text}\n").as_bytes());
        }
        Ok(super::finish_revision(out, git_path)?)
    }

    // verus-boundary ad2f5a31bfeb2d41718afe089852cf85845c17e3b6776b6d2f963bf157139ce7 Read and render tree_source results after tree_query with literal_path filtering.
    fn ls_tree(repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        let (revision, selected) =
            super::tree_query(a).ok_or_else(|| format!("unhandled ls-tree {a:?}"))?;
        let snapshot = super::tree_source(repo.trees.get(revision), || tree(repo, revision))?;
        for (path, e) in snapshot {
            if selected.is_some_and(|s| !super::literal_path(path.as_bytes(), s.as_bytes())) {
                continue;
            }
            out.extend_from_slice(format!("{} blob {}\t{path}\0", e.mode, e.oid).as_bytes());
        }

        Ok(out)
    }

    // verus-boundary baec9b4cdf1e4f923391ab0d71c539561abd247b0a94e67800550eaadf496ebc Decode and read objects for object_read, batch_record and cat_file_output and write their selected bytes.
    fn cat_file(
        root: &Path,
        repo: &mut Repository,
        a: &[&str],
        input: &[u8],
        no_replace_objects: bool,
    ) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        match super::object_read(a) {
            super::ObjectRead::Batch(separator) => {
                use super::BatchRecord;
                for query in input.split(|b| *b == separator).filter(|s| !s.is_empty()) {
                    let query = std::str::from_utf8(query).map_err(|e| e.to_string())?;
                    let found =
                        object(repo, query, !no_replace_objects)
                            .ok()
                            .and_then(|(oid, kind)| {
                                fs::read(common(root).join("objects").join(&oid))
                                    .ok()
                                    .map(|bytes| (oid, kind, bytes))
                            });
                    match (super::batch_record(a[1], found.is_some()), found) {
                        (BatchRecord::Type, Some((oid, kind, _))) => {
                            out.extend_from_slice(format!("{oid} {kind}\n").as_bytes());
                        }
                        (
                            record @ (BatchRecord::Size | BatchRecord::Content),
                            Some((oid, kind, bytes)),
                        ) => {
                            out.extend_from_slice(
                                format!("{oid} {kind} {}\n", bytes.len()).as_bytes(),
                            );
                            if let BatchRecord::Content = record {
                                out.extend_from_slice(&bytes);
                                out.push(b'\n');
                            }
                        }
                        (BatchRecord::Missing, None) => {
                            out.extend_from_slice(format!("{query} missing\n").as_bytes());
                        }
                        _ => unreachable!("batch record differs from object observation"),
                    }
                }
            }
            super::ObjectRead::Single => {
                let (oid, kind) = object(repo, a[2], !no_replace_objects)?;
                let output = cat_file_output(a[1], kind).ok_or("wrong fixture object type")?;
                let bytes =
                    fs::read(common(root).join("objects").join(oid)).map_err(|e| e.to_string())?;
                match output {
                    CatFileOutput::Silent => {}
                    CatFileOutput::Kind => out = format!("{kind}\n").into_bytes(),
                    CatFileOutput::Bytes => out = bytes,
                }
            }
            super::ObjectRead::Invalid => return Err(format!("unhandled cat-file {a:?}")),
        }

        Ok(out)
    }

    // verus-boundary 8001b876678983aac5221a8c76d928bc765e96ede25452d5ec3e06e5b4d62342 Read the index and directory entries, pass their byte slices to directory_end, explicit_paths and excluded_path, then render listing_format records.
    fn ls_files(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        use super::{Listing, ListingFormat};
        let mut out = Vec::new();

        let mode = super::listing(
            a.contains(&"--unmerged"),
            repo.unmerged.len(),
            a.contains(&"--others"),
            a.contains(&"--directory"),
        );
        if let Listing::Conflicts(any) = mode {
            return Ok(if any {
                b"100644 fixture 1\tconflict\n".to_vec()
            } else {
                vec![]
            });
        }
        let selected = a.iter().position(|s| *s == "--").map(|i| &a[i + 1..]);
        let prefixes: Vec<_> = selected
            .unwrap_or_default()
            .iter()
            .filter_map(|s| s.strip_prefix(":(top,exclude,literal)").map(str::as_bytes))
            .collect();
        let mut files = Vec::new();
        let other = matches!(mode, Listing::Others(_));
        if other {
            walk(root, root, &mut files, false).map_err(|e| e.to_string())?;
            files.retain(|path| !super::excluded_path(path.as_bytes(), &prefixes));
        } else {
            files.extend(repo.index.keys().cloned());
        }
        files.sort();
        if matches!(mode, Listing::Others(true)) {
            let tracked: Vec<_> = repo.index.keys().map(String::as_bytes).collect();
            files = files
                .into_iter()
                .filter(|p| !repo.index.contains_key(p))
                .map(|mut path| {
                    path.truncate(super::directory_end(path.as_bytes(), &tracked));
                    path
                })
                .collect();
            files.sort();
            files.dedup();
        }
        let selectors: Vec<_> = match selected {
            Some(paths) => paths.iter().map(|s| s.as_bytes()).collect(),
            None => a[1..]
                .iter()
                .filter(|p| !p.starts_with('-'))
                .map(|s| s.as_bytes())
                .collect(),
        };
        let explicit = super::explicit_paths(selected.is_some(), &selectors);
        let format = super::listing_format(a.contains(&"--stage"), a.contains(&"-v"));
        let terminator = super::status_terminator(a.contains(&"-z"));
        let standard = a.contains(&"--exclude-standard");
        let show_ignored = a.contains(&"--ignored");
        for path in files {
            let tracked = repo.index.contains_key(&path);
            if !super::list_source(
                other,
                tracked,
                standard,
                other && !tracked && standard && ignored(root, &path),
                show_ignored,
            ) {
                continue;
            }
            if !super::list_path(
                explicit,
                explicit
                    && selectors
                        .iter()
                        .any(|p| super::literal_path(path.as_bytes(), p)),
                super::excluded_path(path.as_bytes(), &prefixes),
            ) {
                continue;
            }
            match format {
                ListingFormat::Stage => {
                    let e = &repo.index[&path];
                    out.extend_from_slice(format!("{} {} 0\t", e.mode, e.oid).as_bytes());
                }
                ListingFormat::Flag => {
                    out.extend_from_slice(
                        format!(
                            "{} ",
                            repo.flags.get(&path).map(String::as_str).unwrap_or("H")
                        )
                        .as_bytes(),
                    );
                }
                ListingFormat::Plain => {}
            }
            out.extend_from_slice(path.as_bytes());
            out.push(terminator);
        }

        Ok(out)
    }

    // verus-boundary 35d7af4fd652fe7822f6550e2987f21905d8f1784facc47fbbd743bd69807c42 Apply filtered_args to index separators, then persist index_action and cache_record results.
    fn update_index(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let args = super::filtered_args(&a[1..], super::Skip::Separator);
        use super::IndexAction;
        let arg = super::at(&args, 1);
        match super::index_action(args.len(), super::at(&args, 0), arg) {
            IndexAction::Remove => {
                repo.index.remove(arg);
            }
            IndexAction::Flag(flag) => {
                repo.flags.insert(arg.into(), flag.into());
            }
            IndexAction::Executable => {
                repo.index
                    .get_mut(arg)
                    .ok_or("missing fixture index path")?
                    .mode = "100755".into()
            }
            IndexAction::Add => {
                let parts: Vec<_> = args[2].split(',').collect();
                let (mode, oid, path) = super::cache_record(&parts)?;
                repo.index.insert(
                    path.into(),
                    Entry {
                        mode: mode.into(),
                        oid: oid.into(),
                    },
                );
            }
            IndexAction::Invalid => return Err(format!("unsupported update-index {a:?}")),
        }
        save(root, repo)?;

        Ok(Vec::new())
    }

    // verus-boundary 9bfff6cddb512073117bb5b5e2b71bc20906055898d0e75ecc3a8662e3718f72 Read refs for observed_ref and apply ref_effect after ref_operands, ref_update_target and ref_compare_allows.
    fn update_ref(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let args = super::filtered_args(&a[1..], super::Skip::NoDeref);
        let (selected, delete, replacement, expected) = super::ref_operands(&args)?;
        let name = super::ref_update_target(selected, &repo.branch, a.contains(&"--no-deref"));
        let current =
            super::observed_ref(name, &repo.head, repo.refs.get(name).map(String::as_str));
        let effect = super::ref_effect(
            name,
            &repo.branch,
            delete,
            super::ref_compare_allows(current.as_bytes(), expected.map(str::as_bytes)),
        )?;
        match effect {
            None => {
                repo.refs.remove(name);
                let _ = fs::remove_file(common(root).join(name));
            }
            Some(update_head) => {
                let oid = resolve(repo, replacement.ok_or("missing update-ref object")?);
                tree(repo, &oid)?;
                repo.symbolic.remove(name);
                repo.refs.insert(name.into(), oid.clone());
                if update_head {
                    repo.head = oid;
                }
            }
        }
        save(root, repo)?;

        Ok(Vec::new())
    }

    // verus-boundary 679a3ba65cfcae5cd4ddcdb2e98656d8c2f34ae58261f682b46e168c931f3a5d Apply reset_effect to files and index, then persist the branch_write target.
    fn reset(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let (hard, update_index) = super::reset_effect(a[1]);
        if hard {
            checkout(root, repo, a[2])?;
        } else {
            if update_index {
                repo.index = tree(repo, a[2])?.clone();
            }
            repo.head = resolve(repo, a[2]);
        }
        if let Some(target) = super::branch_write(&repo.branch) {
            repo.refs.insert(target.to_owned(), repo.head.clone());
        }
        save(root, repo)?;

        Ok(Vec::new())
    }

    // verus-boundary 18e644a6cb0645f8e8b21853bae103db6122dfdd930cf1a4159e6cd4a39796d5 Materialize path_revision or switch_target after checkout_action, apply attach_branch and branch_write, then unlock before a switch hook.
    fn checkout_branch(
        root: &Path,
        repo: &mut Repository,
        a: &[&str],
        command_lock: fs::File,
    ) -> Result<Vec<u8>, String> {
        let args = super::filtered_args(&a[1..], super::Skip::Quiet);
        use super::CheckoutAction;
        match super::checkout_action(super::at(&args, 0), args.iter().position(|v| *v == "--")) {
            CheckoutAction::Orphan => {
                repo.branch = format!("refs/heads/{}", args.get(1).ok_or("missing orphan name")?);
                repo.head.clear();
                save(root, repo)?;
            }
            CheckoutAction::Paths(at) => {
                let revision = super::path_revision(&args);
                let snap = tree(repo, revision)?.clone();
                for path in &args[at + 1..] {
                    let e = snap.get(*path).ok_or("missing checkout fixture path")?;
                    fs::write(
                        root.join(path),
                        fs::read(common(root).join("objects").join(&e.oid))
                            .map_err(|e| e.to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    repo.index.insert((*path).into(), e.clone());
                }
                save(root, repo)?;
            }
            CheckoutAction::Switch => {
                let (revision, new) = super::switch_target(&args)?;
                let branch = if let Some(name) = new {
                    format!("refs/heads/{name}")
                } else {
                    let branch = format!("refs/heads/{revision}");
                    if super::attach_branch(
                        args.contains(&"--detach"),
                        repo.refs.contains_key(&branch),
                    ) {
                        branch
                    } else {
                        String::new()
                    }
                };
                let oid = resolve(repo, revision);
                checkout(root, repo, &oid)?;
                repo.branch = branch;
                if let Some(target) = super::branch_write(&repo.branch) {
                    repo.refs.insert(target.to_owned(), oid);
                }
                save(root, repo)?;
                drop(command_lock);
                run_hook(root)?;
            }
        }

        Ok(Vec::new())
    }

    // verus-boundary 4182c60b1b547126f5405323e2b119c46234f4158dfcf6657bc8cda3e7acafbf Observe file bytes and OS error kinds for status_observation, pass entries to status_tracked and status_untracked and write porcelain records.
    fn status(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        let empty = Tree::new();
        let snapshot = if repo.head.is_empty() {
            &empty
        } else {
            tree(repo, "HEAD")?
        };
        let report_ignored = a.contains(&"--ignored");
        let terminator = super::status_terminator(a.contains(&"-z"));
        let mut files = Vec::new();
        walk(root, root, &mut files, !report_ignored).map_err(|e| e.to_string())?;
        let mut write_record = |(first, second), path: &str| {
            out.extend_from_slice(&[first, second]);
            out.push(b' ');
            out.extend_from_slice(path.as_bytes());
            out.push(terminator);
        };
        let core_filemode = repo.config.get("core.filemode").map(String::as_str);
        let paths: std::collections::BTreeSet<_> =
            snapshot.keys().chain(repo.index.keys()).cloned().collect();
        for path in paths {
            let read = entry(root, &path, repo.width)
                .map(|(actual, _)| actual)
                .map_err(|error| {
                    let kind = error.kind();
                    (
                        error,
                        kind == io::ErrorKind::NotFound,
                        kind == io::ErrorKind::NotADirectory,
                        kind == io::ErrorKind::IsADirectory,
                    )
                });
            let actual = super::status_observation(read)
                .map_err(|error| traversal_error(&root.join(&path), error).to_string())?;
            if let Some(status) = super::status_tracked(
                snapshot.get(&path).map(Entry::fields),
                repo.index.get(&path).map(Entry::fields),
                actual.as_ref().map(Entry::fields),
                core_filemode,
            ) {
                write_record(status, &path);
            }
        }
        for path in files {
            let tracked = snapshot.contains_key(&path) || repo.index.contains_key(&path);
            // The default walk already pruned ignored paths before opening them.
            let matched_ignore = !tracked && report_ignored && ignored(root, &path);
            if let Some(status) = super::status_untracked(tracked, matched_ignore, report_ignored) {
                write_record(status, &path);
            }
        }

        Ok(out)
    }

    // verus-boundary ee5bfc5b28776836f260fcbcbcf310e75ac15aa440f59c6169cadfc4df6d2d1b Decode patch bytes, persist apply_change outcomes and pass the saved conflict count to reject_conflicts.
    fn apply_patch(root: &Path, repo: &mut Repository, input: &[u8]) -> Result<Vec<u8>, String> {
        // Opaque command-boundary fixture data, produced by this same
        // mock's diff. Production forwards these original bytes unchanged.
        let patch: Vec<(String, Option<Entry>, Option<Entry>, Vec<u8>)> =
            serde_json::from_slice(input).map_err(|e| e.to_string())?;
        let mut conflicts = BTreeSet::new();
        for (path, base, next, bytes) in patch {
            let ours = repo.index.get(&path);
            if !super::apply_change(ours == base.as_ref(), ours == next.as_ref()) {
                conflicts.insert(path);
                continue;
            }
            match next {
                Some(next) => {
                    fs::write(common(root).join("objects").join(&next.oid), bytes)
                        .map_err(|e| e.to_string())?;
                    materialize(root, &path, &next)?;
                    repo.index.insert(path, next);
                }
                None => {
                    if fs::symlink_metadata(root.join(&path)).is_ok() {
                        fs::remove_file(root.join(&path)).map_err(|e| e.to_string())?;
                    }
                    repo.index.remove(&path);
                }
            }
        }
        repo.unmerged = conflicts;
        save(root, repo)?;
        super::reject_conflicts(repo.unmerged.len(), "fixture apply conflict")?;

        Ok(Vec::new())
    }

    // verus-boundary 87e3784a301d241aa0e1e2835d37d5f2088d650dff4d215a4c3e8bb93128c616 Supply native reference files and records to filtered_args and symbolic_action.
    fn symbolic_ref(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        let args = super::filtered_args(&a[1..], super::Skip::Symbolic);
        use super::SymbolicRef;
        let reference = super::at(&args, 0);
        match super::symbolic_action(args.len(), reference, !repo.branch.is_empty()) {
            SymbolicRef::ReadHead => {
                out = format!(
                    "{}\n",
                    if a.contains(&"--short") {
                        repo.branch.trim_start_matches("refs/heads/")
                    } else {
                        &repo.branch
                    }
                )
                .into_bytes()
            }
            SymbolicRef::SetHead => {
                let reference = &args[1];
                repo.branch = (*reference).into();
                repo.head = resolve(repo, reference);
                save(root, repo)?;
            }
            SymbolicRef::Read => {
                let path = common(root).join(reference);
                let bytes = fs::read_to_string(path).map_err(|_| "not a symbolic fixture ref")?;
                let target = bytes
                    .trim()
                    .strip_prefix("ref: ")
                    .ok_or("not a symbolic fixture ref")?;
                out = format!("{target}\n").into_bytes();
            }
            SymbolicRef::Set => {
                let target = args[1];
                repo.symbolic.insert(reference.into(), target.into());
                repo.refs.insert(reference.into(), resolve(repo, target));
                let path = common(root).join(reference);
                fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
                fs::write(path, format!("ref: {target}\n")).map_err(|e| e.to_string())?;
                save(root, repo)?;
            }
            SymbolicRef::Invalid => return Err(format!("unhandled symbolic-ref {a:?}")),
        }

        Ok(out)
    }

    // verus-boundary 7cf5e533c81b90df0c3207c02ee52eeac4bf87c8b64197adec4526d444601120 Persist branch_action and rename_pair, moving the current branch only when affects_head selects it.
    fn branch(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        use super::BranchAction;
        let args = super::filtered_args(&a[1..], super::Skip::Options);
        match super::branch_action(
            a.len(),
            super::at(a, 1),
            a.iter().any(|v| matches!(*v, "-d" | "-D" | "--delete")),
            a.contains(&"-m") || a.contains(&"-M"),
        ) {
            BranchAction::Show => {
                return Ok(
                    format!("{}\n", repo.branch.trim_start_matches("refs/heads/")).into_bytes(),
                );
            }
            BranchAction::Delete => {
                for name in args {
                    let name = format!("refs/heads/{name}");
                    repo.refs.remove(&name);
                    let _ = fs::remove_file(common(root).join(name));
                }
            }
            BranchAction::Rename => {
                let (old, new) =
                    super::rename_pair(&args, repo.branch.trim_start_matches("refs/heads/"))?;
                let old = format!("refs/heads/{old}");
                let new = format!("refs/heads/{new}");
                let oid = repo.refs.remove(&old).ok_or("missing branch")?;
                let _ = fs::remove_file(common(root).join(&old));
                repo.refs.insert(new.clone(), oid);
                if super::affects_head(&repo.branch, &old) {
                    repo.branch = new;
                }
            }
            BranchAction::Create => {
                let name = args.first().ok_or("missing branch")?;
                let oid = resolve(repo, args.get(1).copied().unwrap_or("HEAD"));
                tree(repo, &oid)?;
                repo.refs.insert(format!("refs/heads/{name}"), oid);
            }
        }
        save(root, repo)?;

        Ok(Vec::new())
    }

    // verus-boundary 06a80ea8454b58cc2bb499699e85abdbe5870e5e3b1027c52c0717dcf94b164f Project CLI flags and stored references into visible_ref and ref_format, then render records and return require_ref.
    fn show_refs(repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        use super::RefFormat;
        let mut out = Vec::new();

        let each = a[0] == "for-each-ref";
        let format = super::ref_format(
            a.contains(&"--format=%(refname)"),
            a.contains(&"--format=%(refname) %(objectname) %(symref)"),
            a.contains(&"--hash"),
            each,
        );
        let selected = a.iter().find(|v| v.starts_with("refs/"));
        for (name, oid) in &repo.refs {
            if !super::visible_ref(
                each,
                oid.is_empty(),
                repo.symbolic
                    .get(name)
                    .is_some_and(|target| !repo.refs.contains_key(target)),
                selected.is_some(),
                selected.is_some_and(|p| name == *p),
                selected.is_some_and(|p| name.starts_with(*p)),
            ) {
                continue;
            }
            let line = match format {
                RefFormat::Name => format!("{name}\n"),
                RefFormat::Details => format!(
                    "{name} {oid} {}\n",
                    repo.symbolic.get(name).map(String::as_str).unwrap_or("")
                ),
                RefFormat::Hash => format!("{oid}\n"),
                RefFormat::Commit => format!("{oid} commit\t{name}\n"),
                RefFormat::Plain => format!("{oid} {name}\n"),
            };
            out.extend_from_slice(line.as_bytes());
        }
        Ok(super::require_ref(
            out,
            a[0] == "show-ref",
            "missing fixture reference",
        )?)
    }

    // verus-boundary ebc1ce8e56d4c57b6ca454e884ded615e11e7a92739c8a504f5a58e7b87693f8 Supply URL and configuration records for remote_action and remote_urls, format the selected targets and persist changes.
    fn remote_command(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        use super::RemoteAction;
        match super::remote_action(a.len(), super::at(a, 1), super::at(a, 2), super::at(a, 3)) {
            RemoteAction::Set => {
                let (name, url) = (&a[2], &a[3]);
                repo.remotes.insert((*name).into(), (*url).into());
                save(root, repo)?;
            }
            RemoteAction::Read => {
                let name = &a[2];
                out = format!("{}\n", repo.remotes.get(*name).ok_or("missing remote")?).into_bytes()
            }
            RemoteAction::PushUrls => {
                let name = &a[4];
                let key = format!("remote.{name}.pushurl");
                let (primary, push) = super::remote_urls(
                    repo.remotes.get(*name).map(String::as_str),
                    repo.config.get(&key).map(String::as_str),
                )?;
                out = if let Some(extra) = push {
                    format!("{primary}\n{extra}\n")
                } else {
                    format!("{primary}\n")
                }
                .into_bytes();
            }
            RemoteAction::Invalid => return Err(format!("unhandled remote {a:?}")),
        }
        Ok(out)
    }

    // verus-boundary fb9ec572995273ee77aec6807323a7c0b255d3ec8bfcd729b3c258297751b62c Load the fixture after option_arg filtering and render remote_ref, emit_symref and require_ref results.
    fn ls_remote(repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        let mut args = a[1..].iter().filter(|v| !super::option_arg(v)).copied();
        let other = load(&remote(repo, args.next().ok_or("missing remote")?))?;
        let patterns: Vec<_> = args.map(str::as_bytes).collect();
        let symref = a.contains(&"--symref");
        for (name, oid) in &other.refs {
            if super::remote_ref(name.as_bytes(), &patterns) {
                if let Some(target) = super::emit_symref(symref, || other.symbolic.get(name)) {
                    out.extend_from_slice(format!("ref: {target}\t{name}\n").as_bytes());
                }
                out.extend_from_slice(format!("{oid}\t{name}\n").as_bytes());
            }
        }
        Ok(super::require_ref(
            out,
            a.contains(&"--exit-code"),
            "missing remote fixture reference",
        )?)
    }

    // verus-boundary 4363d899641156d74aae9a2dd8c30ffe8703b0ccc95aef311ce8f14d6f00cc15 Read remote objects and persist transfer_pair, track_fetch, push_flags, lease_allows, push_effect, ancestry and affects_head decisions.
    fn transfer(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let args = super::filtered_args(&a[1..], super::Skip::Options);
        let name = super::transfer_remote(&args)?;
        let path = remote(repo, name);
        if a[0] == "fetch" {
            let other =
                load(&path).map_err(|e| format!("unhandled Git fixture command: {a:?}; {e}"))?;
            let spec = super::fetch_spec(&args).trim_start_matches('+');
            let (from, to) = super::transfer_pair(spec, spec.split_once(':'), true);
            let oid = resolve(&other, from);
            tree(&other, &oid)?;
            let depth = a
                .iter()
                .find_map(|v| v.strip_prefix("--depth="))
                .map(|v| v.parse::<usize>().map_err(|e| e.to_string()))
                .transpose()?;
            if !super::valid_depth(depth) {
                return Err("fixture fetch depth must be positive".into());
            }
            let (retained, mut boundary, _) =
                super::walk_history(&other.parents, &oid, depth, None);
            let source_objects = common(&path).join("objects");
            let target_objects = common(root).join("objects");
            let mut imported = BTreeSet::<String>::new();
            for current in retained {
                let snapshot = tree(&other, &current)?.clone();
                let tree_oid = hash("tree", &serde_json::to_vec(&snapshot).unwrap(), repo.width);
                for object in std::iter::once(&current)
                    .chain(std::iter::once(&tree_oid))
                    .chain(snapshot.values().map(|entry| &entry.oid))
                {
                    let observed = if imported.insert(object.clone()) {
                        let target = target_objects.join(object);
                        let exists = target.try_exists().map_err(|e| e.to_string())?;
                        Some((target, exists))
                    } else {
                        None
                    };
                    if let Some(target) = fetch_object_destination(observed) {
                        fs::copy(source_objects.join(object), target).map_err(|e| e.to_string())?;
                    }
                }
                repo.trees.insert(tree_oid, snapshot.clone());
                repo.commits.insert(current.clone(), snapshot);
                repo.parents.insert(
                    current.clone(),
                    other.parents.get(&current).cloned().unwrap_or_default(),
                );
            }
            repo.refs.insert(to.into(), oid.clone());
            if super::track_fetch(to) {
                repo.refs.insert(
                    format!(
                        "refs/remotes/{name}/{}",
                        from.trim_start_matches("refs/heads/")
                    ),
                    oid.clone(),
                );
            }
            fs::write(common(root).join("FETCH_HEAD"), format!("{oid}\n"))
                .map_err(|e| e.to_string())?;
            let (clear_boundary, write_boundary) = fetch_shallow_effect(
                a.contains(&"--unshallow"),
                depth.is_some(),
                boundary.is_empty(),
            );
            if clear_boundary {
                let _ = fs::remove_file(common(root).join("shallow"));
            }
            if write_boundary {
                let previous = fs::read_to_string(common(root).join("shallow")).unwrap_or_default();
                boundary.extend(previous.lines().map(str::to_owned));
                fs::write(
                    common(root).join("shallow"),
                    boundary
                        .into_iter()
                        .map(|v| format!("{v}\n"))
                        .collect::<String>(),
                )
                .map_err(|e| e.to_string())?;
            }
            save(root, repo)?;
        } else {
            let mut other = load(&path)?;
            import(&path, &mut other, root)?;
            let (delete, force, has_lease) = super::push_flags(a);
            for spec in &args[1..] {
                let (from, to) = super::transfer_pair(spec, spec.split_once(':'), false);
                let to = if super::push_branch(to) {
                    format!("refs/heads/{to}")
                } else {
                    to.into()
                };
                for lease in a
                    .iter()
                    .filter_map(|v| v.strip_prefix("--force-with-lease="))
                {
                    let (reference, expected) = super::lease_pair(lease.split_once(':'))?;
                    if !super::lease_allows(
                        reference,
                        &to,
                        other.refs.get(reference).map(String::as_str).unwrap_or(""),
                        expected,
                    ) {
                        use std::io::Write;
                        io::stdout()
                            .write_all(b"! [rejected] (stale info)\n")
                            .map_err(|e| e.to_string())?;
                        return Err("fixture remote lease rejected".into());
                    }
                }
                let effect = super::push_effect(
                    from.is_empty(),
                    delete,
                    spec.starts_with('+'),
                    force,
                    has_lease,
                );
                let Some(forced) = effect else {
                    other.refs.remove(&to);
                    let _ = fs::remove_file(common(&path).join(&to));
                    continue;
                };
                {
                    let from = from.trim_start_matches('+');
                    let oid = resolve(repo, from);
                    tree(repo, &oid)?;
                    let previous = super::push_tip_to_check(forced, other.refs.get(&to));
                    let ancestry = previous.map(|old| ancestor(&other, old, &oid));
                    if !super::push_accepts_ancestry(ancestry) {
                        return Err("fixture remote non-fast-forward rejected".into());
                    }
                    other.refs.insert(to.clone(), oid.clone());
                    repo.refs.insert(
                        format!(
                            "refs/remotes/{name}/{}",
                            to.trim_start_matches("refs/heads/")
                        ),
                        oid.clone(),
                    );
                    if super::affects_head(&other.branch, &to) {
                        other.head = oid;
                    }
                }
            }
            save(&path, &other)?;
            save(root, repo)?;
        }

        Ok(Vec::new())
    }

    // verus-boundary 86444d2fe6ae67493c87bab4899bf1c30e9b5cb2c072766ed68768830669ba79 Resolve and validate ordered unique commits, supply walk_history ancestry to independent_tip and render survivors.
    fn independent(repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        let commits: BTreeSet<_> = a[2..].iter().map(|oid| resolve(repo, oid)).collect();
        for commit in &commits {
            tree(repo, commit)?;
        }
        let commits: Vec<_> = commits.into_iter().collect();
        for commit in &commits {
            if super::independent_tip(commit, &commits, |base, head| ancestor(repo, base, head)) {
                out.extend_from_slice(commit.as_bytes());
                out.push(b'\n');
            }
        }

        Ok(out)
    }

    // verus-boundary 846518c082e71a2c11a77f100608daa1b7701063b3a45193957341eefb5319e2 Read shallow records, feed ancestry and parent order to select_revision and revision_parents, parse numbers and render revision_limit output.
    fn rev_list(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        let shallow: std::collections::BTreeSet<_> =
            fs::read_to_string(common(root).join("shallow"))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect();
        let revision = a.last().ok_or("missing revision")?;
        let selected = revision
            .split_once("..")
            .map(|(_, head)| head)
            .unwrap_or(revision);
        let oid = resolve(repo, selected);
        tree(repo, &oid)?;
        let excluded = revision.split_once("..").map(|(base, _)| base);
        let mut pending = vec![oid];
        let mut seen = std::collections::BTreeSet::new();
        let mut selected = Vec::new();
        while let Some(next) = pending.pop() {
            let omit = excluded.is_some_and(|base| ancestor(repo, &next, base));
            if !super::select_revision(&mut seen, &next, omit) {
                continue;
            }
            selected.push(next.clone());
            if let Some(parents) =
                revision_parents(shallow.contains(&next), repo.parents.get(&next))
            {
                pending.extend(parents.iter().rev().cloned());
            }
        }
        let Some(limit) = super::revision_limit(a.contains(&"--count"), a.contains(&"-1"), || {
            a.windows(2)
                .find(|pair| pair[0] == "-n")
                .map(|pair| pair[1].parse::<usize>().ok())
        })?
        else {
            return Ok(format!("{}\n", selected.len()).into_bytes());
        };
        for oid in selected.into_iter().take(limit) {
            out.extend_from_slice(oid.as_bytes());
            if a.contains(&"--parents") {
                for parent in revision_parents(shallow.contains(&oid), repo.parents.get(&oid))
                    .into_iter()
                    .flatten()
                {
                    out.extend_from_slice(format!(" {parent}").as_bytes());
                }
            }
            out.push(b'\n');
        }

        Ok(out)
    }

    // verus-boundary 0b588d3b5fa62974457cdfee11a1e7b2ec4cd1dbd8ca5bed018b0d5cea7a182f Materialize merge_fast_forward or persist a two-parent snapshot and apply branch_write.
    fn merge(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let head = resolve(repo, a.last().ok_or("missing merge head")?);
        let ancestry = a
            .contains(&"--ff-only")
            .then(|| ancestor(repo, &repo.head, &head));
        let oid = if super::merge_fast_forward(ancestry)? {
            head
        } else {
            let mut snapshot = tree(repo, "HEAD")?.clone();
            snapshot.extend(tree(repo, &head)?.clone());
            let parents = vec![repo.head.clone(), head];
            commit(root, repo, snapshot, parents)?
        };
        checkout(root, repo, &oid)?;
        if let Some(target) = super::branch_write(&repo.branch) {
            repo.refs.insert(target.to_owned(), oid);
        }
        save(root, repo)?;

        Ok(Vec::new())
    }

    // verus-boundary ca7005500712e3d8fad5af731cf14bf26a166132601b4942dd1d872313a864fc Observe unmerged records and serialize the index to storage only after reject_conflicts succeeds.
    fn write_tree(root: &Path, repo: &mut Repository) -> Result<Vec<u8>, String> {
        super::reject_conflicts(repo.unmerged.len(), "fixture index has unmerged entries")?;
        let bytes = serde_json::to_vec(&repo.index).unwrap();
        let oid = hash("tree", &bytes, repo.width);
        repo.trees.insert(oid.clone(), repo.index.clone());
        fs::write(common(root).join("objects").join(&oid), bytes).map_err(|e| e.to_string())?;
        save(root, repo)?;
        let out = format!("{oid}\n").into_bytes();

        Ok(out)
    }

    // verus-boundary 0ee27c5afa871d86818e9966d4e2a4ee65b1cc38b9dc1085bcd4598ec5b56ead Supply tree and commit records to tree_source and merge_inputs, observe entry equality for merge_entry, then persist the index and conflict set.
    fn read_tree(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        let get = |name: &str| {
            super::tree_source(repo.trees.get(name), || {
                repo.commits
                    .get(&resolve(repo, name))
                    .ok_or_else(|| format!("missing fixture tree {name}"))
            })
            .cloned()
        };
        match super::read_tree_mode(a.len(), super::at(a, 1)) {
            Some(false) => {
                repo.index = get(a[1])?;
                repo.unmerged.clear();
            }
            Some(true) => {
                let (base, ours, theirs) = super::merge_inputs(a[2], a[3], a[4], get)?;
                let paths: std::collections::BTreeSet<_> = base
                    .keys()
                    .chain(ours.keys())
                    .chain(theirs.keys())
                    .cloned()
                    .collect();
                let mut index = Tree::new();
                let mut unmerged = BTreeSet::new();
                for path in paths {
                    let (b, o, t) = (base.get(&path), ours.get(&path), theirs.get(&path));
                    let (selected, conflict) = super::merge_entry(o, t, o == t, o == b, t == b);
                    if conflict {
                        unmerged.insert(path.clone());
                    }
                    if let Some(entry) = selected {
                        index.insert(path, entry.clone());
                    }
                }
                repo.index = index;
                repo.unmerged = unmerged;
            }
            None => return Err(format!("unhandled fixture read-tree {a:?}")),
        }
        save(root, repo)?;

        Ok(Vec::new())
    }

    // verus-boundary 2a7c9bccd9f1278f986c7b99c7d4ec0b1a4abfeb3e05646b731414688bf3062d Read trees through tree_source and selectors through filtered_args, then render deletion_query, deleted_path, diff_target and diff_row results.
    fn diff(root: &Path, repo: &mut Repository, a: &[&str]) -> Result<Vec<u8>, String> {
        use super::{DiffRow, DiffTarget};
        let mut out = Vec::new();

        if super::deletion_query(a) {
            let empty = Tree::new();
            let before = if repo.head.is_empty() {
                &empty
            } else {
                tree(repo, "HEAD")?
            };
            for path in before.keys() {
                if super::deleted_path(
                    repo.index.contains_key(path),
                    path.as_bytes(),
                    a[8].as_bytes(),
                ) {
                    out.extend_from_slice(path.as_bytes());
                    out.push(0);
                }
            }
            return Ok(out);
        }
        let stop = a.iter().position(|v| *v == "--").unwrap_or(a.len());
        let revisions = super::filtered_args(&a[1..stop], super::Skip::Options);
        let cached = a.contains(&"--cached");
        let target = super::diff_target(revisions.len(), cached);
        if matches!(target, DiffTarget::Working) {
            out = changed_paths(root, repo, tree(repo, "HEAD")?, cached)?.into_bytes();
        } else {
            let get = |name: &str| {
                super::tree_source(repo.trees.get(name), || {
                    repo.commits
                        .get(&resolve(repo, name))
                        .ok_or_else(|| format!("missing fixture tree {name}"))
                })
            };
            let before = get(revisions[0])?;
            let after = match target {
                DiffTarget::Revision => get(revisions[1])?,
                DiffTarget::Index => &repo.index,
                _ => return Err(format!("unsupported fixture diff {a:?}")),
            };
            let mut patch = Vec::new();
            let binary = a.contains(&"--binary");
            let names = a.contains(&"--name-only");
            let nul = a.contains(&"-z");
            let paths = a.get(stop + 1..).unwrap_or_default();
            for path in before
                .keys()
                .chain(after.keys())
                .collect::<std::collections::BTreeSet<_>>()
            {
                match super::diff_row(
                    before.get(path) == after.get(path),
                    || paths.is_empty() || paths.contains(&path.as_str()),
                    binary,
                    names,
                    nul,
                ) {
                    DiffRow::Skip => continue,
                    DiffRow::Patch => {
                        let bytes = after
                            .get(path)
                            .map(|e| fs::read(common(root).join("objects").join(&e.oid)))
                            .transpose()
                            .map_err(|e| e.to_string())?
                            .unwrap_or_default();
                        patch.push((
                            path.clone(),
                            before.get(path).cloned(),
                            after.get(path).cloned(),
                            bytes,
                        ));
                    }
                    DiffRow::Name(end) => {
                        out.extend_from_slice(path.as_bytes());
                        out.push(end);
                    }
                    DiffRow::Invalid => return Err(format!("unsupported fixture diff {a:?}")),
                }
            }
            if !patch.is_empty() {
                out = serde_json::to_vec(&patch).map_err(|e| e.to_string())?;
            }
        }

        Ok(out)
    }

    // verus-boundary 9ca2e91dfc58779582dc4444bda7e9e69b8196486088b29b4dbe7d2965245046 Read and decode native reflog data for valid_reflog and render the sequence returned by newest_first.
    fn reflog(root: &Path, a: &[&str]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();

        if !super::valid_reflog(a) {
            return Err(format!("unhandled fixture reflog {a:?}"));
        }
        let bytes =
            fs::read(metadata(root).join("fixture-reflog.json")).map_err(|e| e.to_string())?;
        let entries: Vec<String> = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        for oid in super::newest_first(entries) {
            out.extend_from_slice(format!("{oid}\n").as_bytes());
        }

        Ok(out)
    }

    // verus-boundary 070b4f6c1a933747568d04558dc2df3c0c8d6230cab609ab0d139c1064675d19 Read host argv and pass it to the fixture dispatcher.
    pub fn main() {
        dispatch(&std::env::args().skip(1).collect::<Vec<_>>());
    }

    // verus-boundary c3af12598e4d5057acbc7483e2c3e0202879ada9e2a4606f2d109b7060bfd459 Connect reads_input and model_error_exit to native stdin, stdout, stderr and process exit.
    pub fn dispatch(args: &[String]) {
        use std::io::Write;

        let mut input = Vec::new();
        if args
            .iter()
            .any(|s| super::reads_input(s, s.starts_with("--batch")))
        {
            io::stdin().read_to_end(&mut input).unwrap();
        }
        let result = run(std::env::current_dir().unwrap(), args, &input).and_then(|bytes| {
            let mut stdout = io::stdout().lock();
            stdout
                .write_all(&bytes)
                .and_then(|()| stdout.flush())
                .map_err(|error| format!("write stdout: {error}"))
        });
        if let Err(error) = result {
            eprintln!("{error}");
            let hook_status = super::hook_exit_suffix(error.as_bytes())
                .and_then(|suffix| std::str::from_utf8(suffix).ok())
                .and_then(|value| value.parse::<i32>().ok());
            std::process::exit(super::model_error_exit(&error, hook_status));
        }
    }

    // The model only supplies interfaces used by the registered snapshot, event,
    // source-custody and lifecycle cases. It never discovers or executes Git.
    // verus-boundary 5d23be5fdd3b38d09f2c566b417e281d0370da77f7619acc5257f3c6523ffbe7 Supply mode and process observations to checkout_hook and forward the selected bytes and status through hook_streams.
    fn run_hook(root: &Path) -> Result<(), String> {
        let path = common(root).join("hooks/post-checkout");
        let status = super::checkout_hook(
            path.is_file(),
            || {
                fs::metadata(&path)
                    .map(|m| m.permissions().mode())
                    .map_err(|e| e.to_string())
            },
            |args| {
                let mut command = std::process::Command::new(&path);
                command.current_dir(root).args(args);
                // This external command mock has no local capability scopes. Its
                // native hook inherits the already inheritable opaque descriptors
                // and their environment binding, as an ordinary Git child does.
                let output = command.output().map_err(|e| e.to_string())?;
                use std::io::Write;
                super::hook_streams(
                    output.stdout,
                    output.stderr,
                    output.status.success(),
                    output.status.code(),
                    |bytes| io::stdout().write_all(&bytes).map_err(|e| e.to_string()),
                    |bytes| io::stderr().write_all(&bytes).map_err(|e| e.to_string()),
                )
            },
        )?;
        if let Some(code) = status {
            return Err(format!("fixture hook exit:{code}"));
        }
        Ok(())
    }
    // verus-boundary 4cd705bf67a7c7fd6b2774782c9e4c286661c3b658df5a70732547bc4689a117 Resolve both repository names and pass the deserialized parent map to walk_history.
    fn ancestor(repo: &Repository, base: &str, head: &str) -> bool {
        super::walk_history(
            &repo.parents,
            &resolve(repo, head),
            None,
            Some(&resolve(repo, base)),
        )
        .2
    }
    // verus-boundary 529deacea368fee58a96e9876bc1a6b6a32919ac220f6dd433a66bb886d19942 Write tag_fields and native storage effects using after_file_change for rename and removal and delegate the remaining operations.
    fn extra(
        operation: super::Operation,
        root: &Path,
        repo: &mut Repository,
        a: &[&str],
        input: &[u8],
    ) -> Result<Vec<u8>, String> {
        use super::Operation;
        match operation {
            Operation::Tag => {
                let (name, message, revision) = super::tag_fields(a)
                    .ok_or_else(|| format!("unhandled Git fixture argv: {a:?}"))?;
                let target = resolve(repo, revision);
                tree(repo, &target)?;
                let bytes = format!("object {target}\ntype commit\ntag {name}\n\n{message}\n");
                let oid = hash("tag", bytes.as_bytes(), repo.width);
                fs::write(common(root).join("objects").join(&oid), bytes)
                    .map_err(|e| e.to_string())?;
                repo.tags.insert(oid.clone(), target);
                repo.refs.insert(format!("refs/tags/{name}"), oid);
                save(root, repo)?;
            }
            Operation::Apply => return apply_patch(root, repo, input),
            Operation::Symbolic => return symbolic_ref(root, repo, a),
            Operation::Branch => return branch(root, repo, a),
            Operation::ShowRefs => return show_refs(repo, a),
            Operation::Remote => return remote_command(root, repo, a),
            Operation::LsRemote => return ls_remote(repo, a),
            Operation::Transfer => return transfer(root, repo, a),
            Operation::IsAncestor => super::ancestor_result(ancestor(repo, a[2], a[3]))?,
            Operation::Independent => return independent(repo, a),
            Operation::RevList => return rev_list(root, repo, a),
            Operation::Merge => return merge(root, repo, a),
            Operation::WriteTree => return write_tree(root, repo),
            Operation::ReadTree => return read_tree(root, repo, a),
            Operation::Move => {
                let moved = fs::rename(root.join(a[1]), root.join(a[2])).map_err(|e| e.to_string());
                super::after_file_change(moved, || {
                    let e = repo.index.remove(a[1]).ok_or("missing fixture mv path")?;
                    repo.index.insert(a[2].into(), e);
                    save(root, repo)
                })?;
            }
            Operation::Remove => {
                let removed = fs::remove_file(root.join(a[1])).map_err(|e| e.to_string());
                super::after_file_change(removed, || {
                    repo.index.remove(a[1]);
                    save(root, repo)
                })?;
            }
            Operation::Replace => {
                let original = resolve(repo, a[1]);
                let replacement = resolve(repo, a[2]);
                tree(repo, &original)?;
                tree(repo, &replacement)?;
                repo.refs
                    .insert(format!("refs/replace/{original}"), replacement);
                save(root, repo)?;
            }
            Operation::Diff => return diff(root, repo, a),
            Operation::Reflog => return reflog(root, a),
            _ => return Err(format!("unhandled Git fixture command: {a:?}")),
        }
        Ok(Vec::new())
    }
    // verus-boundary 12b1391e0e611fb5fb8927babbddcc347b46d57383e1757557f3bab7cdbf3a08 Supply filesystem and inventory observations for linked_target, linked_branch, ref_output, branch_write, checkout_note, locking, move_paths, removal and retain_checkout.
    fn worktree(
        root: &Path,
        repo: &mut Repository,
        a: &[&str],
        (action, (operands, new, reason)): (
            super::WorktreeAction,
            (Vec<&str>, Option<&str>, Option<&str>),
        ),
    ) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let common = common(root);
        use super::{CheckoutNote, WorktreeAction};
        match action {
            WorktreeAction::List => {
                let mut paths = vec![(repo.main_root.clone(), common.clone())];
                paths.extend(
                    repo.worktrees
                        .iter()
                        .map(|(path, dir)| (path.clone(), PathBuf::from(dir))),
                );
                let terminator = super::status_terminator(a.contains(&"-z"));
                for (path, dir) in paths {
                    let path = Path::new(&path);
                    // Git's inventory reads administrative records, even when
                    // the checkout's gitfile or index is absent or damaged.
                    let observed = fs::read_to_string(dir.join("HEAD"))
                        .map_err(|e| (e.kind() == io::ErrorKind::NotFound, e));
                    let Some(head) = super::optional_record(observed).map_err(|e| e.to_string())?
                    else {
                        continue;
                    };
                    let branch = head.trim().strip_prefix("ref: ");
                    let oid = super::ref_output(
                        branch,
                        head.trim(),
                        |name| resolve(repo, name),
                        str::to_owned,
                    );
                    let mut fields = vec![
                        format!("worktree {}", path.display()),
                        format!("HEAD {oid}"),
                        branch
                            .map(|name| format!("branch {name}"))
                            .unwrap_or_else(|| "detached".into()),
                    ];
                    match super::checkout_note(
                        fs::read_to_string(dir.join("locked")).ok(),
                        || !path.join(".git").exists(),
                        path == Path::new(&repo.main_root),
                    ) {
                        CheckoutNote::Locked(reason) => {
                            fields.push(format!("locked {}", reason.trim()))
                        }
                        CheckoutNote::Prunable => fields
                            .push("prunable gitdir file points to non-existent location".into()),
                        CheckoutNote::None => {}
                    }
                    for field in fields {
                        out.extend_from_slice(field.as_bytes());
                        out.push(terminator);
                    }
                    out.push(terminator);
                }
            }
            WorktreeAction::Add => {
                let (destination, revision) = super::linked_target(&operands)?;
                let path = PathBuf::from(destination);
                let oid = resolve(repo, revision);
                tree(repo, &oid)?;
                fs::create_dir_all(&path).map_err(|e| e.to_string())?;
                let path = fs::canonicalize(path).map_err(|e| e.to_string())?;
                let name = path.file_name().unwrap().to_str().unwrap();
                let dir = common.join("worktrees").join(name);
                let exists = dir.exists();
                let dir = super::checkout_location(dir, exists)?;
                fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                fs::write(path.join(".git"), format!("gitdir: {}\n", dir.display()))
                    .map_err(|e| e.to_string())?;
                fs::write(dir.join("commondir"), "../..\n").map_err(|e| e.to_string())?;
                fs::write(
                    dir.join("gitdir"),
                    format!("{}\n", path.join(".git").display()),
                )
                .map_err(|e| e.to_string())?;
                repo.worktrees
                    .insert(path.to_str().unwrap().into(), dir.to_str().unwrap().into());
                save(root, repo)?;
                let mut linked = load(root)?;
                linked.index.clear();
                linked.branch = super::linked_branch(new, a.contains(&"--detach"), revision)
                    .map(|name| format!("refs/heads/{name}"))
                    .unwrap_or_default();
                if let Some(branch) = super::branch_write(&linked.branch) {
                    linked.refs.insert(branch.to_owned(), oid.clone());
                }
                linked.head = oid.clone();
                let lock = a.contains(&"--lock");
                let (checkout_files, reason) =
                    super::worktree_add_effect(a.contains(&"--no-checkout"), lock, reason);
                if checkout_files {
                    checkout(&path, &mut linked, &oid)?;
                } else {
                    save(&path, &linked)?;
                }
                if let Some(reason) = reason {
                    fs::write(dir.join("locked"), format!("{reason}\n"))
                        .map_err(|e| e.to_string())?;
                }
            }
            WorktreeAction::Lock(lock) => {
                let path = Path::new(operands.last().ok_or("missing worktree path")?);
                let locked = metadata(path).join("locked");
                if let Some(reason) = super::lock_reason(lock, reason) {
                    fs::write(locked, format!("{reason}\n")).map_err(|e| e.to_string())?;
                } else {
                    fs::remove_file(locked).map_err(|e| e.to_string())?;
                }
            }
            WorktreeAction::Remove => {
                let path = Path::new(a.last().ok_or("missing worktree path")?);
                let dir = metadata(path);
                super::worktree_removal(dir.join("locked").is_file())?;
                fs::remove_dir_all(path).map_err(|e| e.to_string())?;
                fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
                repo.worktrees.remove(path.to_str().unwrap());
                save(root, repo)?;
            }
            WorktreeAction::Prune => {
                repo.worktrees.retain(|path, dir| {
                    super::retain_checkout(Path::new(path).join(".git").exists(), || {
                        let _ = fs::remove_dir_all(dir);
                    })
                });
                save(root, repo)?;
            }
            WorktreeAction::Repair => {
                let path = Path::new(a.last().ok_or("missing repair target")?);
                let dir = metadata(path);
                fs::write(
                    dir.join("gitdir"),
                    format!("{}\n", path.join(".git").display()),
                )
                .map_err(|e| e.to_string())?;
                repo.worktrees.retain(|_, stored| Path::new(stored) != dir);
                repo.worktrees
                    .insert(path.to_str().unwrap().into(), dir.to_str().unwrap().into());
                save(root, repo)?;
            }
            WorktreeAction::Move => {
                let (source, destination) = super::move_paths(a)?;
                let from = Path::new(source);
                let to = Path::new(destination);
                let dir = metadata(from);
                fs::rename(from, to).map_err(|e| e.to_string())?;
                fs::write(
                    dir.join("gitdir"),
                    format!("{}\n", to.join(".git").display()),
                )
                .map_err(|e| e.to_string())?;
                repo.worktrees.remove(source);
                repo.worktrees
                    .insert(destination.into(), dir.to_str().unwrap().into());
                save(root, repo)?;
            }
            WorktreeAction::Unknown => return Err(format!("unhandled fixture worktree {a:?}")),
        }
        Ok(out)
    }

    // verus-boundary f76ebc156ef13933ca5a9a8890b38ceeae9e53608f722cfedb7eef0a8b2382b8 Read filesystem entries and attributes for diff_source, normalize_text and diff_entry_changed.
    fn changed_paths(
        root: &Path,
        repo: &Repository,
        snapshot: &Tree,
        cached: bool,
    ) -> Result<String, String> {
        let paths: std::collections::BTreeSet<_> =
            snapshot.keys().chain(repo.index.keys()).cloned().collect();
        use super::DiffSource;
        let symlinks = repo.config.get("core.symlinks").map(String::as_str) != Some("false");
        let filemode = repo.config.get("core.filemode").map(String::as_str) != Some("false");
        let mut out = String::new();
        for path in paths {
            let observed;
            let actual = match super::diff_source(cached, repo.flags.get(&path).map(String::as_str))
            {
                DiffSource::Index => repo.index.get(&path),
                DiffSource::Hidden => continue,
                DiffSource::Worktree => {
                    if clean_filter_path(root, &path) {
                        continue;
                    }
                    observed = entry(root, &path, repo.width).ok().map(|(mut e, bytes)| {
                        if attribute(root, &path, "text") {
                            e.oid = hash("blob", &super::normalize_text(&bytes), repo.width);
                        }
                        e
                    });
                    observed.as_ref()
                }
            };
            if super::diff_entry_changed(
                snapshot.get(&path).map(Entry::fields),
                actual.map(Entry::fields),
                cached,
                symlinks,
                filemode,
            ) {
                out.push_str(&path);
                out.push('\n');
            }
        }
        Ok(out)
    }

    // verus-boundary 45707110f9298069cd1af294c59c9570d4beb7b14d6f19206ca6a8da91026b6d Read the native filter attribute through the fixture attribute adapter.
    fn clean_filter_path(root: &Path, path: &str) -> bool {
        attribute(root, path, "filter=hide")
    }
    // verus-boundary 0f15cbad1fe85086d0c1880a7dc98debd77ac1f82b2cbdf837bfab8300d3f3f7 Read and tokenize native attribute lines for attribute_line.
    fn attribute(root: &Path, path: &str, attribute: &str) -> bool {
        fs::read_to_string(root.join(".gitattributes"))
            .unwrap_or_default()
            .lines()
            .any(|line| {
                let fields: Vec<_> = line.split_whitespace().collect();
                super::attribute_line(&fields, path, attribute)
            })
    }
}
#[cfg(not(any(verus_keep_ghost, test)))]
pub use runtime::{dispatch, run};
#[cfg(not(any(verus_keep_ghost, test)))]
// verus-boundary 91d46f1ed80a52873dccc057bd579084176dc5dfb67e02c3db10eb3e29de58eb Delegate to the native runtime entry point that owns the process streams.
pub fn main() {
    runtime::main();
}

#[cfg(not(any(test, verus_keep_ghost)))]
pub mod profile;

#[cfg(not(any(test, verus_keep_ghost)))]
pub mod profile_failure;
