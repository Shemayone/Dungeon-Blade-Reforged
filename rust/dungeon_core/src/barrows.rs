//! The floor plans of great barrows. Whoever raised a hill over a lord
//! laid it out first: a passage between paired cells to a chamber at its
//! head, a cross, a walk about a closed tomb, a court. Each plan is drawn
//! to a measure of its own, with its foot under the mound's mouth, as a
//! great work of the kind the maze has ([`crate::works`]).
//!
//! The first room is always the entry hall with the stair in it. A plan
//! has four to seven chambers, as the size of the mound promises, and a
//! few blind ways where more may be hung: a stair to the maze, a tomb
//! made by hand.

use crate::data::pick;
use crate::rng::Rng;
use crate::stamp::{Role, DIR4};
use crate::works::{Draft, Shape, Style, Work};

/// How a great barrow is laid out inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PlanKind {
    /// A passage with cells in pairs, and a round chamber at its head.
    PassageGrave,
    /// Three chambers about a vaulted crossing.
    Cross,
    /// A closed tomb in a walk that goes all the way round it.
    Ring,
    /// One long hall parted into stalls by standing slabs.
    Stalls,
    /// A court with chambers on three sides.
    Court,
    /// A row of cells all alike along a front passage.
    Row,
    /// Two long halls side by side, joined at the head.
    Twin,
    /// A passage that winds once about the tomb before it goes in.
    Coil,
}

impl PlanKind {
    pub const ALL: [PlanKind; 8] = [
        PlanKind::PassageGrave,
        PlanKind::Cross,
        PlanKind::Ring,
        PlanKind::Stalls,
        PlanKind::Court,
        PlanKind::Row,
        PlanKind::Twin,
        PlanKind::Coil,
    ];
}

/// Room about a plan while it is drawn: it is cropped at the end.
const ROOMY: i32 = 48;

/// Draws one plan. `lord` keeps the chamber at its head for the lord of
/// the barrow; otherwise it is the best tomb of the hill.
pub(crate) fn draw(rng: &mut Rng, kind: PlanKind, lord: bool, style: &Style) -> Work {
    let mut d = Draft::new(ROOMY, ROOMY);
    let head = if lord {
        Role::Lair
    } else {
        pick(rng, &[(Role::Tomb, 75), (Role::Vault, 25)])
    };
    let at = match kind {
        PlanKind::PassageGrave => passage_grave(rng, &mut d, head),
        PlanKind::Cross => cross(rng, &mut d, head),
        PlanKind::Ring => ring(rng, &mut d, head),
        PlanKind::Stalls => stalls(rng, &mut d, head),
        PlanKind::Court => court(rng, &mut d, head),
        PlanKind::Row => row(rng, &mut d, head),
        PlanKind::Twin => twin(rng, &mut d, head),
        PlanKind::Coil => coil(rng, &mut d, head),
    };
    d.wall();
    ways_out(rng, &mut d, 4);
    // The entry stays bare but for a thing or two, so that whoever comes
    // down the stair has room to stand.
    for (x, y) in [(-2, 0), (2, 0)] {
        if rng.percent(50) {
            d.stand(at.0 + x, at.1 + y, if rng.percent(60) { 'd' } else { 'T' });
        }
    }
    if rng.percent(60) {
        d.lay(rng, 0, 'g', |d, x, y| d.walled(x, y));
    }
    for room in 1..d.rooms.len() {
        if d.rooms[room].0 == Role::Lair {
            seat(rng, &mut d, room);
        } else {
            d.furnish(rng, room, style);
        }
    }
    d.finish()
}

