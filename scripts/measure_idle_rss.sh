#!/usr/bin/env bash
# Sample an already running resident. Never silently start a second instance.
set -eu
pid=${1:-$(pgrep -n -x rayobar)}
[[ "$pid" =~ ^[1-9][0-9]*$ ]] || exit 2
ticks() { awk '{print $14+$15}' "/proc/$pid/stat"; }
a=$(ticks)
sleep 5
b=$(ticks)
awk '/VmRSS:/{print "PID",pid,"RSS",$2,"KiB"}' pid="$pid" "/proc/$pid/status"
awk -v t="$((b-a))" -v hz="$(getconf CLK_TCK)" 'BEGIN {printf "CPU %.2f%% of one core over 5 s\n",100*t/(5*hz)}'
