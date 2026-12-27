//! The ground under a roof is part of the camp. A seam is an edge,
//! so even a one-cell fly has room for a looter inside its walls.
use crate::camp::{CampData, Stage, Trader};
use crate::data::data;
use crate::geom::GridPos;
use crate::light::{day_phase, DayPhase};
use crate::text::text;
use crate::world::{Event, World};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Site {
    Fly,
    Bunk,
    Pair,
    Crew,
    Home,
    Buyer,
    Keepers,
    Healer,
    Smith,
    Inn,
    Shop,
    Wagon,
    Hut,
    Post,
    Lodge,
    // The village's own, planned in data/village.ron.
    Barn,
    Longhouse,
    Cottage,
    Croft,
    Forge,
    Tavern,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub door: i32,
    pub span: i32,
    pub rows: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plot {
    pub x: i32,
    pub y: i32,
    pub site: Site,
    pub dye: u8,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub floor: u32,
    pub frame: u32,
    pub forge: u32,
    pub roof: u32,
    pub infirmary: u32,
    pub shop: u32,
    pub lodge: u32,
}

/// Stamps the floor plans on a map drawn in letters, each on open ground
/// with its entrance clear: the map with them, and which plot is where.
pub(crate) fn stamp(
    file: &str,
    map: &[String],
    plans: &std::collections::HashMap<Site, Plan>,
    plots: &[Plot],
) -> Result<(Vec<String>, Vec<Option<usize>>), String> {
    let width = map.first().map_or(0, String::len);
    let mut tiles: Vec<_> = map.iter().map(|r| r.as_bytes().to_vec()).collect();
    if width == 0 || tiles.iter().any(|r| r.len() != width || !r.is_ascii()) {
        return Err(format!("{file} needs a rectangular ASCII map"));
    }
    let mut index = vec![None; width * tiles.len()];
    for (i, p) in plots.iter().enumerate() {
        let bad = || format!("{file} invalid or overlapping plot {p:?}");
        let plan = plans.get(&p.site).ok_or_else(bad)?;
        let w = plan.rows.first().ok_or_else(bad)?.len();
        if p.x < 0
            || p.y < 0
            || p.dye > 7
            || w == 0
            || plan.span < 0
            || plan.door < 0
            || plan.door as usize + plan.span as usize > w
        {
            return Err(bad());
        }
        for (dy, row) in plan.rows.iter().enumerate() {
            if row.len() != w || !row.is_ascii() {
                return Err(bad());
            }
            let y = p.y as usize + dy;
            for (dx, ch) in row.bytes().enumerate() {
                let x = p.x as usize + dx;
                let dest = tiles
                    .get_mut(y)
                    .and_then(|r| r.get_mut(x))
                    .ok_or_else(bad)?;
                if !matches!(*dest, b'.' | b',') || index[y * width + x].replace(i).is_some() {
                    return Err(bad());
                }
                *dest = ch;
            }
        }
    }
    for p in plots {
        let plan = &plans[&p.site];
        for x in p.x + plan.door..p.x + plan.door + plan.span {
            let y = p.y as usize + plan.rows.len();
            if !matches!(tiles.get(y).map(|row| row[x as usize]), Some(b'.' | b','))
                || tiles[y - 1][x as usize] != b'.'
                || index[y * width + x as usize].is_some()
            {
                return Err(format!("{file}: blocked entrance {p:?}"));
            }
        }
    }
    let map = tiles
        .into_iter()
        .map(|r| String::from_utf8(r).expect("ASCII"))
        .collect();
    Ok((map, index))
}

impl CampData {
    /// Expand the readable floor plans once, before building any worlds.
    pub(crate) fn layout(&mut self) -> Result<(), String> {
        (self.map, self.plot_index) = stamp("camp.ron", &self.map, &self.plans, &self.plots)?;
        Ok(())
    }

    pub fn plot(&self, x: i32, y: i32) -> Option<&Plot> {
        let row = self.map.get(y as usize)?;
        if x < 0 || x as usize >= row.len() {
            return None;
        }
        self.plot_index[y as usize * row.len() + x as usize].map(|i| &self.plots[i])
    }
}
impl Plot {
    pub fn plan(&self) -> &'static Plan {
        data()
            .camp
            .plans
            .get(&self.site)
            .unwrap_or_else(|| &crate::village::book().plans[&self.site])
    }
    pub fn size(&self) -> (i32, i32) {
        let r = &self.plan().rows;
        (r[0].len() as i32, r.len() as i32)
    }
    pub fn outside(&self) -> (i32, i32) {
        (self.x + self.plan().door, self.y + self.size().1)
    }
    fn approach(&self, p: GridPos, reach: i32) -> bool {
        let (x, y) = self.outside();
        (y..y + reach).contains(&p.y) && (x..x + self.plan().span).contains(&p.x)
    }
    /// Also used when planning a walk before any tents have been pitched.
    pub(crate) fn connects(a: GridPos, b: GridPos, pa: Option<&Plot>, pb: Option<&Plot>) -> bool {
        if pa == pb {
            return true;
        }
        let crosses = |p: Option<&Plot>, inside: GridPos, out: GridPos| {
            p.is_none_or(|p| {
                p.plan().span == 0
                    || (inside.x == out.x && inside.y + 1 == out.y && p.approach(out, 1))
            })
        };
        crosses(pa, a, b) && crosses(pb, b, a)
    }
}