/// The lord's chamber: a seat against the wall, the grave beside it, and
/// posts for the guard.
fn seat(rng: &mut Rng, d: &mut Draft, room: usize) {
    // As far from the way in as the chamber goes, whichever wall that is
    // in, so that the lord sees who comes and the door can fall behind them.
    let (x, y, w, h) = d.rooms[room].1;
    let ways: Vec<(i32, i32)> = (y..y + h)
        .flat_map(|ty| (x..x + w).map(move |tx| (tx, ty)))
        .filter(|(tx, ty)| *tx == x || *ty == y || *tx == x + w - 1 || *ty == y + h - 1)
        .filter(|&(tx, ty)| !matches!(d.at(tx, ty), '#' | 'N' | 'F' | ' '))
        .collect();
    let far = move |d: &Draft, x: i32, y: i32| {
        let off = |&(wx, wy): &(i32, i32)| (x - wx).abs().max((y - wy).abs());
        ways.iter().map(off).min().unwrap_or(0) * 4 + d.walled(x, y)
    };
    d.lay(rng, room, 'S', &far);
    d.lay(rng, room, 'H', &far);
    d.lay(rng, room, '@', &far);
    for ch in ['*', '*', 'U'] {
        d.lay(rng, room, ch, |d, x, y| d.walled(x, y));
    }
    for ch in ['m', 'm', 'm', 'm', '^'] {
        d.lay(rng, room, ch, |d, x, y| -d.walled(x, y));
    }
}

/// Leaves up to `count` ways out in bare outer wall, no two in one room
/// while another will do.
fn ways_out(rng: &mut Rng, d: &mut Draft, count: usize) {
    let mut spots: Vec<(usize, (i32, i32))> = Vec::new();
    for room in 0..d.rooms.len() {
        for (x, y) in d.floor(room) {
            for (dx, dy) in DIR4 {
                let at = |k: i32, j: i32| d.at(x + dx * k + dy * j, y + dy * k + dx * j);
                // Bare wall to either side, and nothing drawn beyond.
                let bare = (-1..=1).all(|j| at(1, j) == '#') && (2..9).all(|k| at(k, 0) == ' ');
                let clear = [-1, 0, 1].iter().all(|j| !matches!(at(0, *j), '<'));
                if bare && clear {
                    spots.push((room, (x + dx, y + dy)));
                }
            }
        }
    }
    let mut used: Vec<usize> = Vec::new();
    for _ in 0..count {
        let fresh: Vec<(usize, (i32, i32))> = spots
            .iter()
            .copied()
            .filter(|(room, _)| !used.contains(room))
            .collect();
        let from = if fresh.is_empty() { &spots } else { &fresh };
        if from.is_empty() {
            return;
        }
        let (room, (x, y)) = from[rng.below_incl(from.len() as u32 - 1) as usize];
        d.put(x, y, 'e');
        used.push(room);
        spots.retain(|(_, (sx, sy))| (sx - x).abs() + (sy - y).abs() > 3);
    }
}

fn either(rng: &mut Rng, a: i32, b: i32) -> i32 {
    if rng.percent(50) {
        a
    } else {
        b
    }
}

/// What shuts a cell of a barrow.
fn cell_door(rng: &mut Rng) -> char {
    pick(rng, &[('+', 60), ('\'', 26), ('X', 9), ('?', 5)])
}

/// What shuts the chamber the hill was raised for. Nothing does where its
/// lord sits: there the slab over the threshold waits for whoever goes in.
fn head_door(rng: &mut Rng, head: Role) -> char {
    if head == Role::Lair {
        return '\'';
    }
    pick(rng, &[('+', 64), ('X', 26), ('\'', 10)])
}

fn small(rng: &mut Rng) -> Role {
    pick(
        rng,
        &[(Role::Tomb, 45), (Role::Cell, 35), (Role::Chamber, 20)],
    )
}

/// The entry hall, its foot on the row `bottom`, with the stair in the
/// middle of it. Comes back with the stair and the row of its upper wall.
fn entry(rng: &mut Rng, d: &mut Draft, mid: i32, bottom: i32) -> ((i32, i32), i32) {
    let (half, tall) = (rng.range(2, 3), rng.range(3, 4));
    let shape = if rng.percent(40) {
        Shape::Cut(1)
    } else {
        Shape::Square
    };
    let y = bottom - tall + 1;
    d.room(Role::Entry, (mid - half, y, half * 2 + 1, tall), shape);
    let stair = (mid, bottom - 1);
    d.put(stair.0, stair.1, '<');
    (stair, y - 1)
}

const MID: i32 = ROOMY / 2;
const FOOT: i32 = ROOMY - 4;

