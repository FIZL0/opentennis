#!/bin/bash
# R21: one timed host+join over the real relay/DHT. usage: r21_join_run.sh <outdir> <n> [relayonly] [code|id]
# Host: `hst net host --bots`, guest: `hst net join <short code>`; event lines carry seconds since each command was sent.
out=$1; n=$2; mode=${3:-}; how=${4:-code}; HST=${HST:-target/release/hst}
mkdir -p "$out"; h=$out/host$n.txt; g=$out/join$n.txt
[ "$mode" = relayonly ] && export HST_RELAY_ONLY=1
t0=$(date +%s.%N)
timeout 90 $HST net host --bots > "$h" 2>&1 &
hp=$!
for i in $(seq 1 600); do grep -q "Joinable" "$h" && break; sleep 0.1; done
code=$(grep -o 'Short("[A-Z0-9]*")' "$h" | head -1 | grep -o '"[A-Z0-9]*"' | tr -d '"')
[ "$how" = id ] && code=$(grep -o 'Code("[^"]*")' "$h" | head -1 | cut -d'"' -f2)
echo "host: joinable after $(awk "BEGIN{print $(date +%s.%N) - $t0}") s (script clock): ${code:0:12}"
timeout 60 $HST net join "$code" > "$g" 2>&1
kill $hp 2>/dev/null; wait $hp 2>/dev/null
