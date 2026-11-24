#!/bin/bash

# Build release version.
cargo build --release

# Run samply for each algorithm.
samply record --save-only -o perf/bf.json.gz ./target/release/gap-3 bellman-ford
samply record --save-only -o perf/et.json.gz ./target/release/gap-3 early-termination
samply record --save-only -o perf/yen.json.gz ./target/release/gap-3 yen
samply record --save-only -o perf/random.json.gz ./target/release/gap-3 random-yen

# Cleanup function triggered on exit or Ctrl+C
cleanup() {
    trap - SIGINT SIGTERM EXIT
    echo -e "\nStopping all background jobs..."
    # Kills all processes in the current script's process group
    kill 0
}

trap cleanup SIGINT SIGTERM EXIT

# Load the visualization server for each algorithm.
samply load --no-open -P 3001 perf/bf.json.gz & 
samply load --no-open -P 3002 perf/et.json.gz & 
samply load --no-open -P 3003 perf/yen.json.gz & 
samply load --no-open -P 3004 perf/random.json.gz &

# Hold the terminal open until all background jobs finish (or Ctrl+C is pressed)
wait