fn passage_grave(rng: &mut Rng, d: &mut Draft, head: Role) -> (i32, i32) {
    let (stair, top) = entry(rng, d, MID, FOOT);
    let pairs = 2;
    let (cw, ch) = (rng.range(3, 5), rng.range(3, 4));
    let gap = rng.range(1, 2);
    let length = pairs * (ch + gap) + gap;
    d.fill((MID, top - length, 1, length + 1), '.');
    d.put(MID, top, '\'');
    for k in 0..pairs {
        let y = top - gap - (k + 1) * ch - k * gap;
        let role = small(rng);
        for side in [-1, 1] {
            let x = if side < 0 { MID - 1 - cw } else { MID + 2 };
            d.room(role, (x, y, cw, ch), Shape::Square);
            d.put(MID + side, y + ch / 2, cell_door(rng));
        }
    }
    let (w, shape) = match rng.range(0, 2) {
        0 => (7, Shape::Round),
        1 => (9, Shape::Cut(2)),
        _ => (7, Shape::Cut(2)),
    };
    let door = top - length - 1;
    d.room(head, (MID - w / 2, door - w, w, w), shape);
    d.put(MID, door, head_door(rng, head));
    stair
}

fn cross(rng: &mut Rng, d: &mut Draft, head: Role) -> (i32, i32) {
    let (stair, top) = entry(rng, d, MID, FOOT);
    let length = rng.range(1, 4);
    d.fill((MID, top - length, 1, length + 1), '.');
    d.put(MID, top, '\'');
    let w = either(rng, 5, 7);
    let shape = if rng.percent(50) {
        Shape::Round
    } else {
        Shape::Cut(if w == 7 { 2 } else { 1 })
    };
    let y = top - length - w;
    d.room(Role::Hall, (MID - w / 2, y, w, w), shape);
    let across = y + w / 2;
    let (aw, ah) = (rng.range(4, 6), either(rng, 3, 5));
    let role = small(rng);
    for side in [-1, 1] {
        let x = if side < 0 {
            MID - w / 2 - 1 - aw
        } else {
            MID + w / 2 + 2
        };
        d.room(role, (x, across - ah / 2, aw, ah), Shape::Square);
        d.put(MID + side * (w / 2 + 1), across, cell_door(rng));
    }
    let (hw, hh) = (either(rng, 5, 7), rng.range(5, 7));
    let shape = if rng.percent(40) {
        Shape::Cut(1)
    } else {
        Shape::Square
    };
    d.room(head, (MID - hw / 2, y - 1 - hh, hw, hh), shape);
    d.put(MID, y - 1, head_door(rng, head));
    stair
}

fn ring(rng: &mut Rng, d: &mut Draft, head: Role) -> (i32, i32) {
    let (stair, top) = entry(rng, d, MID, FOOT);
    d.put(MID, top, '\'');
    let (hw, hh) = (either(rng, 5, 7), either(rng, 5, 7));
    let wide = rng.range(1, 2);
    let (w, h) = (hw + 2 + wide * 2, hh + 2 + wide * 2);
    let (x, y) = (MID - w / 2, top - h);
    // A narrow walk keeps its corners, or it would not hang together.
    let shape = if wide > 1 && rng.percent(60) {
        Shape::Cut(wide - 1)
    } else {
        Shape::Square
    };
    d.room(Role::Passage, (x, y, w, h), shape);
    // The tomb stands shut in the middle, its door on any side but the
    // near one.
    d.fill((x + wide, y + wide, hw + 2, hh + 2), '#');
    d.room(head, (x + wide + 1, y + wide + 1, hw, hh), Shape::Square);
    let door = head_door(rng, head);
    match rng.range(0, 2) {
        0 => d.put(MID, y + wide, door),
        1 => d.put(x + wide, y + h / 2, door),
        _ => d.put(x + w - wide - 1, y + h / 2, door),
    }
    // Cells off the walk: one behind, and a pair at the sides.
    let role = small(rng);
    let (cw, ch) = (rng.range(3, 5), rng.range(3, 4));
    let across = y + h / 2 + rng.range(-1, 1);
    for side in [-1, 1] {
        let cx = if side < 0 { x - 1 - cw } else { x + w + 1 };
        d.room(role, (cx, across - ch / 2, cw, ch), Shape::Square);
        let wall = if side < 0 { x - 1 } else { x + w };
        d.put(wall, across, cell_door(rng));
    }
    if rng.percent(70) {
        let (bw, bh) = (either(rng, 3, 5), rng.range(3, 4));
        d.room(
            Role::Cell,
            (MID - bw / 2, y - 1 - bh, bw, bh),
            Shape::Square,
        );
        d.put(MID, y - 1, cell_door(rng));
    }
    stair
}