/// Day at the start of the first qualifying night. Completed work is
/// independent of later buybacks. Migrated towns already have their roofs.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settlement {
    pub palisade: Option<u32>,
    pub town: Option<u32>,
    pub inherited: u8,
    pub reported: [bool; 7],
    pub memorial_visit: Option<u32>,
    pub seated: bool,
}

impl World {
    pub fn memorial_cup(&self) -> bool {
        self.settlement.memorial_visit == Some(self.camp.visit)
    }
    pub fn seated(&self) -> bool {
        self.at_camp() && self.settlement.seated
    }
    pub(crate) fn announce_works(&mut self, events: &mut Vec<Event>) {
        let now = self.work_status();
        if let Some(i) = now
            .iter()
            .zip(self.settlement.reported)
            .rposition(|(&done, reported)| done && !reported)
        {
            events.push(Event::Message(text().camp.work_news[i].clone()));
        }
        self.settlement.reported = now;
        self.palisade_news(events);
    }
    /// The camp's trades and buildings by name, each with the middle of
    /// its ground, for the map.
    pub fn camp_labels(&self) -> Vec<((f32, f32), String)> {
        let mut labels = data()
            .camp
            .plots
            .iter()
            // The diggers' own tents go unnamed: only where there is
            // someone to see.
            .filter(|p| !matches!(p.site, Site::Fly | Site::Bunk | Site::Pair | Site::Crew))
            .filter(|p| p.site != Site::Keepers || self.keepers_here())
            .fold(Vec::new(), |mut out: Vec<((f32, f32), String)>, p| {
                let (w, h) = p.size();
                let name = self.plot_name(p);
                let name = name.split("  ").next().unwrap_or_default().to_string();
                // A trade on two plots is named once.
                if !out.iter().any(|(_, n)| *n == name) {
                    out.push((
                        (p.x as f32 + w as f32 / 2.0, p.y as f32 + h as f32 / 2.0),
                        name,
                    ));
                }
                out
            });
        // The two outdoor buyers have no roof to carry a map label.
        for (id, trader) in self.camp_folk() {
            if matches!(trader, Trader::Collector | Trader::Goldsmith) {
                let pos = self.structure(id).pos;
                labels.push((
                    (pos.x as f32 + 0.5, pos.y as f32 + 0.5),
                    trader.person().place.clone(),
                ));
            }
        }
        labels
    }

