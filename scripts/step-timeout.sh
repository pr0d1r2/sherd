#!/usr/bin/env bash
# The `shell` of every hk step (`hk.pkl`, `.:V129`): `scripts/step-timeout.sh <step> -c <body>`.
#
# hk has no per-step timeout, so a hung process blocks the gate for ever
# (`.:B43`: 48 minutes in `sherd sync --check`, stuck in `_dyld_start`). This
# runs the step body under coreutils `timeout`, in the same `sh -o errexit -c`
# hk would have used, and turns a kill into a red step that names itself.
# SIGKILL at the deadline, to the whole process group: on TERM only the outer
# `sh` may exit, `timeout` returns, and a TERM-ignoring child lives on holding
# hk's output pipe, so the gate hangs anyway (`--kill-after` dies with the
# `sh`). The group kill takes `timeout` too: 137, folded into 124 below.
#
# HK_STEP_TIMEOUT (seconds, default 3600) exists for the test, not for a human
# to raise: 60 minutes is far above the slowest healthy step.
set -u

step=${1:?usage: step-timeout.sh <step> <sh args...>}
shift
limit=${HK_STEP_TIMEOUT:-3600}

start=$(date +%s)
timeout --signal=KILL "$limit" sh -o errexit "$@"
rc=$?
# A body may exit 124 or 137 itself; only a run that reached the deadline is a kill.
if { [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; } && [ $(($(date +%s) - start)) -ge "$limit" ]; then
  if [ $((limit % 60)) -eq 0 ]; then span="$((limit / 60))m"; else span="${limit}s"; fi
  echo "hk: $step exceeded $span, killed (hung process?)" >&2
  exit 124
fi
exit "$rc"
