//! A member's place on the roll survives field trips, leader succession
//! and changing actor IDs. A member can only be in one party at a time.
//! No roster query advances either of the world's dice streams.
use crate::burglars::{Partner, STARTER_NAMES};
use crate::camp_walkers::{class_of, Activity};
use crate::faction::REPUTE_MAX;
use crate::text::text;
use crate::{ActorId, Background, Band, CampWalker, Event, GridPos, Lot, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crews {
    rolls: BTreeMap<usize, Vec<Member>>,
    parties: BTreeMap<usize, Party>,
    // Work done before the first return to camp still has a witness.
    early: BTreeMap<usize, Memory>,
    missing_regulars: std::collections::BTreeSet<usize>,
    working: std::collections::BTreeSet<usize>,
    leaving: Option<(usize, u64)>,
    pub(crate) march: crate::procession::March,
    pub(crate) compact: crate::compact::Compact,
    pub(crate) claims: crate::territory::Claims,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Party {
    rival: usize,
    places: BTreeMap<ActorId, usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Member {
    name: String,
    regular: Option<usize>,
    face: Background,
    state: Place,
    bond: i8,
    memory: Option<Memory>,
    replacement: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Place {
    Active,
    Hired(usize),
    Dead,
    Missing,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Memory {
    Paid,
    Helped,
    Tried,
    Rescued,
    Threatened,
    Attacked,
    Betrayed,
    Bereaved,
    Partner,
    Wronged,
    Signed,
    Hauled,
    SawHelp,
    SawRescue,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    regulars: Vec<Vec<usize>>,
    bond_limit: i8,
    trusted: i8,
    grateful: i8,
    rescue: i8,
    healed: i8,
    threatened: i8,
    betrayed: i8,
    attacked: i8,
    slain: i8,
    from: (i32, i32),
    spacing: usize,
    pace: u64,
    departure_interval: u32,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    crate::country::load(
        "data/crews.ron",
        include_str!("../../../data/crews.ron"),
        |s| {
            let r: Rules = ron::from_str(s).map_err(|e| e.to_string())?;
            let mut places: Vec<_> = r.regulars.iter().flatten().copied().collect();
            places.sort_unstable();
            if places != (0..STARTER_NAMES.len()).collect::<Vec<_>>()
                || r.pace == 0
                || r.departure_interval == 0
                || r.spacing == 0
                || !(1..=r.bond_limit).contains(&r.trusted)
            {
                return Err(
                    "crews.ron: invalid marching pace, loyalties or duplicate places".into(),
                );
            }
            Ok(r)
        },
    )
});

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    journal: String,
    roll: String,
    leads: String,
    working: String,
    fallen: String,
    hired: String,
    missing: String,
    left: String,
    saw_help: String,
    saw_rescue: String,
    dispersed: String,
    new_hand: String,
    ready: String,
    away: String,
    depart: String,
    road: String,
    work: String,
    joins: String,
    inherits: String,
    died: String,
    returns: String,
    knows: String,
    received: String,
    helped: String,
    tried: String,
    rescued: String,
    threatened: String,
    attacked: String,
    betrayed: String,
    bereaved: String,
    partner: String,
    wronged: String,
    signed: String,
    friendly: String,
    sour: String,
    wary: String,
    on_good_terms: String,
    stance: String,
    pub(crate) work_menu: String,
    pub(crate) leave_work: String,
    pub(crate) dig: String,
    hauled: String,
}

pub(crate) static WORDS: LazyLock<Words> = LazyLock::new(|| {
    crate::country::load(
        "data/text/crews.ron",
        include_str!("../../../data/text/crews.ron"),
        |s| ron::from_str(s).map_err(|e| e.to_string()),
    )
});

impl Member {
    fn recollect(&mut self, by: i8, memory: Memory) {
        self.bond = self
            .bond
            .saturating_add(by)
            .clamp(-RULES.bond_limit, RULES.bond_limit);
        self.memory = Some(memory);
    }

    fn reason(&self) -> Option<String> {
        let t = &*WORDS;
        let why = match self.memory? {
            Memory::Paid => &t.received,
            Memory::Helped => &t.helped,
            Memory::Tried => &t.tried,
            Memory::Rescued => &t.rescued,
            Memory::Threatened => &t.threatened,
            Memory::Attacked => &t.attacked,
            Memory::Betrayed => &t.betrayed,
            Memory::Bereaved => &t.bereaved,
            Memory::Partner => &t.partner,
            Memory::Wronged => &t.wronged,
            Memory::Signed => &t.signed,
            Memory::Hauled => &t.hauled,
            Memory::SawHelp => &t.saw_help,
            Memory::SawRescue => &t.saw_rescue,
        };
        Some(
            t.knows
                .replace("{name}", &self.name)
                .replace("{memory}", why),
        )
    }

    fn summary(&self, leader: &str) -> String {
        let t = &*WORDS;
        let role = match self.state {
            Place::Dead => return format!("{} · {}", self.name, t.fallen),
            Place::Missing => return format!("{} · {}", self.name, t.missing),
            Place::Left => &t.left,
            Place::Hired(_) => &t.hired,
            Place::Active if self.name == leader => &t.leads,
            Place::Active if self.replacement => &t.new_hand,
            Place::Active => &t.working,
        };
        let feeling = if self.bond >= RULES.trusted {
            &t.friendly
        } else if self.bond < 0 {
            &t.sour
        } else if self.bond > 0 {
            &t.on_good_terms
        } else {
            &t.wary
        };
        t.stance
            .replace("{name}", &self.name)
            .replace("{role}", role)
            .replace("{feeling}", feeling)
    }
}

// Camp route numbers, field route numbers and these short-lived positions
// occupy different ranges. The low bits never match a first-field lane.
const MUSTER: usize = 0xff0000;
const ROLL_SEED: u64 = 0x726f_6c6c_5f6e_616d;

impl World {
    fn new_member(&self, r: usize, index: usize, fresh: bool) -> Member {
        let slot = self
            .region()
            .filter(|reg| reg.here == 0 && fresh)
            .and_then(|_| RULES.regulars.get(r)?.get(index).copied());
        let seed = self
            .region()
            .and_then(|reg| reg.slots.get(reg.here))
            .map_or(0, |f| f.seed);
        let mut rng = crate::rng::Rng::new(ROLL_SEED ^ seed ^ ((r as u64) << 32) ^ index as u64);
        let face = match slot {
            Some(i) => {
                let lane = (0..=0xfff)
                    .find(|lane| crate::wanderers::first_field_member(0x1000 | lane) == Some(i))
                    .unwrap();
                class_of(0x1000 | lane)
            }
            None => rng.choose(&Background::ALL),
        };
        let name = if let Some(i) = slot {
            text().term(STARTER_NAMES[i]).to_owned()
        } else if index == 0
            && (!fresh
                || !self
                    .crews
                    .rolls
                    .values()
                    .flatten()
                    .any(|m| m.name == self.rivals[r].leader))
        {
            self.rivals[r].leader.clone()
        } else {
            // Reserve every name ever recorded, including the dead.
            let mut used = String::new();
            for attempt in 0..=self.crews.rolls.values().map(Vec::len).sum::<usize>() + 1 {
                let given = crate::faction::pick(&mut rng, &text().living_given);
                let by = crate::faction::pick(&mut rng, &text().living_bynames);
                used = if by.starts_with("the ") || by.contains('-') || !by.contains(' ') {
                    format!("{given} {by}")
                } else {
                    by
                };
                if attempt > 0 {
                    used.push_str(&format!(" {}", attempt + 1));
                }
                if !self.crews.rolls.values().flatten().any(|m| m.name == used)
                    && !self.rivals.iter().any(|v| v.leader == used)
                {
                    break;
                }
            }
            used
        };
        let state = self
            .hire
            .hands
            .iter()
            .enumerate()
            .rev()
            .find(|(_, h)| h.stray && h.name == name)
            .map_or(Place::Active, |(i, h)| match h.lot {
                Lot::Gone if slot.is_some_and(|s| self.crews.missing_regulars.contains(&s)) => {
                    Place::Missing
                }
                Lot::Dead => Place::Dead,
                Lot::Lost => Place::Missing,
                Lot::Out | Lot::Broken | Lot::Home | Lot::Fled => Place::Hired(i),
                _ => Place::Active,
            });
        Member {
            name,
            regular: slot,
            face,
            state,
            bond: 0,
            memory: None,
            replacement: !fresh && index > 0 && self.crews.rolls.contains_key(&r),
        }
    }

    pub(crate) fn enrol_rival(&mut self, r: usize, fresh: bool) {
        if self.crews.rolls.contains_key(&r) {
            return;
        }
        let size = self.rivals[r].members as usize;
        self.crews.rolls.insert(r, Vec::new());
        for i in 0..size {
            let mut m = self.new_member(r, i, fresh);
            m.replacement = false;
            if let Some(memory) = m.regular.and_then(|s| self.crews.early.remove(&s)) {
                m.recollect(RULES.grateful, memory);
            }
            if i == 0 && fresh {
                let old = self.rivals[r].leader.clone();
                let crew = &mut self.rivals[r];
                crew.name = crew.name.replace(&old, &m.name);
                crew.leader = m.name.clone();
            }
            self.crews.rolls.get_mut(&r).unwrap().push(m);
        }
        if fresh {
            self.rivals[r].members = self.crews.rolls[&r]
                .iter()
                .filter(|m| m.state == Place::Active)
                .count() as u8;
            self.ensure_leader(r);
        }
    }

    fn ensure_leader(&mut self, r: usize) -> bool {
        let crew = &mut self.rivals[r];
        let roll = &self.crews.rolls[&r];
        if roll
            .iter()
            .any(|m| m.state == Place::Active && m.name == crew.leader)
        {
            return false;
        }
        if let Some(person) = roll.iter().find(|m| m.state == Place::Active) {
            crew.leader = person.name.clone();
            return true;
        }
        false
    }

    pub(crate) fn crew_leaving(&self, r: usize) -> bool {
        self.crews.leaving.is_some_and(|(who, _)| who == r)
    }

    // Older saves have a camp roll and, sometimes, its matching field
    // party. Keep the existing leader and assign names without a play roll.
    pub(crate) fn restore_crews(&mut self) {
        for r in 0..self.rivals.len() {
            self.enrol_rival(r, false);
        }
        for g in 0..self.gangs.len() {
            if !self.gangs[g].members.is_empty() {
                self.bind_crew(g, None);
            }
        }
    }

    pub(crate) fn bind_crew(&mut self, g: usize, rival: Option<usize>) {
        let party = &self.gangs[g];
        if party.band != Band::Looters {
            return;
        }
        let Some(r) = rival.or_else(|| {
            self.rivals
                .iter()
                .position(|v| v.name == party.name && v.leader == party.leader_name)
        }) else {
            return;
        };
        if self.crews.parties.values().any(|p| p.rival == r) {
            return;
        }
        self.enrol_rival(r, false);
        let mut places = BTreeMap::new();
        let mut slots: Vec<_> = self.crews.rolls[&r]
            .iter()
            .enumerate()
            .filter(|(_, m)| m.state == Place::Active)
            .map(|(i, _)| i)
            .collect();
        slots.sort_by_key(|i| self.crews.rolls[&r][*i].name != self.rivals[r].leader);
        let mut ids = self.gangs[g].members.clone();
        ids.sort_by_key(|id| *id != self.gangs[g].leader);
        for (id, i) in ids.into_iter().zip(slots) {
            self.actors[id.0 as usize].name = self.crews.rolls[&r][i].name.clone();
            places.insert(id, i);
        }
        self.crews.parties.insert(g, Party { rival: r, places });
        if let Some(name) = self
            .gang_alive(g)
            .into_iter()
            .find(|id| *id != self.gangs[g].leader)
            .and_then(|id| self.crew_member_name(g, id))
            .map(str::to_owned)
        {
            self.gangs[g].hurt_name = name;
        }
    }

    pub(crate) fn crew_slot(&self, g: usize) -> Option<usize> {
        self.crews.parties.get(&g).map(|p| p.rival)
    }

    fn crew_member(&self, g: usize, id: ActorId) -> Option<&Member> {
        let p = self.crews.parties.get(&g)?;
        self.crews.rolls.get(&p.rival)?.get(*p.places.get(&id)?)
    }

    pub(crate) fn crew_member_name(&self, g: usize, id: ActorId) -> Option<&str> {
        self.crew_member(g, id).map(|m| m.name.as_str())
    }

    /// Keep a named digger's camp appearance on the moor and below,
    /// even when the lantern changes hands.
    pub fn crew_background(&self, id: ActorId) -> Option<Background> {
        self.crew_member(self.gang_of(id)?, id).map(|m| m.face)
    }

    pub(crate) fn crew_face(&self, g: usize) -> Background {
        self.crew_member(g, self.gangs[g].leader)
            .map_or(Background::ALL[g % Background::ALL.len()], |m| m.face)
    }

    pub(crate) fn crew_regard(&self, g: usize) -> i32 {
        self.crew_member(g, self.gangs[g].leader)
            .map_or(0, |m| i32::from(m.bond))
    }

    pub(crate) fn crew_reaction(&self, g: usize) -> i32 {
        (self.regard(g) + self.crew_regard(g)).clamp(-REPUTE_MAX, REPUTE_MAX)
    }

    /// A crew leaving by the same gate knows the looter. An old score
    /// or a bad reputation can still provoke an ordinary encounter.
    pub(crate) fn share_the_trail(&mut self, g: usize) {
        use crate::faction::{Mood, Standing};
        if self.crew_regard(g) < 0 || self.crew_reaction(g) < 0 {
            return;
        }
        let friend = self.crew_regard(g) >= i32::from(RULES.trusted);
        let gang = &mut self.gangs[g];
        gang.standing = if friend {
            Standing::Friends
        } else {
            Standing::Truce
        };
        gang.mood = Some(if friend { Mood::Friendly } else { Mood::Wary });
        gang.read = true;
    }

    pub(crate) fn crew_greeting(&self, g: usize, line: &str) -> String {
        match self
            .crew_member(g, self.gangs[g].leader)
            .and_then(Member::reason)
        {
            Some(memory) => format!("{memory} {line}"),
            None => line.to_owned(),
        }
    }

    fn imprint(
        &mut self,
        g: usize,
        focus: Option<ActorId>,
        delta: i8,
        memory: Memory,
        events: &mut Vec<Event>,
    ) {
        let Some(p) = self.crews.parties.get(&g) else {
            return;
        };
        let leader = self.gangs[g].leader;
        let mut line = None;
        for (&id, &i) in &p.places {
            if !self.actors[id.0 as usize].alive {
                continue;
            }
            let m = &mut self.crews.rolls.get_mut(&p.rival).unwrap()[i];
            if m.state != Place::Active {
                continue;
            }
            // A witness remembers the deed. The person directly concerned
            // has the stronger reason to change how they treat the looter.
            if focus.is_none() || focus == Some(id) {
                m.recollect(delta, memory);
            } else {
                let witness = match memory {
                    Memory::Helped => Memory::SawHelp,
                    Memory::Rescued => Memory::SawRescue,
                    other => other,
                };
                m.recollect(delta.signum(), witness);
            }
            if focus.unwrap_or(leader) == id {
                line = m.reason();
            }
        }
        if let Some(line) = line {
            events.push(Event::Message(line));
        }
    }

    pub(crate) fn remember_crew(&mut self, g: usize, delta: i8, events: &mut Vec<Event>) {
        self.imprint(
            g,
            None,
            delta,
            if delta > 0 {
                Memory::Partner
            } else {
                Memory::Wronged
            },
            events,
        );
    }

    pub(crate) fn crew_paid(&mut self, g: usize, events: &mut Vec<Event>) {
        self.imprint(g, None, RULES.grateful, Memory::Paid, events)
    }

    pub(crate) fn crew_threatened(&mut self, g: usize, events: &mut Vec<Event>) {
        self.imprint(g, None, RULES.threatened, Memory::Threatened, events)
    }

    pub(crate) fn crew_assault(&mut self, g: usize, id: ActorId, events: &mut Vec<Event>) {
        self.imprint(g, Some(id), RULES.attacked, Memory::Attacked, events)
    }

    pub(crate) fn crew_betrayal(&mut self, g: usize, id: ActorId, events: &mut Vec<Event>) {
        self.imprint(g, Some(id), RULES.betrayed, Memory::Betrayed, events)
    }

    pub(crate) fn crew_healed(&mut self, g: usize, won: bool, events: &mut Vec<Event>) {
        let id = self
            .gang_alive(g)
            .into_iter()
            .find(|id| self.actor(*id).name == self.gangs[g].hurt_name);
        let (amount, reason) = if won {
            (RULES.healed, Memory::Helped)
        } else {
            (RULES.grateful, Memory::Tried)
        };
        self.imprint(g, id, amount, reason, events)
    }

    pub(crate) fn crew_rescued(&mut self, g: usize, id: ActorId, events: &mut Vec<Event>) {
        self.imprint(g, Some(id), RULES.rescue, Memory::Rescued, events)
    }

    pub(crate) fn crew_death(
        &mut self,
        g: usize,
        id: ActorId,
        looter: bool,
        events: &mut Vec<Event>,
    ) {
        let Some(p) = self.crews.parties.get(&g) else {
            return;
        };
        let Some(&i) = p.places.get(&id) else { return };
        let r = p.rival;
        let m = &mut self.crews.rolls.get_mut(&r).unwrap()[i];
        if m.state != Place::Active {
            return;
        }
        m.state = Place::Dead;
        self.rivals[r].members = self.rivals[r].members.saturating_sub(1);
        if looter || self.is_visible(self.actor(id).pos) {
            self.roll_message(&WORDS.died, r, i, events);
        }
        if looter {
            self.imprint(g, None, RULES.slain, Memory::Bereaved, events);
        }
    }

    fn roll_message(&self, template: &str, r: usize, i: usize, events: &mut Vec<Event>) {
        let m = &self.crews.rolls[&r][i];
        events.push(Event::Message(
            template
                .replace("{name}", &m.name)
                .replace("{crew}", &self.rivals[r].name),
        ));
    }

    pub(crate) fn crew_home(&mut self, g: usize, events: &mut Vec<Event>) {
        let Some(p) = self.crews.parties.remove(&g) else {
            return;
        };
        let r = p.rival;
        if self.ensure_leader(r) {
            let i = self.crews.rolls[&r]
                .iter()
                .position(|m| m.name == self.rivals[r].leader)
                .unwrap();
            self.roll_message(&WORDS.inherits, r, i, events);
        }
    }

    /// Only the unplanned parties remain once the announced expeditions
    /// are home. Some of a crew may have stayed behind, and escaping
    /// deactivates actors too. Only recorded losses reduce the roll.
    pub(crate) fn finish_roaming_crews(&mut self, events: &mut Vec<Event>) -> Vec<usize> {
        let mut worked = Vec::new();
        for g in self.crews.parties.keys().copied().collect::<Vec<_>>() {
            let r = self.crews.parties[&g].rival;
            worked.push(r);
            self.rivals[r].lost = self.rivals[r].members < 2;
            if !self.rivals[r].lost {
                self.rivals[r].haul += self.gangs[g].haul;
            }
            for id in self.gang_alive(g) {
                self.actor_mut(id).alive = false;
            }
            if self.talking == Some(g) {
                self.talking = None;
                self.hailed = None;
            }
            self.crew_home(g, events);
            self.gangs[g].members.clear();
            self.gangs[g].goal = None;
        }
        worked
    }

    fn regular_place(&self, route: usize) -> Option<(usize, usize)> {
        if (MUSTER..1 << 24).contains(&route) {
            let index = route - MUSTER;
            let (r, _) = self.crews.leaving?;
            return self.crews.rolls[&r].get(index).map(|_| (r, index));
        }
        let slot = crate::wanderers::first_field_member(route)?;
        self.crews.rolls.iter().find_map(|(&r, roll)| {
            roll.iter()
                .position(|m| m.regular == Some(slot))
                .map(|i| (r, i))
        })
    }

    // At camp a stray who vanished and one who walked away safely
    // both leave the hiring list. Record the distinction before then.
    pub(crate) fn missing_crew_hand(&mut self, h: usize) {
        let hand = &self.hire.hands[h];
        if !hand.stray {
            return;
        }
        for member in self.crews.rolls.values_mut().flatten() {
            if member.state == Place::Hired(h) && member.name == hand.name {
                member.state = Place::Missing;
            }
        }
        if let Some(slot) = STARTER_NAMES
            .iter()
            .position(|key| text().term(key) == hand.name)
        {
            self.crews.missing_regulars.insert(slot);
        }
    }

    pub(crate) fn crew_hire(
        &mut self,
        who: Partner,
        id: ActorId,
        h: usize,
        events: &mut Vec<Event>,
    ) {
        let member = match who {
            Partner::Walker(_, route) => self.regular_place(route),
            Partner::Crew(g) => self
                .crews
                .parties
                .get(&g)
                .and_then(|p| p.places.get(&id).map(|i| (p.rival, *i))),
        };
        let Some((r, i)) = member else {
            if let Partner::Walker(_, route) = who {
                if let Some(slot) = crate::wanderers::first_field_member(route) {
                    self.crews.early.insert(slot, Memory::Signed);
                }
            }
            return;
        };
        let m = &mut self.crews.rolls.get_mut(&r).unwrap()[i];
        if m.state != Place::Active {
            return;
        }
        m.state = Place::Hired(h);
        m.recollect(RULES.grateful, Memory::Signed);
        self.rivals[r].members = self.rivals[r].members.saturating_sub(1);
        if self.ensure_leader(r) {
            let crew = &self.rivals[r];
            events.push(Event::Message(
                WORDS
                    .inherits
                    .replace("{name}", &crew.leader)
                    .replace("{crew}", &crew.name),
            ));
        }
    }

    pub(crate) fn regular_dug(&mut self, route: usize) {
        if let Some((r, _)) = self.regular_place(route) {
            self.crews.working.insert(r);
        }
    }

    pub(crate) fn regulars_at_work(&self, r: usize) -> bool {
        self.crews.working.contains(&r)
    }

    pub(crate) fn finish_regulars(&mut self) -> impl Iterator<Item = usize> + use<> {
        std::mem::take(&mut self.crews.working).into_iter()
    }

    pub(crate) fn crew_hauling(&mut self, route: usize) {
        if let Some((r, i)) = self.regular_place(route) {
            self.crews.rolls.get_mut(&r).unwrap()[i].recollect(RULES.grateful, Memory::Hauled);
        } else if let Some(slot) = crate::wanderers::first_field_member(route) {
            self.crews.early.insert(slot, Memory::Hauled);
        }
    }

    /// The camp can also lose people on unseen digs. Reconcile at both
    /// ends of the restock. A lost crew never supplies replacement actors.
    pub(crate) fn reconcile_crews(&mut self, events: &mut Vec<Event>) {
        for r in 0..self.rivals.len() {
            self.enrol_rival(r, false);
            if self.crews.parties.values().any(|p| p.rival == r) {
                continue;
            }
            let mut active = self.crews.rolls[&r]
                .iter()
                .filter(|m| m.state == Place::Active)
                .count();
            let wanted = if self.rivals[r].lost {
                0
            } else {
                usize::from(self.rivals[r].members)
            };
            if active > wanted {
                for i in (0..self.crews.rolls[&r].len()).rev() {
                    let m = &mut self.crews.rolls.get_mut(&r).unwrap()[i];
                    if m.state == Place::Active && active > wanted {
                        m.state = Place::Missing;
                        active -= 1;
                    }
                }
            }
            while active < wanted {
                let i = self.crews.rolls[&r].len();
                let mut m = self.new_member(r, i, false);
                m.state = Place::Active;
                self.crews.rolls.get_mut(&r).unwrap().push(m);
                self.roll_message(&WORDS.joins, r, i, events);
                active += 1;
            }
            for i in 0..self.crews.rolls[&r].len() {
                let m = &mut self.crews.rolls.get_mut(&r).unwrap()[i];
                let Place::Hired(h) = m.state else { continue };
                let lot = self
                    .hire
                    .hands
                    .get(h)
                    .filter(|hand| hand.stray && hand.name == m.name)
                    .map(|hand| hand.lot);
                match lot {
                    Some(Lot::Dead) => m.state = Place::Dead,
                    Some(Lot::Lost) | None => m.state = Place::Missing,
                    Some(Lot::Gone | Lot::Roll) if self.rivals[r].lost => m.state = Place::Left,
                    Some(Lot::Gone | Lot::Roll) if !self.rivals[r].lost => {
                        m.state = Place::Active;
                        self.rivals[r].members += 1;
                        self.roll_message(&WORDS.returns, r, i, events);
                    }
                    _ => {}
                }
            }
            self.ensure_leader(r);
        }
    }

    /// Wandering looters below ground, outsiders and replacements all
    /// draw on the same ten places as the regulars and the marchers.
    pub(crate) fn open_crew_places(&self) -> usize {
        if !self.starter_field() {
            return usize::MAX;
        }
        let out = self
            .gangs
            .iter()
            .filter(|g| g.band == Band::Looters)
            .flat_map(|g| g.members.iter())
            .filter(|&&id| self.actor(id).alive)
            .count();
        STARTER_NAMES.len().saturating_sub(out)
    }

    pub(crate) fn walking_with_crew(&self, route: usize) -> bool {
        if !self.starter_field() {
            return false;
        }
        if crate::wanderers::first_field_member(route)
            .is_some_and(|i| self.crews.missing_regulars.contains(&i))
        {
            return true;
        }
        if let Some((r, i)) = self.regular_place(route) {
            if !matches!(self.crews.rolls[&r][i].state, Place::Active | Place::Left)
                || self
                    .crews
                    .parties
                    .values()
                    .any(|p| p.rival == r && p.places.values().any(|s| *s == i))
            {
                return true;
            }
        }
        let Some(slot) = crate::wanderers::first_field_member(route) else {
            return false;
        };
        let available = self.open_crew_places();
        if slot < available {
            return false;
        }
        let assigned_before = self
            .crews
            .parties
            .values()
            .flat_map(|p| {
                p.places
                    .values()
                    .filter_map(|&i| self.crews.rolls[&p.rival][i].regular)
            })
            .filter(|&i| i < slot)
            .count();
        slot.saturating_sub(assigned_before) >= available
    }

    pub(crate) fn departing_name(&self, route: usize) -> Option<&str> {
        if !self.at_camp() || !(MUSTER..1 << 24).contains(&route) {
            return None;
        }
        let (r, i) = self.regular_place(route)?;
        Some(&self.crews.rolls[&r][i].name)
    }

    pub(crate) fn crew_walker_line(&self, route: usize) -> Option<String> {
        let (r, i) = self.regular_place(route)?;
        let m = &self.crews.rolls[&r][i];
        let caption = if self.at_camp() {
            &WORDS.road
        } else {
            &WORDS.work
        };
        Some(
            caption
                .replace("{name}", &m.name)
                .replace("{crew}", &self.rivals[r].name),
        )
    }

    pub(crate) fn muster_at_camp(&mut self, events: &mut Vec<Event>) {
        self.crews.leaving = None;
        if self.region().is_none() || self.camp.gate.is_none() {
            return;
        }
        let visit = self.restocks.saturating_sub(1);
        if !visit.is_multiple_of(RULES.departure_interval) {
            return;
        }
        let mut candidates = self
            .rivals
            .iter()
            .enumerate()
            .filter(|(r, v)| {
                !v.lost
                    && v.members >= crate::raids::rules().minimum_party
                    && !self.raids.plans.contains_key(r)
                    && !self.rival_in_field(v)
            })
            .map(|(r, _)| r)
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return;
        }
        let offset = (visit / RULES.departure_interval) as usize % candidates.len();
        candidates.rotate_left(offset);
        let r = candidates[0];
        self.crews.leaving = Some((r, self.turn()));
        let v = &self.rivals[r];
        events.push(Event::Message(
            WORDS
                .depart
                .replace("{leader}", &v.leader)
                .replace("{crew}", &v.name),
        ));
    }

    pub(crate) fn set_out_together(&mut self, events: &mut Vec<Event>) {
        let Some((r, _)) = self.crews.leaving.take() else {
            return;
        };
        if self
            .rivals
            .get(r)
            .is_some_and(|crew| !crew.lost && crew.members >= crate::raids::rules().minimum_party)
            && !self.raids.plans.contains_key(&r)
        {
            self.start_procession(r, events);
        }
    }

    pub(crate) fn show_departure(&self, crowd: &mut Vec<CampWalker>) {
        let Some((r, start)) = self.crews.leaving else {
            return;
        };
        let Some(gate) = self.camp.gate else { return };
        static PATH: LazyLock<Vec<GridPos>> = LazyLock::new(|| {
            let map = &crate::data::data().camp;
            let gate = map
                .map
                .iter()
                .enumerate()
                .find_map(|(y, row)| row.find('>').map(|x| (x as i32 - 1, y as i32)));
            gate.map_or_else(Vec::new, |gate| {
                crate::camp_walkers::trip_path(RULES.from, gate)
            })
        });
        let step = (self.turn().saturating_sub(start) / RULES.pace) as usize;
        let people = self.crews.rolls[&r]
            .iter()
            .enumerate()
            .filter(|(_, m)| m.state == Place::Active);
        for (order, (i, m)) in people.enumerate() {
            let Some(n) = step.checked_sub(order * RULES.spacing) else {
                continue;
            };
            let Some(mut pos) = PATH.get(n).copied() else {
                continue;
            };
            pos.level = gate.level;
            if self.actor_at(pos).is_some()
                || !self.is_passable(pos)
                || crowd.iter().any(|w| w.pos == pos)
                || self
                    .current_level()
                    .cell(pos.x, pos.y)
                    .is_none_or(|c| c.has_entities())
            {
                continue;
            }
            crowd.push(CampWalker {
                route: MUSTER + i,
                pos,
                background: m.face,
                facing_right: PATH.get(n + 1).is_none_or(|next| next.x >= pos.x),
                activity: Activity::Walking,
            });
        }
    }

    /// Stage a return, then let the scripted game take the normal trail,
    /// choose a real offer and watch the same people walk away.
    pub fn qa_crew(&mut self, step: &str) -> (String, Option<crate::dialogue::Topic>) {
        if step == "return" {
            if !self.at_camp() {
                self.travel(&mut Vec::new());
            }
            if let Some((r, start)) = self.crews.leaving {
                self.time = (start + RULES.pace * (RULES.spacing as u64 * 4 + 1))
                    * crate::action::cost::WAIT as u64;
                let party = self.camp_walkers();
                if let Some(w) = party
                    .iter()
                    .find(|w| self.departing_name(w.route).is_some())
                {
                    let spot = crate::Dir8::ALL
                        .into_iter()
                        .map(|d| d.delta())
                        .map(|(x, y)| w.pos.offset(x, y))
                        .find(|&p| {
                            self.is_passable(p)
                                && self.actor_at(p).is_none()
                                && !party.iter().any(|a| a.pos == p)
                        });
                    if let Some(p) = spot {
                        self.player_mut().pos = p;
                    }
                    self.refresh_sight();
                    return (self.rivals[r].leader.clone(), None);
                }
            }
        }
        let Some(r) = self.marching_rival() else {
            return (String::new(), None);
        };
        let Some((&g, _)) = self.crews.parties.iter().find(|(_, p)| p.rival == r) else {
            return (String::new(), None);
        };
        let id = self.gangs[g].leader;
        let mut events = Vec::new();
        if step == "greet" {
            self.hail(id, &mut events);
        }
        let at = self.actor(id).pos;
        let status = format!(
            "{} at {},{},{} joint {}",
            self.actor(id).name,
            at.level,
            at.x,
            at.y,
            self.compact_with(g)
        );
        (
            status,
            events.into_iter().find_map(|e| {
                if let Event::Dialogue(t) = e {
                    Some(t)
                } else {
                    None
                }
            }),
        )
    }

    pub(crate) fn crew_pages(&self) -> impl Iterator<Item = (String, String)> + '_ {
        let journey = self
            .procession_note()
            .map(|line| (WORDS.journal.clone(), line));
        journey
            .into_iter()
            .chain(self.crews.rolls.iter().filter_map(|(&r, roll)| {
                let v = self.rivals.get(r)?;
                let state = if v.lost {
                    &WORDS.dispersed
                } else if self.rival_in_field(v) {
                    &WORDS.away
                } else {
                    &WORDS.ready
                };
                let title = WORDS
                    .roll
                    .replace("{crew}", &v.name)
                    .replace("{state}", state);
                let mut lines: Vec<String> = roll.iter().map(|m| m.summary(&v.leader)).collect();
                for member in roll.iter().filter(|m| m.state == Place::Active) {
                    if let Some(why) = member.reason() {
                        lines.push(why);
                    }
                }
                Some((title, lines.join("\n")))
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faction::{Mood, MOODS, REPUTE_SHIFT};

    fn company() -> (World, usize, usize) {
        let mut w = World::from_rows(
            &[
                "########################",
                "#......................#",
                "#@.....................#",
                "#......................#",
                "########################",
            ],
            Background::Thief,
            5,
        );
        w.no_wandering = true;
        let r = w.new_rival().unwrap();
        let g = w.spawn_gang(GridPos::new(1, 10, 2), 3).unwrap();
        assert_eq!(w.crew_slot(g), Some(r));
        (w, r, g)
    }

    #[test]
    fn shared_departures_rotate_crews_with_time_to_resupply() {
        let b = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", b.character(), Some(b), &mut |_| {});
        w.new_rival().unwrap();
        w.new_rival().unwrap();
        let mut events = Vec::new();
        let interval = RULES.departure_interval;
        for visit in 1..=2 * interval + 1 {
            w.restocks = visit;
            w.muster_at_camp(&mut events);
            let expected = match visit {
                1 => Some(0),
                n if n == interval + 1 => Some(1),
                n if n == 2 * interval + 1 => Some(0),
                _ => None,
            };
            assert_eq!(w.crews.leaving.map(|(r, _)| r), expected);
        }
    }

    #[test]
    fn the_same_regular_remembers_the_first_dig_and_walks_out_only_once() {
        let b = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", b.character(), Some(b), &mut |_| {});
        // The camp visit is in the high bits of an actual field route.
        let route = 0x0200_1004;
        let name = w.walker_name(route);
        w.crew_hauling(route);
        let r = w.new_rival().unwrap();
        assert_eq!(w.rivals[r].leader, name);
        assert!(w.crews.early.is_empty());
        assert!(w.start_procession(r, &mut Vec::new()));
        let g = *w.crews.parties.keys().next().unwrap();
        let leader = w.gangs[g].leader;
        assert_eq!(w.actor(leader).name, name);
        assert_eq!(w.crew_face(g), class_of(route));
        assert_eq!(w.crew_background(leader), Some(class_of(route)));
        assert_eq!(w.crew_regard(g), 1);
        assert!(w.walking_with_crew(route));
        assert!(w.crew_greeting(g, "").contains(&WORDS.hauled));
        let before = postcard::to_allocvec(&w).unwrap();
        let pages = w.crew_pages().collect::<Vec<_>>();
        assert!(pages
            .iter()
            .any(|(_, p)| p.contains(&name) && p.contains(&WORDS.hauled)));
        assert_eq!(postcard::to_allocvec(&w).unwrap(), before);
        let trail = w.trailhead().unwrap();
        let spare = w.open_crew_places();
        let outsiders = w.spawn_gang(trail, 20).unwrap();
        assert!(w.gang_alive(outsiders).len() <= spare);
        let free = (0x0200_1000..=0x0200_1fff)
            .filter(|&s| {
                crate::wanderers::first_field_member(s).is_some() && !w.walking_with_crew(s)
            })
            .count();
        assert_eq!(free, w.open_crew_places());
        for id in w.gang_alive(outsiders) {
            w.actor_mut(id).alive = false;
        }
        w.finish_procession(&mut Vec::new());
        assert!(!w.walking_with_crew(route));
        w.regular_dug(route);
        assert!(w.regulars_at_work(r));
        assert!(w.some_rival().is_none());
        assert_eq!(w.finish_regulars().collect::<Vec<_>>(), [r]);
        assert!(!w.regulars_at_work(r));
    }

    #[test]
    fn a_fallen_leader_stays_dead_and_the_successor_keeps_their_own_memory() {
        let (mut w, r, g) = company();
        let mut events = Vec::new();
        let old = w.gangs[g].leader;
        let next = w.gang_alive(g)[1];
        let face = w.crew_member(g, next).unwrap().face;
        let successor = w.actor(next).name.clone();
        let lost = w.actor(old).name.clone();
        w.crew_healed(g, true, &mut events);
        assert_eq!(w.crew_member(g, next).unwrap().bond, 2);
        assert_eq!(w.crew_regard(g), 1);
        w.actor_mut(old).alive = false;
        w.gang_morale(old, true, false, &mut events);
        w.finish_roaming_crews(&mut events);
        assert_eq!(w.rivals[r].leader, successor);
        w.rivals[r].members += 1;
        w.reconcile_crews(&mut events);
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        let roll = &w.crews.rolls[&r];
        assert_eq!(roll[0].state, Place::Dead);
        assert_eq!(roll[0].name, lost);
        let new = roll.last().unwrap();
        assert!(new.replacement && new.name != lost && new.bond == 0 && new.memory.is_none());
        let again = w.spawn_gang(GridPos::new(1, 10, 2), 3).unwrap();
        assert_ne!(again, g);
        assert_eq!(w.crew_face(again), face);
        assert_eq!(w.crew_regard(again), 2);
        assert_eq!(w.gangs[again].leader_name, successor);
        assert!(w
            .gang_alive(again)
            .iter()
            .all(|&id| w.actor(id).name != lost));
    }

    #[test]
    fn a_grudge_changes_the_odds_for_the_right_crew_and_stays_bounded() {
        let (mut w, _, g) = company();
        w.new_rival().unwrap();
        let other = w.spawn_gang(GridPos::new(1, 19, 2), 3).unwrap();
        let id = w.gangs[g].leader;
        let mut events = Vec::new();
        let table = |w: &World| {
            MOODS.map(|(m, _)| {
                (1..=100)
                    .filter(|n| {
                        Mood::from_roll((n + w.crew_reaction(g) * REPUTE_SHIFT).clamp(1, 100)) == m
                    })
                    .count()
            })
        };
        assert_eq!(table(&w), [15, 25, 40, 5, 15]);
        w.crew_rescued(g, id, &mut events);
        assert_eq!(table(&w), [0, 20, 40, 5, 35]);
        w.crew_betrayal(g, id, &mut events);
        w.crew_threatened(g, &mut events);
        w.crew_assault(g, id, &mut events);
        assert_eq!(table(&w), [35, 25, 40, 0, 0]);
        for _ in 0..5 {
            w.crew_betrayal(g, id, &mut events);
        }
        assert_eq!(w.crew_regard(g), -3);
        assert!(w.crew_greeting(g, "").contains(&WORDS.betrayed));
        assert_eq!(w.crew_regard(other), 0);
        assert_eq!(w.repute(), 0);
    }

    #[test]
    fn signing_away_and_returning_preserves_the_original_person() {
        let (mut w, r, g) = company();
        let mut events = Vec::new();
        let leader = w.gangs[g].leader;
        let name = w.actor(leader).name.clone();
        let count = w.rivals[r].members;
        w.gangs[g].members.retain(|&id| id != leader);
        let next = w.gang_alive(g)[0];
        w.pass_lantern(g, next);
        let h = w.sign_burglar(
            leader,
            name.clone(),
            crate::hire::Trade::Digger,
            0,
            &mut events,
        );
        w.crew_hire(Partner::Crew(g), leader, h, &mut events);
        assert_eq!(w.crews.rolls[&r][0].state, Place::Hired(h));
        assert_ne!(w.rivals[r].leader, name);
        assert_eq!(w.rivals[r].members, count - 1);
        w.finish_roaming_crews(&mut events);
        let mut missing: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        missing.hire.hands[h].lot = Lot::Lost;
        missing.hired_travel(true, &missing.company_voices(), &mut events);
        missing.reconcile_crews(&mut events);
        assert_eq!(missing.crews.rolls[&r][0].state, Place::Missing);
        assert_eq!(missing.rivals[r].members, count - 1);
        w.hired_travel(true, &w.company_voices(), &mut events);
        w.reconcile_crews(&mut events);
        let m = &w.crews.rolls[&r][0];
        assert_eq!(m.name, name);
        assert_eq!(m.memory, Some(Memory::Signed));
        assert_eq!(m.state, Place::Active);
        assert_eq!(w.rivals[r].members, count);
    }

    #[test]
    fn a_roaming_party_cannot_be_paid_twice_or_mistaken_for_the_dead() {
        let (mut w, r, g) = company();
        let count = w.rivals[r].members;
        assert!(w.some_rival().is_none());
        w.gangs[g].haul = 71;
        for id in w.gang_alive(g) {
            w.actor_mut(id).alive = false;
        }
        assert_eq!(w.finish_roaming_crews(&mut Vec::new()), [r]);
        assert!(w.finish_roaming_crews(&mut Vec::new()).is_empty());
        assert!(!w.rivals[r].lost);
        assert_eq!(w.rivals[r].haul, 71);
        assert_eq!(w.rivals[r].members, count);
        assert_eq!(w.some_rival(), Some(r));
    }

    #[test]
    fn losing_people_offscreen_leaves_a_record_and_a_new_face() {
        let (mut w, r, _) = company();
        let mut events = Vec::new();
        w.finish_roaming_crews(&mut events);
        let size = w.crews.rolls[&r].len();
        w.rivals[r].members -= 1;
        w.reconcile_crews(&mut events);
        assert_eq!(w.crews.rolls[&r][size - 1].state, Place::Missing);
        w.rivals[r].members += 1;
        w.reconcile_crews(&mut events);
        let roll = &w.crews.rolls[&r];
        assert_eq!(roll.len(), size + 1);
        assert_ne!(roll[size - 1].name, roll[size].name);
        assert!(roll[size].replacement);
    }
}