fn stalls(rng: &mut Rng, d: &mut Draft, head: Role) -> (i32, i32) {
    let (stair, top) = entry(rng, d, MID, FOOT);
    let (bays, deep) = (rng.range(2, 3), rng.range(3, 4));
    let half = rng.range(2, 3);
    d.put(MID, top, '\'');
    let mut foot = top;
    for bay in 0..bays {
        let y = foot - deep;
        d.room(
            Role::Tomb,
            (MID - half, y, half * 2 + 1, deep),
            Shape::Square,
        );
        if bay > 0 {
            // Slabs stand out from the walls and leave the middle open.
            d.fill((MID - half, foot, half * 2 + 1, 1), '#');
            d.fill((MID - half + 2, foot, half * 2 - 3, 1), '.');
        }
        foot = y - 1;
    }
    // A cell or two let into the long sides.
    for side in [-1, 1] {
        if side > 0 && rng.percent(40) {
            continue;
        }
        let y = top - deep / 2 - 1 - rng.range(0, bays - 1) * (deep + 1);
        let (cw, ch) = (rng.range(3, 4), 3);
        let x = if side < 0 {
            MID - half - 1 - cw
        } else {
            MID + half + 2
        };
        d.room(Role::Cell, (x, y - ch / 2, cw, ch), Shape::Square);
        d.put(MID + side * (half + 1), y, cell_door(rng));
    }
    let (w, h) = (half * 2 + 3, rng.range(5, 6));
    d.room(head, (MID - w / 2, foot - h, w, h), Shape::Cut(2));
    d.put(MID, foot, head_door(rng, head));
    stair
}

fn court(rng: &mut Rng, d: &mut Draft, head: Role) -> (i32, i32) {
    let (stair, top) = entry(rng, d, MID, FOOT);
    d.put(MID, top, '\'');
    let (w, h) = (either(rng, 9, 11), rng.range(6, 8));
    let (x, y) = (MID - w / 2, top - h);
    let flanked = rng.percent(60);
    let shape = if !flanked && rng.percent(60) {
        Shape::Cut(2)
    } else {
        Shape::Square
    };
    d.room(Role::Hall, (x, y, w, h), shape);
    let role = small(rng);
    let (cw, ch) = (rng.range(3, 5), rng.range(3, 5));
    let across = y + rng.range(2, h - 3);
    for side in [-1, 1] {
        let cx = if side < 0 { x - 1 - cw } else { x + w + 1 };
        d.room(role, (cx, across - ch / 2, cw, ch), Shape::Square);
        let wall = if side < 0 { x - 1 } else { x + w };
        d.put(wall, across, cell_door(rng));
    }
    // The head, alone or between two cells.
    let (hw, hh) = (5, rng.range(5, 6));
    d.room(head, (MID - hw / 2, y - 1 - hh, hw, hh), Shape::Square);
    d.put(MID, y - 1, head_door(rng, head));
    if flanked {
        for side in [-1, 1] {
            let cx = if side < 0 { MID - 6 } else { MID + 4 };
            d.room(Role::Cell, (cx, y - 4, 3, 3), Shape::Square);
            d.put(MID + side * 4, y - 1, cell_door(rng));
        }
    }
    // Pillars down the court.
    for px in [x + 2, x + w - 3] {
        for py in [y + 1, y + h - 2] {
            d.stand(px, py, 'o');
        }
    }
    stair
}

