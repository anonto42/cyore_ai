#!/bin/sh
# Probe the agent for weaknesses (a repeatable weakness finder).
#
# Feeds each request in a cases file to `cyore --dry-run` (one request per run, a fresh config)
# and flags the ones that look weak: low router confidence (the model would be asked), an
# "I don't know" / "not sure" reply, a missing-slot error, or a refusal. It writes nothing and
# runs no command (--dry-run), so it is safe to run anywhere.
#
# Usage:
#   sh scripts/probe.sh [cases-file] [cyore-binary]
# Defaults: scripts/probe-cases.txt, and the first cyore it finds
# (target/dist/cyore, then target/release/cyore).
#
# A case line is just a request. Blank lines and lines starting with # are ignored. A line may
# carry an expectation after " => " in one of two forms, checked when present:
#   <request> => cmd: <substring>    the proposed Shell(...) command must contain <substring>
#   <request> => intent: <name>      the chosen intent must be <name>
# Lines with no expectation are still run and flagged by the weakness rules above.
set -eu

cases=${1:-scripts/probe-cases.txt}
bin=${2:-}
if [ -z "$bin" ]; then
    for c in target/dist/cyore target/release/cyore; do
        [ -x "$c" ] && bin=$c && break
    done
fi
if [ -z "$bin" ] || [ ! -x "$bin" ]; then
    echo "no cyore binary (build with: make release); tried target/dist, target/release" >&2
    exit 2
fi
[ -f "$cases" ] || { echo "no cases file: $cases" >&2; exit 2; }

# Confidence below this means the router defers to the language model (cyore's default --threshold).
THRESHOLD=0.70

total=0 weak=0 failed=0 ok=0
weak_lines="" fail_lines=""

while IFS= read -r line; do
    case $line in ''|\#*) continue ;; esac
    req=$line expect=""
    case $line in *" => "*) req=${line%% => *}; expect=${line#* => } ;; esac
    total=$((total + 1))

    out=$("$bin" --dry-run "$req" 2>/dev/null || true)
    # First decision line: "● Shell(cmd)" or "● <message>". Second: "... · intent, confidence X".
    first=$(printf '%s\n' "$out" | grep -m1 '^● ' | sed 's/^● //')
    meta=$(printf '%s\n' "$out" | grep -m1 'confidence ' || true)
    conf=$(printf '%s\n' "$meta" | sed -n 's/.*confidence \([0-9.]*\).*/\1/p')
    intent=$(printf '%s\n' "$meta" | sed -n 's/.* · \([a-z_]*\),.*/\1/p')
    cmd=$(printf '%s\n' "$first" | sed -n 's/^Shell(\(.*\))$/\1/p')

    status=OK note=""
    # Weakness rules (no hand-labeled expectation needed).
    case $first in
        *"I don't know"*|*"not sure"*|*"can't do that"*|*"missing a value"*|*"rephrase"*|*"don't have"*)
            status=WEAK; note="reply: $first" ;;
    esac
    if [ "$status" = OK ] && [ -n "$conf" ]; then
        # Shell float compare via awk.
        if awk "BEGIN{exit !($conf < $THRESHOLD)}"; then
            status=WEAK; note="low confidence $conf ($intent)"
        fi
    fi
    # Optional expectation.
    if [ -n "$expect" ]; then
        case $expect in
            cmd:*)  want=${expect#cmd:}; want=${want# }
                    case $cmd in *"$want"*) : ;; *) status=FAIL; note="want cmd ~ '$want', got '${cmd:-<none>}' ($first)";; esac ;;
            intent:*) want=${expect#intent:}; want=${want# }
                    [ "$intent" = "$want" ] || { status=FAIL; note="want intent '$want', got '${intent:-<none>}'"; } ;;
        esac
    fi

    case $status in
        OK)   ok=$((ok + 1)) ;;
        WEAK) weak=$((weak + 1)); weak_lines="$weak_lines
  [$conf] $req  ->  $note" ;;
        FAIL) failed=$((failed + 1)); fail_lines="$fail_lines
  $req  ->  $note" ;;
    esac
done < "$cases"

echo "=== FAIL (expectation not met) ==="; [ -n "$fail_lines" ] && printf '%s\n' "$fail_lines" || echo "  (none)"
echo
echo "=== WEAK (unsure / declined / low confidence) ==="; [ -n "$weak_lines" ] && printf '%s\n' "$weak_lines" || echo "  (none)"
echo
echo "=== summary: $total cases, $ok ok, $weak weak, $failed failed (threshold $THRESHOLD) ==="
[ "$failed" -eq 0 ]
