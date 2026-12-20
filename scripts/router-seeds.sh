#!/bin/sh
# Train the router once per seed and print each one's development scores and their mean
# (improve-router-values). One training run is one draw: a catalog change moves single
# sentences around by chance, so compare changes on the mean of several seeds, not on one run.
# Usage: sh scripts/router-seeds.sh [seed …]   (default: 1 2 42; about 75 s per seed)
# The models go to data/models/router-seeds/ and never replace data/models/router.
set -eu
seeds=${*:-1 2 42}
out=data/models/router-seeds
mkdir -p "$out"
for seed in $seeds; do
    cargo run --release -q -p intent -- train-router --seed "$seed" --out "$out/seed-$seed" > /dev/null
    # The four numbers that matter: intent and command accuracy, how many out-of-scope requests
    # are refused (unknown recall), and how many requests the router answers itself (≥ 0.7, as
    # in cyore) and how often those answers are right.
    cargo run --release -q -p intent -- eval-router --model "$out/seed-$seed" | awk -v seed="$seed" '
        /intent accuracy/  { intent = $3 }
        /command accuracy/ { command = $3 }
        /unknown precision/ { recall = $5 }
        /≥ 0.7/            { answered = $3; right = $5 }
        END { printf "seed %-4s intent %s  command %s  unknown recall %s  answers %s, right %s\n",
              seed, intent, command, recall, answered, right }'
done | tee "$out/scores.txt"
# Fields: seed N intent A command B unknown recall C answers D, right E (A = $4 … E = $13).
awk '{ split("4 6 9 11 13", at, " "); for (k in at) { v = $at[k]; gsub(/[%,]/, "", v); sum[at[k]] += v } n++ }
     END { printf "mean      intent %.1f%%  command %.1f%%  unknown recall %.1f%%  answers %.1f%%, right %.1f%%\n",
           sum[4]/n, sum[6]/n, sum[9]/n, sum[11]/n, sum[13]/n }' "$out/scores.txt"
