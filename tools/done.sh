#!/usr/bin/env bash
# Wrap a task up in one call (no subagent): tools/done.sh <ID> "<commit message>" [--blocked "<why + what unblocks>" | --spec] [-- <paths>]
# Runs tools/audit.sh (no retail addresses), tools/patches.py (third_party/ documented) and the tests: in a worktree only
# the crates its diff against main touches (tools/check.sh -p <crate>; none touched: no tests; the runner's merge gate
# runs everything), in the main checkout, where no merge gate follows, all of tools/gate.sh (tests, clippy, web build).
# Passing: ticks <ID> (moves it to plan/DONE.md, its research/<id>_* probes into its journal) or, with --blocked, marks it [~]; then commits
# everything (in a worktree) or only plan/ + <paths> (main checkout, where other sessions' edits sit). Failing: nothing is ticked or committed.
# --spec (clean-room ports, PLAN.md): the session wrote or questioned the task's SPEC.md; audit, commit as "<ID> spec: …"
# without ticking, so the task stays open for its next phase (the runner may start it again the same night).
cd "$(dirname "$(realpath "$0")")/.." || exit 1
paths=(); for ((i = 1; i <= $#; i++)); do [ "${!i}" = -- ] && { paths=("${@:i+1}"); set -- "${@:1:i-1}"; break; }; done
[ $# = 2 ] || { [ $# = 4 ] && [ "$3" = --blocked ]; } || { [ $# = 3 ] && [ "$3" = --spec ]; } || { sed -n 2,9p "$0"; exit 2; }
# T42: in a runner slot (AGENT_RUNNER_SLOT), a committed wrap-up leaves the slot's done mark, as agent-runner's own
# `done` does (its config.finished_mark, under the main checkout's notes dir): without it the runner's stop waiter keeps
# the finished session open for hours. Asked of agent-runner's own Python, so the path follows its settings.
finished_mark() {
  [ -n "$AGENT_RUNNER_SLOT" ] || return 0
  local py; py=$(sed -n '1s/^#! *//p' "$(command -v agent-runner)")
  "${py:-python3}" -c 'from agent_runner.config import finished_mark as f
m = f()
m and m.touch()
print("done mark:", m)' || echo "done.sh: could not leave the slot's done mark (run: agent-runner finish \"<summary>\")" >&2
}
main=; [ "$(git rev-parse --git-dir)" = "$(git rev-parse --git-common-dir)" ] && main=1
# T11: a worktree's own context/ recordings go into the main checkout's context/ too (new files only), so they
# outlive the worktree; a failed copy is reported, not fatal
[ "$main" ] || tools/context_sync.py -q || true
[ "$main" ] && [ ${#paths[@]} = 0 ] && { echo "main checkout: name the paths you changed: tools/done.sh <ID> \"<msg>\" -- <paths> (git add -A would commit other sessions' edits)"; exit 2; }
if [ "$3" = --spec ]; then
  tools/audit.sh || exit 1
  if [ "$main" ]; then git add -- "${paths[@]}" && git commit -qm "$1 spec: $2" -- "${paths[@]}"
  else git add -A && git commit -qm "$1 spec: $2"; fi && rm -f .cleanroom && git log -1 --oneline && finished_mark
  exit
fi
# T31a: the main checkout, where no merge gate follows, runs the whole gate (tests, CI's clippy, browser build).
# T31b: a worktree tests only the crates its diff against main touches (committed, uncommitted and new files under
# crates/<crate>/); none: no tests. The runner's merge gate (tools/gate.sh) catches the rest.
if [ "$main" ]; then tools/audit.sh && tools/patches.py && tools/gate.sh || exit 1
else
  tools/audit.sh && tools/patches.py || exit 1
  crates=$( { git diff --name-only "$(git merge-base main HEAD)"; git ls-files --others --exclude-standard; } |
    sed -n 's#^crates/\([^/]*\)/.*#\1#p' | sort -u | while read -r c; do [ -f "crates/$c/Cargo.toml" ] && echo "$c"; done)
  if [ -z "$crates" ]; then echo "tests: no crate touched (the merge gate runs them all)"
  else echo "tests:" $crates; tools/check.sh $(printf -- '-p %s ' $crates) || exit 1; fi
fi
export AGENT_RUNNER_NOCOMMIT=1  # the tick goes into the commit below
if [ $# = 4 ]; then agent-runner plan block "$1" "$4"; else agent-runner plan tick "$1"; fi || exit 1
# T6: a done task's probes (research/<id>_*.py) move into its journal's scripts/ (the main checkout commits only <paths>)
[ $# = 2 ] && [ -z "$main" ] && { tools/probes.py "$1" || exit 1; }
# R10: a ticked task's own journal ends -FINAL: its newest state file, if -READY/-PART, is renamed (AGENT.md, Research)
if [ $# = 2 ]; then
  while read -r d; do
    f=$(ls "$d" | grep -E -- '-(FINAL|PART|READY)\.md$' | sort -V | tail -1)
    [[ $f =~ -(READY|PART)\.md$ ]] && git mv "$d/$f" "$d/${f%-*}-FINAL.md" && echo "journal: $d/${f%-*}-FINAL.md"
    paths+=("$d")
  done < <(find research/journal -mindepth 1 -maxdepth 1 -type d -regextype posix-extended -iregex ".*/[0-9]{4}-[0-9]{2}-[0-9]{2}-$1(-.*)?")
fi
# A ticked task's browser profiles and cargo target dirs under context/<id>*/ go: the next run re-makes them, and
# no task has reused another's (they once filled context/ with 120 GB); its recordings and dumps stay
if [ $# = 2 ]; then
  id=${1,,}
  for d in context/*/ "$(git rev-parse --path-format=absolute --git-common-dir)"/../context/*/; do
    n=$(basename "$d"); n=${n,,}; [[ $n == "$id" || $n == "$id"[-_]* ]] || continue
    find "$d" -type d -name profile -prune -print 2>/dev/null
    find "$d" \( -name 'Local State' -o -name prefs.js -o -name CACHEDIR.TAG \) -printf '%h\n' 2>/dev/null
  done | sort -u | while read -r p; do rm -rf -- "$p"; done
fi
if [ "$main" ]; then git add -- "${paths[@]}" && git commit -qm "$2" -- plan/TODO.md plan/DONE.md "${paths[@]}"
else git add -A && git commit -qm "$2"; fi && rm -f .cleanroom && git log -1 --oneline && finished_mark