    pub fn plot_name(&self, p: &Plot) -> String {
        use Site::*;
        let name = match p.site {
            Fly => "Digger’s fly",
            Bunk => "Bunk tent",
            Pair => "Shared tent",
            Crew => "Crew pavilion",
            Home => "Your tent",
            Buyer => "Red pavilion",
            Keepers => "Sealkeepers’ tent",
            Smith if self.construction(Smith) == 2 => "Smithy",
            Smith => "Smith’s tent",
            Healer if self.construction(Healer) == 2 => "Infirmary",
            Healer => "Healer’s tent",
            Inn => "Bruna’s alehouse",
            Shop => "Outfitter",
            Hut => "Turf hut",
            Wagon => "Fence’s wagon",
            Post => "Hiring post",
            Lodge if self.construction(Lodge) == 2 => "Bunkhouse",
            Lodge => "Timber yard",
            Barn | Longhouse | Cottage | Croft | Forge | Tavern => {
                return crate::village::plot_name(p).into()
            }
        };
        let (w, h) = p.size();
        format!("{name}  {w} × {h}")
    }
    pub(crate) fn camp_fitting(&self, pos: GridPos) -> Option<String> {
        if self.on_village_ground(pos) {
            return self.village_fitting(pos);
        }
        if let Some(sign) = self.sign_words(pos) {
            return Some(sign.to_string());
        }
        let i = match self.camp_tile(pos)? {
            '1' if !self.covered(pos) => {
                if let Some(sleeper) = self.camp_sleepers().find(|w| w.pos == pos) {
                    return Some(self.walker_description(sleeper));
                }
                0
            }
            ch @ '1'..='5' => ch as usize - '1' as usize,
            'T' => 5,
            '+' | '=' | '!' | '?' | '~' | '%' => {
                return self.camp_plot(pos).map(|p| self.plot_name(p))
            }
            _ => return None,
        };
        Some(text().camp.fittings[i].clone())
    }
    pub(crate) fn work_status(&self) -> [bool; 7] {
        use Site::*;
        let inn = self.construction(Inn);
        [
            inn >= 1,
            inn >= 2,
            self.construction(Smith) == 2,
            inn == 3,
            self.construction(Healer) == 2,
            self.construction(Shop) == 2,
            self.construction(Lodge) == 2,
        ]
    }
    pub fn camp_tile(&self, pos: GridPos) -> Option<char> {
        if Some(pos.level) != self.camp.level {
            return None;
        }
        data()
            .camp
            .map
            .get(pos.y as usize)?
            .as_bytes()
            .get(pos.x as usize)
            .map(|b| *b as char)
    }
    pub fn camp_plot(&self, pos: GridPos) -> Option<&'static Plot> {
        if self.on_village_ground(pos) {
            return crate::village::plot_at(pos);
        }
        if Some(pos.level) != self.camp.level {
            return None;
        }
        data()
            .camp
            .plot(pos.x, pos.y)
            .filter(|p| self.plot_present(p))
    }
    pub fn plot_present(&self, p: &Plot) -> bool {
        if p.site != Site::Keepers {
            return true;
        }
        self.camp
            .level
            .and_then(|l| self.levels[l].cell(p.x, p.y))
            .is_some_and(|cell| {
                cell.structures.iter().any(|id| {
                    let structure = self.structure(*id);
                    !structure.gone
                        && structure.kind
                            == crate::StructureKind::Building(crate::camp::Building::GreyTent)
                })
            })
    }
    pub fn roof_closed(&self, plot: &Plot) -> bool {
        let here = self.player().pos;
        plot.plan().span != 0
            && self.camp_plot(here) != Some(plot)
            && !(matches!(plot.site, Site::Inn | Site::Tavern | Site::Forge)
                && plot.approach(here, 2))
    }
    pub fn covered(&self, pos: GridPos) -> bool {
        self.camp_plot(pos).is_some_and(|p| self.roof_closed(p))
    }
    pub fn camp_edge(&self, a: GridPos, b: GridPos) -> bool {
        if Some(a.level) != self.camp.level && !self.on_village_ground(a) {
            return true;
        }
        Plot::connects(a, b, self.camp_plot(a), self.camp_plot(b))
    }
    pub(crate) fn reserved_entrance(&self, p: GridPos) -> bool {
        // The first trailhead no longer has a solid sign to keep it clear.
        if Some(p) == self.camp.trailhead && self.region().is_some_and(|r| r.here == 0) {
            return true;
        }
        Some(p.level) == self.camp.level
            && (data().camp.plot(p.x, p.y).is_some()
                || self
                    .camp_plot(p.offset(0, -1))
                    .is_some_and(|s| s.approach(p, 1))
                || Some(p) == self.camp.gate)
    }
    pub(crate) fn table_service(&self, pos: GridPos) -> Option<Trader> {
        if self.on_village_ground(pos) {
            return self.village_bar(pos);
        }
        match self.camp_tile(pos)? {
            '=' | '!' => Some(Trader::Keeper),
            '?' | 'R' => Some(Trader::Diggers),
            _ => None,
        }
    }
    pub fn seated_rival(&self) -> Option<&crate::restock::Rival> {
        if !matches!(day_phase(self.turn()), DayPhase::Afternoon | DayPhase::Dusk) {
            return None;
        }
        self.rivals()
            .iter()
            .find(|r| !r.lost && !self.rival_in_field(r))
    }
    pub(crate) fn table_talk(&self, pos: GridPos) -> bool {
        matches!(self.camp_tile(pos), Some('~' | '%')) || self.table_service(pos).is_some()
    }
    pub(crate) fn speak_at_table(&mut self, pos: GridPos, events: &mut Vec<Event>) -> u32 {
        if let Some(t) = self.table_service(pos) {
            return self.talk(t, events);
        }
        let lines = &text().camp.bench;
        let msg = if self.camp_tile(pos) == Some('%') {
            self.settlement.seated = true;
            lines[0].clone()
        } else if let Some(r) = self.seated_rival() {
            lines[1]
                .replace("{crew}", &r.name)
                .replace("{haul}", &r.haul.to_string())
        } else {
            lines[2].clone()
        };
        events.push(Event::Message(msg.clone()));
        if self.camp_tile(pos) == Some('%') || self.seated_rival().is_some() {
            self.welcome(crate::conversations::Speaker::Bench(pos), msg, events);
        }
        0
    }

    pub(crate) fn finish_work(&mut self, before: u32) {
        self.palisade_turn();
        if self.day() <= before {
            return;
        }
        if self.camp_stage() >= Stage::Palisade {
            self.settlement.palisade.get_or_insert(before);
        }
        if self.camp_stage() >= Stage::Town {
            self.settlement.town.get_or_insert(before);
        }
    }
    /// Art stages only. Occupied squares, doors and all service IDs stay fixed.
    pub fn construction(&self, s: Site) -> u8 {
        use Site::*;
        let day = self.day();
        let d = &data().camp.works;
        let inherited = if self.after_is(crate::after::After::LastOfTheLine) {
            Stage::Town as u8
        } else {
            self.settlement.inherited
        };
        let age = |start: Option<u32>, stage| {
            if inherited >= stage {
                u32::MAX
            } else {
                start.map_or(0, |t| day.saturating_sub(t))
            }
        };
        let early = age(self.settlement.palisade, 1);
        let late = age(self.settlement.town, 2);
        let build = |elapsed, delay, stage| {
            if elapsed >= delay {
                2
            } else if elapsed > 0 || self.camp_stage() >= stage {
                1
            } else {
                0
            }
        };
        match s {
            Inn if early >= d.roof && (day > d.frame || inherited > 0) => 3,
            Inn if day >= d.frame => 2,
            Inn if day >= d.floor => 1,
            Smith => build(early, d.forge, Stage::Palisade),
            Healer => build(late, d.infirmary, Stage::Town),
            Shop => build(late, d.shop, Stage::Town),
            Lodge => build(late, d.lodge, Stage::Town),
            _ => 0,
        }
    }
}

