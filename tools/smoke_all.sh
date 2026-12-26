#!/usr/bin/env bash
# Runs every scripted scenario of godot/tests/smoke.gd and stops at the
# first one that fails.
#
#   tools/smoke_all.sh            every scenario, in two halves
#   tools/smoke_all.sh a          the first half (about ten minutes)
#   tools/smoke_all.sh b          the second half
#   tools/smoke_all.sh maze lord  only the scenarios named
#
# Build the library first (`cargo build` in rust/) and import the art
# once (`godot --headless --import` in godot/). Set GODOT to the Godot
# 4.8 binary if it is not on the path as `godot`, and OUT for where the
# screenshots, saves and logs go (default /tmp/smoke). On a machine
# without a display the script starts Godot under `xvfb-run`.
#
# A scenario passes when Godot exits with code 0 and the script says that
# it finished. The windows may open under a pointer in use: the runs take
# no notice of the real mouse and keys. Its screenshots are in
# $OUT/<scenario>/ and its log in $OUT/<scenario>.log. `continue` is run
# twice, after `save` and after `camp`, each time in the folder of the
# scenario it continues.

set -u
cd "$(dirname "$0")/../godot" || exit 2
GODOT=${GODOT:-godot}
OUT=${OUT:-/tmp/smoke}
LIMIT=${LIMIT:-400}
RUNNER=()
if [ -z "${DISPLAY:-}" ] && command -v xvfb-run >/dev/null; then
  RUNNER=(xvfb-run -a -s "-screen 0 1920x1080x24")
fi

# name, scenario, folder, seed
FIRST=(
  "expedition expedition expedition 7"
  "combat combat combat 7"
  "magic magic magic 7"
  "new_dead new_dead new_dead 7"
  "schools schools schools 7"
  "rituals rituals rituals 7"
  "quiet quiet quiet 7"
  "death death death 7"
  "tools tools tools 7"
  "rope rope rope 7"
  "loot loot loot 7"
  "pack pack pack 7"
  "context context context 7"
  "status status status 7"
  "potions potions potions 7"
  "craft craft craft 7"
  "oddments oddments oddments 7"
  "artifacts artifacts artifacts 7"
  "traps traps traps 8"
  "rites rites rites 7"
  "brew brew brew 7"
  "lore lore lore 7"
  "snares snares snares 7"
  "heir heir heir 7"
  "threads threads threads 7"
  "save save save 7"
  "continue-save continue save 7"
  "camp camp camp 7"
  "continue-camp continue camp 7"
  "music music music 7"
  "opening opening opening 7"
)
SECOND=(
  "field field field 7"
  "lies lies lies 7"
  "shovel shovel shovel 7"
  "remains remains remains 1"
  "discoveries discoveries discoveries 7"
  "roused roused roused 7"
  "pieces pieces pieces 7"
  "flint flint flint 7"
  "maze maze maze 7"
  "map map map 8"
  "roster roster roster 7"
  "dread dread dread 7"
  "haunt haunt haunt 7"
  "voices voices voices 7"
  "gang gang gang 8"
  "restock restock restock 7"
  "bands bands bands 7"
  "hired hired hired 7"
  "deep deep deep 8"
  "lord lord lord 7"
  "chambers chambers chambers 41"
  "hand hand hand 7"
  "puzzles puzzles puzzles 7"
  "region region region 7"
  "country country country 7"
  "ground ground ground 7"
  "wayside wayside wayside 7"
  "landmarks landmarks landmarks 7"
  "delves delves delves 7"
  "sunk sunk sunk 7"
  "surroundings surroundings surroundings 7"
  "wildlife wildlife wildlife 7"
  "spots spots spots 7"
  "homes homes homes 7"
  "dog dog dog 7"
  "horses horses horses 7"
  "sky sky sky 7"
  "airs airs airs 7"
  "prowlers prowlers prowlers 7"
  "bushcraft bushcraft bushcraft 7"
  "village village village 7"
  "jobs jobs jobs 7"
  "odrun odrun odrun 7"
  "rumours rumours rumours 7"
  "unique unique unique 6"
  "unique_deep unique_deep unique_deep 4"
  "codex codex codex 7"
  "provisions provisions provisions 7"
  "road road road 7"
  "dead dead dead 7"
  "gear gear gear 7"
  "later later later 7"
  "hud hud hud 7"
  "display display display 7"
  "options options options 7"
  "hints hints hints 7"
  "tutorial tutorial tutorial 7"
  "night night night 7"
  "summons summons summons 7"
  "trainer trainer trainer 7"
  "leads leads leads 7"
  "cup cup cup 7"
  "blade blade blade 7"
  "below below below 7"
  "camp_life camp_life camp_life 7"
  "stand stand stand 7"
  "wanderers wanderers wanderers 7"
  "clothes clothes clothes 7"
  "gate gate gate 7"
  "riddles riddles riddles 7"
  "story story story 7"
  "dialogue dialogue dialogue 7"
  "speakers speakers speakers 7"
  "burglar burglar burglar 7"
  "shares shares shares 7"
  "silver silver silver 7"
  "kept kept kept 7"
  "depths depths depths 7"
  "ways ways ways 7"
  "steal steal steal 7"
  "end end end 7"
  "endings endings endings 7"
  "after after after 7"
  "settlement settlement settlement 7"
  "market market market 7"
)