fn row(rng: &mut Rng, d: &mut Draft, head: Role) -> (i32, i32) {
    let (stair, top) = entry(rng, d, MID, FOOT);
    d.put(MID, top, '\'');
    let cells = rng.range(3, 4);
    let (cw, ch) = (rng.range(3, 4), rng.range(4, 5));
    let wide = rng.range(1, 2);
    let w = cells * (cw + 1) - 1;
    let x = MID - w / 2;
    let y = top - wide;
    d.fill((x, y, w, wide), '.');
    let role = small(rng);
    for k in 0..cells {
        let cx = x + k * (cw + 1);
        d.room(role, (cx, y - 1 - ch, cw, ch), Shape::Square);
        d.put(cx + cw / 2, y - 1, cell_door(rng));
    }
    // The head lies at one end of the passage.
    let (hw, hh) = (rng.range(5, 6), 5);
    let side = either(rng, -1, 1);
    let hx = if side < 0 { x - 1 - hw } else { x + w + 1 };
    d.room(head, (hx, y - 2, hw, hh), Shape::Cut(1));
    d.put(
        if side < 0 { x - 1 } else { x + w },
        y,
        head_door(rng, head),
    );
    stair
}

fn twin(rng: &mut Rng, d: &mut Draft, head: Role) -> (i32, i32) {
    let (stair, top) = entry(rng, d, MID, FOOT);
    d.put(MID, top, '\'');
    let (w, h) = (rng.range(4, 5), rng.range(7, 9));
    // The passage goes to the foot of either hall.
    let y = top - 1;
    d.fill((MID - 3, y, 7, 1), '.');
    for side in [-1, 1] {
        let x = if side < 0 { MID - 4 - w } else { MID + 5 };
        d.room(Role::Tomb, (x, y - h + 2, w, h), Shape::Square);
        d.put(MID + side * 4, y, cell_door(rng));
        for k in 1..=2 {
            let px = if side < 0 { x + w - 2 } else { x + 1 };
            d.stand(px, y - h + 1 + k * 3, 'o');
        }
    }
    // The head stands between them, open to both or to one.
    let hh = h - 3;
    d.room(head, (MID - 2, y - h + 1, 5, hh), Shape::Square);
    let first = either(rng, -1, 1);
    let across = y - h + 1 + hh / 2;
    for side in [first, -first] {
        if side == first || rng.percent(50) {
            d.put(MID + side * 3, across, '.');
            d.put(MID + side * 4, across, head_door(rng, head));
        }
    }
    // A cell behind the head.
    if rng.percent(75) {
        d.room(Role::Cell, (MID - 1, y - h - 3, 3, 3), Shape::Square);
        d.put(MID, y - h, cell_door(rng));
    }
    stair
}