impl World {
    /// Give the scripted camp visitor a minor strain at the current time.
    #[doc(hidden)]
    pub fn qa_camp_strain(&mut self) {
        self.record_wound(crate::wound::Wound {
            location: crate::wound::Location::Body,
            severity: crate::wound::Severity::Light,
            treated: false,
        });
    }

    /// Two dressings at once for the character sheet and time skip checks.
    #[doc(hidden)]
    pub fn qa_dressed_wounds(&mut self) {
        use crate::wound::{Location, Severity, Wound};
        for (location, severity) in [
            (Location::Legs, Severity::Serious),
            (Location::Body, Severity::Light),
        ] {
            self.record_wound(Wound {
                location,
                severity,
                treated: false,
            });
            self.treat_wound(self.player().health.wounds.len() - 1);
        }
    }

    /// Scripted visual checks advance the ordinary clock, including dawns.
    #[doc(hidden)]
    pub fn qa_camp_advance(&mut self, silver: u32, days: u32, dusk: bool) {
        use crate::light::{DAY_TURNS, NIGHT_TURNS};
        self.camp.fenced = silver;
        self.raise_palisade();
        self.skip(
            (DAY_TURNS + NIGHT_TURNS) * u64::from(days)
                + if dusk {
                    DAY_TURNS - crate::light::DUSK_TURNS / 2
                } else {
                    0
                },
            &mut Vec::new(),
        );
        self.refresh_sight();
    }
}