# Every scenario smoke.gd knows must be on one of the lists above.
known=$(grep -o 'scenario == "[a-z_]*"' tests/smoke.gd | sed 's/.*"\(.*\)"/\1/' | sort -u)
listed=$(printf '%s\n' "${FIRST[@]}" "${SECOND[@]}" | awk '{print $2}' | sort -u)
missing=$(comm -23 <(echo "$known") <(echo "$listed"))
if [ -n "$missing" ]; then
  echo "smoke.gd has scenarios this script does not run: $missing"
  exit 2
fi
# And the other way: a name smoke.gd does not know plays the expedition
# and passes, which proves nothing about what it was meant to show.
unknown=$(comm -13 <(echo "$known") <(echo "$listed") | grep -vx expedition)
if [ -n "$unknown" ]; then
  echo "smoke.gd knows no scenario called: $unknown"
  exit 2
fi

case "${1:-all}" in
  a) RUNS=("${FIRST[@]}") ;;
  b) RUNS=("${SECOND[@]}") ;;
  all) RUNS=("${FIRST[@]}" "${SECOND[@]}") ;;
  *)
    RUNS=()
    for want in "$@"; do
      found=""
      for run in "${FIRST[@]}" "${SECOND[@]}"; do
        set -- $run
        if [ "$1" = "$want" ] || [ "$2" = "$want" ]; then
          RUNS+=("$run")
          found=1
        fi
      done
      [ -n "$found" ] || { echo "no scenario called $want"; exit 2; }
    done
    ;;
esac

mkdir -p "$OUT/user"
# The scenarios reset the options. Godot keeps those in the user's own
# data folder, so give it one here and leave the player's alone.
if command -v cygpath >/dev/null; then
  export APPDATA=$(cygpath -aw "$OUT/user")
else
  export XDG_DATA_HOME=$(cd "$OUT/user" && pwd)
fi
started=$(date +%s)
for run in "${RUNS[@]}"; do
  set -- $run
  name=$1 scenario=$2 dir=$OUT/$3 seed=$4
  # A scenario begins from nothing; `continue` takes up what it follows.
  if [ "$scenario" != continue ]; then
    rm -rf "$dir"
  fi
  mkdir -p "$dir/save"
  t0=$(date +%s)
  timeout "$LIMIT" "${RUNNER[@]}" "$GODOT" --path . --rendering-driver opengl3 \
    res://tests/smoke.tscn -- "$dir" --seed="$seed" --scenario="$scenario" \
    --save="$dir/save" >"$OUT/$name.log" 2>&1
  code=$?
  # Exit 0 alone is no proof: the game quits with it from its own menu.
  if [ "$code" = 0 ] && ! grep -q "^script finished" "$OUT/$name.log"; then
    code=unfinished
  fi
  printf '%-16s exit %-3s %4ss\n' "$name" "$code" $(($(date +%s) - t0))
  if [ "$code" != 0 ]; then
    echo "--- the end of $OUT/$name.log:"
    grep -v "^ALSA\|audio driver" "$OUT/$name.log" | tail -20
    exit 1
  fi
done
echo "all ${#RUNS[@]} passed in $(($(date +%s) - started))s"