fn coil(rng: &mut Rng, d: &mut Draft, head: Role) -> (i32, i32) {
    let (stair, top) = entry(rng, d, MID, FOOT);
    let (hw, hh) = (either(rng, 5, 7), either(rng, 5, 7));
    // The walk: up one side, along the top, down the other, and in at
    // the foot. `far` is how far out its middle line runs.
    let far = hw / 2 + 2;
    let foot = top - 3;
    let y0 = foot - 1 - hh;
    let first = either(rng, -1, 1);
    d.put(MID, top, '\'');
    let (lo, hi) = (MID.min(MID + first * far), MID.max(MID + first * far));
    d.fill((lo, top - 1, hi - lo + 1, 1), '.');
    d.fill((MID + first * far, y0 - 2, 1, top - (y0 - 2)), '.');
    d.fill((MID - far, y0 - 2, far * 2 + 1, 1), '.');
    d.fill((MID - first * far, y0 - 2, 1, foot - (y0 - 2) + 1), '.');
    let (lo, hi) = (MID.min(MID - first * far), MID.max(MID - first * far));
    d.fill((lo, foot, hi - lo + 1, 1), '.');
    d.room(head, (MID - hw / 2, y0, hw, hh), Shape::Square);
    d.put(MID, foot - 1, head_door(rng, head));
    // Cells on the outer side of the walk.
    let role = small(rng);
    let (cw, ch) = (rng.range(3, 4), rng.range(3, 4));
    let across = y0 + hh / 2;
    for side in [-1, 1] {
        let cx = if side < 0 {
            MID - far - 1 - cw
        } else {
            MID + far + 2
        };
        d.room(role, (cx, across - ch / 2, cw, ch), Shape::Square);
        d.put(MID + side * (far + 1), across, cell_door(rng));
    }
    let bw = either(rng, 3, 5);
    d.room(Role::Cell, (MID - bw / 2, y0 - 3 - 3, bw, 3), Shape::Square);
    d.put(MID, y0 - 3, cell_door(rng));
    stair
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stamp::{content, Class};

    fn style() -> Style {
        Style {
            cells: Vec::new(),
            wet: false,
            living: false,
            house: true,
        }
    }

    #[test]
    fn every_plan_hangs_together_and_has_the_chambers_it_should() {
        let least = content()
            .mounds
            .sizes
            .iter()
            .find(|s| s.id == "great_barrow")
            .unwrap()
            .chambers
            .0 as usize;
        for kind in PlanKind::ALL {
            for seed in 0..120 {
                let lord = seed % 2 == 0;
                let work = draw(&mut Rng::new(seed), kind, lord, &style());
                let g = &work.grid;
                let say = |what: &str| {
                    let rows: Vec<String> = (0..g.h)
                        .map(|y| (0..g.w).map(|x| g.at(x, y)).collect())
                        .collect();
                    format!("{kind:?} seed {seed}: {what}\n{}", rows.join("\n"))
                };
                let stairs = g.find('<');
                assert_eq!(stairs.len(), 1, "{}", say("one stair"));
                assert_eq!(work.rooms[0].0, Role::Entry, "{}", say("the entry first"));
                let chambers = work.rooms.iter().filter(|r| r.0 != Role::Passage).count();
                assert!(
                    (least..=least + 3).contains(&chambers),
                    "{}",
                    say(&format!("{chambers} chambers"))
                );
                assert_eq!(g.count('@'), lord as usize, "{}", say("the lord's place"));
                if lord {
                    // It sits away from every way in, and one of them at
                    // least has nothing in it, for the slab to fall there.
                    let at = g.find('@')[0];
                    let (x, y, w, h) = work.rooms.iter().find(|r| r.0 == Role::Lair).unwrap().1;
                    let ways: Vec<(i32, i32)> = g
                        .positions()
                        .filter(|(tx, ty)| {
                            let across = (x..x + w).contains(tx) && (*ty == y || *ty == y + h - 1);
                            let down = (y..y + h).contains(ty) && (*tx == x || *tx == x + w - 1);
                            (across || down)
                                && !matches!(g.class(*tx, *ty), Class::Solid | Class::Outside)
                        })
                        .collect();
                    let bare = ways
                        .iter()
                        .any(|t| matches!(g.at(t.0, t.1), '.' | ',' | '\''));
                    assert!(bare, "{}", say("no way for the slab"));
                    assert!(
                        ways.iter()
                            .all(|t| (t.0 - at.0).abs().max((t.1 - at.1).abs()) >= 2),
                        "{}",
                        say("the lord sits in the way in")
                    );
                }
                assert!(g.count('S') >= 1, "{}", say("somebody lies here"));
                assert!(g.exits().len() >= 2, "{}", say("ways on"));
                assert!(g.w <= 34 && g.h <= 34, "{}", say("too large for its hill"));
                // Furniture never shuts anything off, and no floor lies
                // bare to the rock.
                let reached = g.flood(&stairs, |_, c| matches!(c, Class::Open | Class::Obstacle));
                for (x, y) in g.positions() {
                    let class = g.class(x, y);
                    if matches!(class, Class::Open | Class::Obstacle) {
                        assert!(
                            reached[(y * g.w + x) as usize],
                            "{}",
                            say(&format!("{x},{y} is cut off"))
                        );
                        if g.exit_facing(x, y).is_none() {
                            for (dx, dy) in DIR4 {
                                assert!(
                                    g.class(x + dx, y + dy) != Class::Outside,
                                    "{}",
                                    say(&format!("{x},{y} lies open"))
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "prints the plans"]
    fn diag_plans() {
        for kind in PlanKind::ALL {
            for seed in 0..4 {
                let work = draw(&mut Rng::new(seed), kind, seed == 0, &style());
                println!("{kind:?} {seed}");
                let g = &work.grid;
                for y in 0..g.h {
                    println!("{}", (0..g.w).map(|x| g.at(x, y)).collect::<String>());
                }
            }
        }
    }
}
