#!/usr/bin/env bash
# The one check: fmt, clippy, tests, dependency licences, Python syntax, release notes, README numbers.
# Full log: /tmp/glidepane-check.log; the screen shows a summary.
set -uo pipefail
cd "$(dirname "$0")/.."
LOG=/tmp/glidepane-check.log
: > "$LOG"
fail=0
run() {
  local name=$1; shift
  if "$@" >>"$LOG" 2>&1; then echo "ok   $name"; else echo "FAIL $name"; fail=1; fi
}
run fmt      cargo fmt --all -- --check
run clippy   cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
run test     cargo test --workspace --locked
run licences python3 scripts/licences.py
run python   python3 -m py_compile scripts/licences.py scripts/release_notes.py scripts/readme_numbers.py scripts/doc_commands.py scripts/grammar_check.py examples/board/sysmon.py bench/bench.py spikes/render-spike/measure.py spikes/render-spike/dashboard_measure.py scripts/gate_phase0.py scripts/count_gp_lines.py
run readme   python3 scripts/readme_numbers.py
run docs     python3 scripts/doc_commands.py --run target/debug/glidepane
run grammar  python3 scripts/grammar_check.py target/debug/examples/gp_check
run notes    python3 scripts/release_notes.py "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
run shell    bash -c 'bash -n scripts/make_deb.sh && bash -n scripts/cargo_install_test.sh && sh -n scripts/install_test.sh'
if [ $fail -ne 0 ]; then
  echo "--- failures (from $LOG) ---"
  grep -E "^(error|warning)|FAILED|panicked|not permissive|^Diff in" "$LOG" | head -40
  exit 1
fi
grep -E "^test result:" "$LOG" | awk '{p+=$4; f+=$6} END {print "tests: " p " passed, " f " failed"}'
grep "^licences:" "$LOG"