#[cfg(test)]
mod tests {
    use super::Site::*;
    use super::*;
    use crate::{
        Action, Background, Dir8, Interaction, InteractionTarget, ItemKind, ItemLocation,
        StructureKind,
    };
    fn camp() -> World {
        let mut w = World::new_practice(
            7,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        w.start_at_camp(30);
        w
    }
    #[test]
    fn every_flap_can_be_walked_both_ways_and_has_no_other_exit() {
        let mut w = camp();
        let bed = w.player().pos;
        let mut count = 0;
        assert_eq!(
            (w.current_level().width, w.current_level().height),
            (196, 154)
        );
        for plot in &data().camp.plots {
            if plot.plan().span == 0 || !w.plot_present(plot) {
                continue;
            }
            let (x, y) = plot.outside();
            let at = GridPos::new(bed.level, x, y);
            let inside = at.offset(0, -1);
            w.player_mut().pos = bed;
            assert!(w.route_to(x, y - 1).is_some(), "unreachable {plot:?}");
            w.player_mut().pos = at;
            assert!(w.reserved_entrance(at));
            assert!(w.roof_closed(plot) || plot.site == Inn);
            w.perform(Action::Move(Dir8::N));
            assert_eq!(w.player().pos, inside, "{plot:?}");
            assert!(!w.roof_closed(plot));
            for dy in 0..plot.size().1 {
                for dx in 0..plot.size().0 {
                    let p = GridPos::new(bed.level, plot.x + dx, plot.y + dy);
                    for d in Dir8::ALL {
                        let (u, v) = d.delta();
                        let q = p.offset(u, v);
                        if w.camp_plot(q) != Some(plot) {
                            assert_eq!(
                                w.camp_edge(p, q),
                                u == 0 && v == 1 && plot.approach(q, 1),
                                "{plot:?} {d:?}"
                            );
                        }
                    }
                }
            }
            if plot.site == Fly {
                for d in Dir8::ALL {
                    if d != Dir8::S {
                        w.perform(Action::Move(d));
                        assert_eq!(w.player().pos, inside)
                    }
                }
            }
            w.perform(Action::Move(Dir8::S));
            assert_eq!(w.player().pos, at);
            if !matches!(plot.site, Inn | Lodge) {
                count += 1;
            }
        }
        assert_eq!(count, 110);
        assert_eq!(w.camp.visit, 1);
    }
    #[test]
    fn all_services_and_the_trail_are_reachable_in_the_finished_town() {
        let mut w = camp();
        w.qa_camp_advance(10000, 5, false);
        for (id, trader) in w.camp_folk() {
            let at = w.structure(id).pos;
            assert!(
                Dir8::ALL.iter().any(|d| {
                    let (dx, dy) = d.delta();
                    let near = at.offset(dx, dy);
                    w.camp_edge(at, near) && w.route_to(near.x, near.y).is_some()
                }),
                "{trader:?}"
            );
        }
        let gate = w.camp.gate.unwrap();
        assert!(w.route_to(gate.x, gate.y).is_some());
        let chest = w.player().pos.offset(1, 0);
        let id = w.default_interaction(chest).unwrap().0;
        let InteractionTarget::Structure(chest_id) = id else {
            panic!("missing stash")
        };
        let store = w.structure(chest_id).container.unwrap();
        w.interact(id, Interaction::Open);
        assert!(w.storage_in_reach(store));
        w.player_mut().pos = chest.offset(1, 0);
        assert!(w.covered(chest));
        assert!(!w.storage_in_reach(store));
        assert!(w.interactions_at(chest).is_empty());
        assert!(w.interact(id, Interaction::Open).contains(&Event::Blocked));
        assert!(!w.camp_edge(w.player().pos, chest));
    }
    #[test]
    fn the_counter_and_both_tables_give_the_usual_service() {
        let mut w = camp();
        for (x, y, d, t) in [
            (96, 62, Dir8::N, Trader::Keeper),
            (99, 63, Dir8::E, Trader::Keeper),
            (97, 63, Dir8::W, Trader::Diggers),
        ] {
            w.player_mut().pos = GridPos::new(w.player().pos.level, x, y);
            let (a, b) = d.delta();
            let p = w.player().pos.offset(a, b);
            assert!(w.person_in_reach(t));
            assert!(w
                .interactions_at(p)
                .iter()
                .any(|(s, i)| matches!(s, InteractionTarget::Structure(_))
                    && *i == Interaction::Talk));
            assert!(w.perform(Action::Move(d)).contains(&Event::Trade(t)));
        }
        assert_eq!(w.camp.visit, 1);
    }
    #[test]
    fn work_is_latched_at_dawn_and_survives_buyback_and_loading() {
        let mut w = camp();
        assert_eq!(w.construction(Inn), 0);
        w.camp.fenced = 2000;
        assert_eq!(w.construction(Smith), 1);
        w.qa_camp_advance(0, 1, false);
        assert_eq!((w.construction(Inn), w.construction(Smith)), (1, 0));
        w.qa_camp_advance(0, 2, false);
        assert_eq!(w.construction(Inn), 2);
        w.qa_camp_advance(10000, 1, false);
        assert_eq!(
            w.work_status(),
            [true, true, true, false, true, false, false]
        );
        let raw = postcard::to_allocvec(&w).unwrap();
        let mut w: World = postcard::from_bytes(&raw).unwrap();
        assert_eq!(
            w.work_status(),
            [true, true, true, false, true, false, false]
        );
        w.qa_camp_advance(0, 1, false);
        assert_eq!(w.work_status(), [true, true, true, true, true, true, false]);
        w.qa_camp_advance(0, 1, false);
        assert!(w.work_status().into_iter().all(|built| built));
        let mut fast = camp();
        fast.qa_camp_advance(10000, 3, false);
        assert_eq!(fast.construction(Inn), 2);
        fast.qa_camp_advance(10000, 1, false);
        assert_eq!(fast.construction(Inn), 3);
    }
    #[test]
    fn sitting_at_the_hiring_bench_is_free_and_the_next_step_stands_up() {
        let mut w = camp();
        w.player_mut().pos = GridPos::new(w.player().pos.level, 93, 71);
        let turn = w.turn();
        w.perform(Action::Move(Dir8::N));
        assert!(w.seated());
        assert_eq!(w.turn(), turn);
        w.perform(Action::Move(Dir8::S));
        assert!(!w.seated());
        assert_eq!(w.player().pos.y, 72);
    }
    #[test]
    fn rebuilding_keeps_stash_contents_loose_gear_and_completed_work() {
        let mut w = camp();
        let here = w.player().pos;
        let (id, stash) = w
            .structures()
            .find(|(_, s)| s.pos.level == here.level && s.kind == StructureKind::Chest)
            .map(|(i, s)| (i, s.container.unwrap()))
            .unwrap();
        let brooch = w
            .spawn_item(ItemKind::Brooch, ItemLocation::Container(stash))
            .unwrap();
        let torc = w
            .spawn_item(ItemKind::Torc, ItemLocation::Ground(here))
            .unwrap();
        w.camp.banked = 74;
        w.camp.fenced = 10000;
        w.expand_camp().unwrap();
        assert_eq!(w.structure(id).container, Some(stash));
        assert_eq!(w.item(brooch).location, ItemLocation::Container(stash));
        assert_eq!(w.item(torc).location, ItemLocation::Ground(here));
        assert_eq!(w.camp.banked, 74);
        assert_eq!(w.camp_folk().count(), 11);
        assert!(w.work_status().into_iter().all(|built| built));
    }
}
