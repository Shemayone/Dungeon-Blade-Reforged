# Directions from a digger

## The placement question

The 0.85 study generated 64 fresh regions on seeds 1 through 64 with the Thief background. There were 206 deeper entrances among 3,145 mounds. On 20 fields at least one of the five mouths nearest the starting position had a second stair. By going to the nearest unvisited mouth at each stop the figure was 18. The median first hit was stop eleven from the start or stop ten along the second route. Both tests used floored map distance, broke ties by mound index and assumed complete inspection. Neither models player behaviour.

A one-room tomb can be a satisfying first trip. Several in a row can also teach the wrong lesson about what is possible. Making the whole field denser would change expedition length and torch use. A conversation lets a player seek a longer trip and leaves the short trips alone.

## What kind of information

[NetHack’s rumour system](https://nethackwiki.com/wiki/Rumor) mixes true and false information. Ambiguity about a general rule can reward experimentation. A false direction on a large field could waste an entire walk. [Cogmind’s account of procedural storytelling](https://www.gridsagegames.com/blog/2016/11/weaving-narratives-procedural-worlds-part-3-methods/) uses optional encounters and information the speaker could plausibly give. Here a worker can report hollow ground or repeat a story from the crew without knowing the state of a vault.

## Chosen rule

After three distinct upper landings are remembered, a looter may ask a named regular on the first field for deeper work. The threshold is an initial playtest choice, early enough to precede either median. Count remembered crypt mouths rather than surface sightings, repeated stair uses or turns. An ordinary lodger in camp cannot give this advice.

Use the actual paired stairs in this world. Exclude known stairs and mounds barred by the Sealkeepers. Give a rough bearing and rounded distance from the speaker, with a special answer if already close. No map reveal, taxes, extra adventurers, new random rolls or permanent quest markers. The question is separate from questions about work and claims. A worker can still pay for hauling spoil and demand a share of loot under the old rules. Directions remain available on a return visit while there is something left to find.

## Checks and trial

Test the threshold, real directions, stale conversations, repeated requests, known entrances, old fields and exhausted choices. Use the existing wanderers run to ask through the numbered dialogue and return to the ordinary talk.

Compare equal numbers of near and distant stairs in fresh worlds. Count people noticing the question, acting on a lead, finding a stair and choosing to descend separately. Ask whether they would seek the same speaker every time. If the trip starts to feel obligatory, try an occasional matching surface clue before changing the stair count.

## Reproducing the sample

The [field measurements](first-fields.csv) were taken at tag `v0.85`, before entering camp. The first rank counts mouths from the initial field position. The second ranks them by a walk that always chooses the nearest remaining mouth. A rank of 1 means the first mound considered has a stair. Distances are in tiles, with no allowance for walls, water, hidden entrances, light or time. The coordinates refer to the surface mouth above each crypt.

<details>
<summary>Sampler for a temporary checkout of v0.85</summary>

Save this as `rust/dungeon_core/examples/cairn_sample.rs` in the temporary checkout. From its root run `cargo run --release --locked -q -p dungeon_core --example cairn_sample -- 64 > fields.csv`. Sort the output numerically by seed before comparing the rows. The three workers can finish in any order.

```rust
use dungeon_core::{validate, Background, World};

fn sample(seed: u64) -> String {
    let b = Background::Thief;
    let w = World::new_region_game(seed, "Survey", b.character(), Some(b), &mut |_| {});
    let start = w.player().pos;
    assert_eq!(start.level, 0);
    let shafts = validate::ways_down(&w);
    let zones: Vec<_> = shafts
        .iter()
        .map(|&(x, y)| w.levels[1].zone(x, y))
        .collect();
    let mut mounds: Vec<_> = w
        .mounds()
        .iter()
        .enumerate()
        .map(|(i, &(p, _))| {
            let zone = w.levels[1].zone(p.x, p.y);
            (i, p, zones.contains(&zone))
        })
        .collect();
    assert_eq!(mounds.iter().filter(|m| m.2).count(), shafts.len());
    // Order A: fixed distance to initial field spawn, then generator index.
    mounds.sort_by_key(|m| (m.1.distance(start), m.0));
    let rank = mounds.iter().position(|m| m.2).unwrap() + 1;
    let first = mounds[rank - 1];
    let d = first.1.distance(start);
    let mut pos = start;
    let n = mounds.len();
    // Order B: from the previous mouth, choose the closest unvisited mouth.
    // This is a geometric proxy. Neither order simulates play or reachability.
    let mut greedy = 0;
    while !mounds.is_empty() {
        let (j, _) = mounds
            .iter()
            .enumerate()
            .min_by_key(|(_, m)| (m.1.distance(pos), m.0))
            .unwrap();
        let (_, p, down) = mounds.remove(j);
        greedy += 1;
        if down {
            break;
        }
        pos = p;
    }
    format!(
        "{seed},{n},{},{rank},{greedy},{d},{},{},{},{}",
        shafts.len(),
        start.x,
        start.y,
        first.1.x,
        first.1.y
    )
}

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "64".into())
        .parse()
        .unwrap();
    println!("seed,mounds,stairs,rank_from_start,rank_nearest_next,distance_from_start,start_x,start_y,closest_deep_mouth_x,closest_deep_mouth_y");
    let mut workers = Vec::new();
    for offset in 1..=3 {
        workers.push(
            std::thread::Builder::new()
                .stack_size(12 * 1024 * 1024)
                .spawn(move || {
                    for seed in (offset..=n).step_by(3) {
                        println!("{}", sample(seed));
                    }
                })
                .unwrap(),
        );
    }
    for worker in workers {
        worker.join().unwrap();
    }
}
```

</details>
