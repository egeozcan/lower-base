use serde::Serialize;

#[path = "ai.rs"]
mod ai;
#[cfg(any(test, feature = "ai-bench"))]
#[path = "ai_benchmark.rs"]
pub mod ai_benchmark;
#[cfg(any(test, feature = "ai-bench"))]
#[path = "balance_benchmark.rs"]
pub mod balance_benchmark;
#[cfg(any(test, feature = "ai-bench"))]
#[path = "defense_benchmark.rs"]
pub mod defense_benchmark;
#[cfg(any(test, feature = "ai-bench"))]
#[path = "depot_benchmark.rs"]
pub mod depot_benchmark;
#[path = "demolition.rs"]
mod demolition;
#[cfg(test)]
#[path = "emplacement_tests.rs"]
mod emplacement_tests;
#[cfg(test)]
#[path = "ore_depot_tests.rs"]
mod ore_depot_tests;
#[path = "navigation.rs"]
mod navigation;
#[cfg(any(test, feature = "ai-bench"))]
#[path = "standard_benchmark.rs"]
pub mod standard_benchmark;
#[cfg(test)]
#[path = "standard_tests.rs"]
mod standard_tests;
#[cfg(any(test, feature = "ai-bench"))]
#[path = "stock_hard.rs"]
mod stock_hard;
#[cfg(any(test, feature = "ai-bench"))]
#[path = "traffic_benchmark.rs"]
pub mod traffic_benchmark;
#[cfg(any(test, feature = "ai-bench"))]
#[path = "truck_benchmark.rs"]
pub mod truck_benchmark;

const FIELD_EDGE: f32 = 17.0;
const QUEUE_LIMIT: usize = 9;
const COLLECTOR_CAPACITY: f32 = 100.0;
const MINING_RATE: f32 = 25.0;
const STARTING_CREDITS: f32 = 500.0;
const PASSIVE_INCOME: f32 = 24.0;
// Standard matches start from a lone command center: enough credits for a
// refinery and one production building, and a small trickle so a side whose
// economy was wiped out is never permanently stuck.
const STANDARD_STARTING_CREDITS: f32 = 1500.0;
const STANDARD_PASSIVE_INCOME: f32 = 5.0;
const CREDIT_CAP: f32 = 2000.0;
const EMPLACEMENT_COST: f32 = 200.0;
const EMPLACEMENT_BUILD_TIME: f32 = 8.0;
const EMPLACEMENT_HEALTH: f32 = 450.0;
const EMPLACEMENT_RANGE: f32 = 22.0;
const EMPLACEMENT_INTERVAL: f32 = 1.6;
// Traverse speed in radians per second.
const EMPLACEMENT_TURN_RATE: f32 = 1.6;
// Shells hit infantry within this radius of the target for a share of damage.
const EMPLACEMENT_SPLASH_RADIUS: f32 = 2.5;
const EMPLACEMENT_SPLASH_SHARE: f32 = 0.5;
const ORE_DEPOT_COST: f32 = 220.0;
const ORE_DEPOT_BUILD_TIME: f32 = 10.0;
const ORE_DEPOT_HEALTH: f32 = 300.0;
const ORE_DEPOT_CAPACITY: f32 = 200.0;
const ORE_DEPOT_RATE: f32 = 12.5;
const ORE_DEPOT_UNLOAD_DURATION: f32 = 1.5;
const ORE_DEPOT_UNLOAD_REACH: f32 = 1.8;
// Command centers provide short-range point defense.
const COMMAND_RANGE: f32 = 11.0;
const COMMAND_DAMAGE: f32 = 18.0;
const COMMAND_INTERVAL: f32 = 1.0;
// A costly, fragile breaching tool: lethal to clustered infantry, but a tank
// survives a blast beyond close range and no full-health structure is one-shot.
const DEMOLITION_RADIUS: f32 = 7.0;
const DEMOLITION_DAMAGE: f32 = 450.0;
const DEMOLITION_CORE: f32 = 2.0;
// Damage slows every unit down: a Damaged unit has half its health or less
// and a Critical one a quarter or less. The health bar turns yellow and red
// at the same marks.
const DAMAGED_HEALTH: f32 = 0.5;
const DAMAGED_SPEED: f32 = 0.75;
const CRITICAL_HEALTH: f32 = 0.25;
const CRITICAL_SPEED: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Team {
    Player,
    Enemy,
}

impl Team {
    fn opponent(self) -> Self {
        match self {
            Self::Player => Self::Enemy,
            Self::Enemy => Self::Player,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    #[default]
    Medium,
    Hard,
}

impl Difficulty {
    pub fn parse(value: &str) -> Self {
        match value {
            "easy" => Self::Easy,
            "hard" => Self::Hard,
            _ => Self::Medium,
        }
    }

    fn decision_interval(self) -> f32 {
        match self {
            Self::Easy => 4.0,
            Self::Medium => 1.0,
            Self::Hard => 0.5,
        }
    }
}

/// The ruleset a match is played under. Independent of [`Difficulty`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GameMode {
    /// Full bases from the start, large passive income, only guns to construct.
    #[default]
    Deathmatch,
    /// A lone command center that constructs the rest of the base on sites.
    Standard,
}

impl GameMode {
    pub fn parse(value: &str) -> Self {
        match value {
            "standard" => Self::Standard,
            _ => Self::Deathmatch,
        }
    }

    fn starting_credits(self) -> f32 {
        match self {
            Self::Deathmatch => STARTING_CREDITS,
            Self::Standard => STANDARD_STARTING_CREDITS,
        }
    }

    fn passive_income(self) -> f32 {
        match self {
            Self::Deathmatch => PASSIVE_INCOME,
            Self::Standard => STANDARD_PASSIVE_INCOME,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UnitKind {
    Soldier,
    Rocket,
    Tank,
    Demolition,
    Collector,
}

impl UnitKind {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "soldier" => Some(Self::Soldier),
            "rocket" => Some(Self::Rocket),
            "tank" => Some(Self::Tank),
            "demolition" => Some(Self::Demolition),
            "collector" => Some(Self::Collector),
            _ => None,
        }
    }
    fn cost(self) -> f32 {
        match self {
            Self::Soldier => 60.0,
            Self::Rocket => 90.0,
            Self::Tank => 150.0,
            Self::Demolition => 250.0,
            Self::Collector => 200.0,
        }
    }
    fn build_time(self) -> f32 {
        match self {
            Self::Soldier => 2.0,
            Self::Rocket => 2.8,
            Self::Tank => 4.0,
            Self::Demolition => 6.0,
            Self::Collector => 5.0,
        }
    }
    fn health(self) -> f32 {
        match self {
            Self::Soldier => 100.0,
            Self::Rocket => 80.0,
            Self::Tank => 280.0,
            Self::Demolition => 140.0,
            Self::Collector => 220.0,
        }
    }
    fn speed(self) -> f32 {
        match self {
            Self::Soldier => 7.4,
            Self::Rocket => 6.6,
            Self::Tank => 5.6,
            Self::Demolition => 6.2,
            Self::Collector => 6.0,
        }
    }
    fn radius(self) -> f32 {
        match self {
            Self::Soldier | Self::Rocket => 0.7,
            Self::Tank => 1.45,
            Self::Demolition => 1.25,
            Self::Collector => 1.65,
        }
    }
    fn range(self) -> f32 {
        match self {
            Self::Soldier => 7.0,
            Self::Rocket => 10.0,
            Self::Tank => 10.5,
            Self::Demolition => 3.0,
            Self::Collector => 0.0,
        }
    }
    fn interval(self) -> f32 {
        match self {
            Self::Soldier => 0.7,
            Self::Rocket => 1.35,
            Self::Tank => 1.15,
            Self::Demolition => 1.0,
            Self::Collector => 1.0,
        }
    }
    fn damage(self, victim: Option<Self>) -> f32 {
        match (self, victim) {
            (Self::Soldier, Some(Self::Rocket)) => 19.0,
            (Self::Soldier, Some(Self::Tank)) => 5.0,
            (Self::Soldier, _) => 12.0,
            // Anti-armor damage must pay for the trooper's low health and
            // slightly shorter range, including at equal total army cost.
            (Self::Rocket, Some(Self::Tank)) => 78.0,
            (Self::Rocket, Some(Self::Collector)) => 52.0,
            // Rifles fire too late to stop a charging truck. It takes the first
            // volley of five rockets, or of rockets and tanks together.
            (Self::Rocket, Some(Self::Demolition)) => 30.0,
            (Self::Rocket, Some(Self::Soldier | Self::Rocket)) => 13.0,
            (Self::Rocket, None) => 36.0,
            (Self::Tank, Some(Self::Soldier)) => 34.0,
            (Self::Tank, Some(Self::Rocket)) => 18.0,
            (Self::Tank, _) => 28.0,
            (Self::Demolition | Self::Collector, _) => 0.0,
        }
    }
    fn production_building(self) -> BuildingKind {
        match self {
            Self::Tank | Self::Demolition | Self::Collector => BuildingKind::Factory,
            _ => BuildingKind::Barracks,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UnitState {
    Gather,
    Attack,
    Harvest,
    Garrison,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingKind {
    Command,
    Barracks,
    Factory,
    Refinery,
    Emplacement,
    OreDepot,
}

impl BuildingKind {
    /// Structures a command center constructs on their own site in Standard.
    pub const SITE_STRUCTURES: [Self; 3] = [Self::Refinery, Self::Barracks, Self::Factory];

    fn is_pad_structure(self) -> bool {
        matches!(self, Self::Emplacement | Self::OreDepot)
    }

    fn parse_pad(s: &str) -> Option<Self> {
        match s {
            "emplacement" => Some(Self::Emplacement),
            "ore_depot" => Some(Self::OreDepot),
            _ => None,
        }
    }

    fn parse_structure(s: &str) -> Option<Self> {
        match s {
            "barracks" => Some(Self::Barracks),
            "factory" => Some(Self::Factory),
            "refinery" => Some(Self::Refinery),
            _ => None,
        }
    }
    fn health(self) -> f32 {
        match self {
            Self::Command => 1400.0,
            Self::Barracks => 800.0,
            Self::Factory => 1000.0,
            Self::Refinery => 900.0,
            Self::Emplacement => EMPLACEMENT_HEALTH,
            Self::OreDepot => ORE_DEPOT_HEALTH,
        }
    }
    /// Construction price; a refinery includes its free collector.
    fn cost(self) -> f32 {
        match self {
            Self::Barracks => 400.0,
            Self::Refinery => 600.0,
            Self::Factory => 800.0,
            Self::Emplacement => EMPLACEMENT_COST,
            Self::OreDepot => ORE_DEPOT_COST,
            Self::Command => f32::INFINITY,
        }
    }
    fn build_time(self) -> f32 {
        match self {
            Self::Barracks => 15.0,
            Self::Refinery => 20.0,
            Self::Factory => 25.0,
            Self::Emplacement => EMPLACEMENT_BUILD_TIME,
            Self::OreDepot => ORE_DEPOT_BUILD_TIME,
            Self::Command => f32::INFINITY,
        }
    }
    /// The fixed spot of each base building, also its site in Standard.
    fn home(self, team: Team) -> (f32, f32) {
        let z = if team == Team::Player { 43.0 } else { -43.0 };
        match self {
            Self::Barracks => (-10.0, z),
            Self::Factory => (10.0, z),
            Self::Refinery => (0.0, z.signum() * 50.0),
            Self::Command | Self::Emplacement | Self::OreDepot => (0.0, z),
        }
    }
}

/// A fixed, marked spot where one specific structure can be constructed.
#[derive(Clone, Copy, Serialize)]
pub struct Site {
    pub team: Team,
    pub kind: BuildingKind,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Serialize)]
pub struct DefenseSlot {
    pub team: Team,
    pub slot: usize,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Serialize)]
pub struct OreDeposit {
    pub id: u32,
    pub x: f32,
    pub z: f32,
    pub amount: f32,
    pub max_amount: f32,
}

#[derive(Clone, Serialize)]
pub struct Unit {
    pub id: u32,
    pub team: Team,
    pub kind: UnitKind,
    pub x: f32,
    pub z: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub state: UnitState,
    pub cargo: f32,
    pub returning: bool,
    // Zero while driving/mining; advances to one while parked for delivery.
    pub unload_progress: f32,
    pub garrison: Option<u32>,
    #[serde(skip)]
    cooldown: f32,
    #[serde(skip)]
    detonated: bool,
    #[serde(skip)]
    fuse: demolition::Fuse,
    #[serde(skip)]
    navigation: navigation::Navigation,
    // The ore deposit a collector works, by id, until it runs out or the
    // collector finds a better one after a delivery.
    #[serde(skip)]
    deposit: Option<u32>,
    #[serde(skip)]
    unload_target: Option<u32>,
    #[serde(skip)]
    rally_x: f32,
    #[serde(skip)]
    rally_z: f32,
    #[serde(skip)]
    triaged: bool,
}

impl Unit {
    fn on_field(&self) -> bool {
        self.hp > 0.0 && self.state != UnitState::Garrison
    }
    /// Movement speed at the unit's present health.
    fn speed(&self) -> f32 {
        let health = self.hp / self.max_hp;
        self.kind.speed()
            * if health <= CRITICAL_HEALTH {
                CRITICAL_SPEED
            } else if health <= DAMAGED_HEALTH {
                DAMAGED_SPEED
            } else {
                1.0
            }
    }
}

#[derive(Clone, Serialize)]
pub struct Building {
    pub id: u32,
    pub team: Team,
    pub kind: BuildingKind,
    pub x: f32,
    pub z: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub defense_slot: Option<usize>,
    pub construction_remaining: f32,
    /// Total construction time, for progress displays; zero for starting buildings.
    pub construction_time: f32,
    pub facing: f32,
    pub stored_ore: f32,
    #[serde(skip)]
    cooldown: f32,
}

impl Building {
    /// Conveyor throughput in credits per second, slowed permanently by Battle Damage.
    pub(super) fn conveyor_rate(&self) -> f32 {
        if self.kind != BuildingKind::OreDepot
            || self.hp <= 0.0
            || self.construction_remaining > 0.0
        {
            return 0.0;
        }
        let health = self.hp / self.max_hp;
        ORE_DEPOT_RATE
            * if health <= CRITICAL_HEALTH {
                CRITICAL_SPEED
            } else if health <= DAMAGED_HEALTH {
                DAMAGED_SPEED
            } else {
                1.0
            }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Gather,
    Attack,
    Retreat,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Playing,
    Victory,
    Defeat,
}

#[derive(Clone, Serialize)]
pub struct CombatShot {
    pub id: u32,
    pub time: f32,
    pub source_id: u32,
    pub source_is_unit: bool,
    // What the shot was aimed at, so hits can be shown on the right model.
    pub target_id: u32,
    pub target_is_unit: bool,
    pub kind: UnitKind,
    pub source_y: f32,
    pub target_y: f32,
    pub x: f32,
    pub z: f32,
    pub target_x: f32,
    pub target_z: f32,
}

#[derive(Clone, Serialize)]
pub struct Explosion {
    pub id: u32,
    pub time: f32,
    pub x: f32,
    pub z: f32,
    pub radius: f32,
}

#[derive(Serialize)]
pub struct Game {
    pub time: f32,
    pub demo: bool,
    pub difficulty: Difficulty,
    pub game_mode: GameMode,
    pub credits: f32,
    pub mode: Mode,
    pub enemy_mode: Mode,
    pub outcome: Outcome,
    pub units: Vec<Unit>,
    pub buildings: Vec<Building>,
    pub defense_slots: Vec<DefenseSlot>,
    pub sites: Vec<Site>,
    pub ore: Vec<OreDeposit>,
    pub barracks_queue: Vec<UnitKind>,
    pub factory_queue: Vec<UnitKind>,
    pub barracks_progress: f32,
    pub factory_progress: f32,
    pub ai_status: String,
    pub player_kills: u32,
    pub enemy_kills: u32,
    pub shots: Vec<CombatShot>,
    pub explosions: Vec<Explosion>,
    #[serde(skip)]
    next_shot_id: u32,
    #[serde(skip)]
    next_id: u32,
    #[serde(skip)]
    enemy_barracks_queue: Vec<UnitKind>,
    #[serde(skip)]
    enemy_factory_queue: Vec<UnitKind>,
    #[serde(skip)]
    enemy_barracks_progress: f32,
    #[serde(skip)]
    enemy_factory_progress: f32,
    #[serde(skip)]
    ai_decision_timer: f32,
    #[serde(skip)]
    ai_wave_timer: f32,
    #[serde(skip)]
    demo_wave_timer: f32,
    #[serde(skip)]
    ai_credits: f32,
    #[serde(skip)]
    hard_commanders: [ai::HardCommander; 2],
    #[cfg(any(test, feature = "ai-bench"))]
    #[serde(skip)]
    pub(super) allow_ai_ore_depots: [bool; 2],
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}
impl Game {
    #[cfg(feature = "dev-debug")]
    pub(crate) fn debug_snapshot(&self) -> String {
        #[derive(Serialize)]
        struct DebugSnapshot<'a> {
            state: &'a Game,
            internal: serde_json::Value,
        }
        serde_json::to_string(&DebugSnapshot {
            state: self,
            internal: serde_json::json!({
                "version": env!("CARGO_PKG_VERSION"),
                "enemy_credits": self.ai_credits,
                "enemy_barracks_queue": self.enemy_barracks_queue,
                "enemy_factory_queue": self.enemy_factory_queue,
                "enemy_barracks_progress": self.enemy_barracks_progress,
                "enemy_factory_progress": self.enemy_factory_progress,
                "decision_timer": self.ai_decision_timer,
                "wave_timers": [self.demo_wave_timer, self.ai_wave_timer],
                "commanders": self.hard_commanders,
            }),
        })
        .expect("debug state should always serialize")
    }

    pub fn new() -> Self {
        Self::with_seed(1941)
    }
    pub fn with_seed(seed: u32) -> Self {
        Self::with_difficulty(seed, Difficulty::Medium)
    }
    pub fn with_difficulty(seed: u32, difficulty: Difficulty) -> Self {
        Self::with_options(seed, difficulty, GameMode::Deathmatch)
    }
    pub fn with_options(seed: u32, difficulty: Difficulty, game_mode: GameMode) -> Self {
        let mut g = Self {
            time: 0.0,
            demo: false,
            difficulty,
            game_mode,
            credits: game_mode.starting_credits(),
            mode: Mode::Gather,
            enemy_mode: Mode::Gather,
            outcome: Outcome::Playing,
            units: Vec::new(),
            buildings: Vec::new(),
            defense_slots: [Team::Player, Team::Enemy]
                .into_iter()
                .flat_map(|team| {
                    [-7.0, 7.0]
                        .into_iter()
                        .enumerate()
                        .map(move |(slot, x)| DefenseSlot {
                            team,
                            slot,
                            x,
                            z: if team == Team::Player { 34.0 } else { -34.0 },
                        })
                })
                .collect(),
            sites: Vec::new(),
            ore: Vec::new(),
            barracks_queue: vec![],
            factory_queue: vec![],
            barracks_progress: 0.0,
            factory_progress: 0.0,
            ai_status: "ASSESSING YOUR FORCES".into(),
            player_kills: 0,
            enemy_kills: 0,
            shots: Vec::new(),
            explosions: Vec::new(),
            next_shot_id: 1,
            next_id: 1,
            enemy_barracks_queue: vec![],
            enemy_factory_queue: vec![],
            enemy_barracks_progress: 0.0,
            enemy_factory_progress: 0.0,
            ai_decision_timer: 0.0,
            ai_wave_timer: 7.0,
            demo_wave_timer: 7.0,
            ai_credits: game_mode.starting_credits(),
            hard_commanders: [
                ai::HardCommander::new(seed ^ 0xa341316c),
                ai::HardCommander::new(seed ^ 0xc8013ea4),
            ],
            #[cfg(any(test, feature = "ai-bench"))]
            allow_ai_ore_depots: [true, true],
        };
        for team in [Team::Player, Team::Enemy] {
            let (x, z) = BuildingKind::Command.home(team);
            g.add_building(
                team,
                BuildingKind::Command,
                x,
                z,
                BuildingKind::Command.health(),
            );
            if game_mode == GameMode::Standard {
                for kind in BuildingKind::SITE_STRUCTURES {
                    let (x, z) = kind.home(team);
                    g.sites.push(Site { team, kind, x, z });
                }
                continue;
            }
            for kind in BuildingKind::SITE_STRUCTURES {
                let (x, z) = kind.home(team);
                g.add_building(team, kind, x, z, kind.health());
            }
            for kind in [
                UnitKind::Soldier,
                UnitKind::Soldier,
                UnitKind::Soldier,
                UnitKind::Tank,
            ] {
                g.spawn(team, kind);
            }
        }
        g.generate_ore(seed);
        g
    }
    pub fn demo_with_seed(seed: u32) -> Self {
        Self::demo_with_difficulty(seed, Difficulty::Medium)
    }
    pub fn demo_with_difficulty(seed: u32, difficulty: Difficulty) -> Self {
        Self::demo_with_options(seed, difficulty, GameMode::Deathmatch)
    }
    pub fn demo_with_options(seed: u32, difficulty: Difficulty, game_mode: GameMode) -> Self {
        let mut game = Self::with_options(seed, difficulty, game_mode);
        game.demo = true;
        game.credits = game.ai_credits;
        game
    }

    fn generate_ore(&mut self, mut seed: u32) {
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as f64 / 4294967296.0) as f32
        };
        // Three bands, on both flanks, guarantee accessible starting ore and
        // contested deposits. Mirror each deposit across the midline, like the
        // bases and steering, so both sides face exactly the same map.
        for band in 0..3 {
            for side in [-1.0, 1.0] {
                let x = side * (9.0 + random() * 5.0);
                let z = 7.0 + band as f32 * 10.0 + random() * 4.0;
                let amount = 1400.0 + (random() * 800.0).floor();
                for (x, z) in [(x, z), (x, -z)] {
                    let id = self.id();
                    self.ore.push(OreDeposit {
                        id,
                        x,
                        z,
                        amount,
                        max_amount: amount,
                    });
                }
            }
        }
    }
    fn id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    fn add_building(&mut self, team: Team, kind: BuildingKind, x: f32, z: f32, hp: f32) {
        let id = self.id();
        self.buildings.push(Building {
            id,
            team,
            kind,
            x,
            z,
            hp,
            max_hp: hp,
            defense_slot: None,
            construction_remaining: 0.0,
            construction_time: 0.0,
            facing: if team == Team::Player {
                0.0
            } else {
                std::f32::consts::PI
            },
            stored_ore: 0.0,
            cooldown: 0.0,
        });
    }
    /// Fixed pads are terrain, not targets. A purchased pad structure is a normal,
    /// destructible building from the moment construction starts.
    pub fn build_emplacement(&mut self, slot: usize) {
        if !self.demo {
            self.build_pad_for(Team::Player, BuildingKind::Emplacement, Some(slot));
        }
    }

    pub fn build_pad(&mut self, kind: &str) {
        if self.demo {
            return;
        }
        if let Some(kind) = BuildingKind::parse_pad(kind) {
            self.build_pad_for(Team::Player, kind, None);
        }
    }

    fn build_emplacement_for(&mut self, team: Team, slot: usize) -> bool {
        self.build_pad_for(team, BuildingKind::Emplacement, Some(slot))
    }

    pub(super) fn has_collector_or_queued(&self, team: Team) -> bool {
        self.units
            .iter()
            .any(|u| u.team == team && u.kind == UnitKind::Collector && u.hp > 0.0)
            || self
                .production_queue(team, BuildingKind::Factory)
                .contains(&UnitKind::Collector)
    }

    fn pad_occupied(&self, team: Team, slot: usize) -> bool {
        self.buildings
            .iter()
            .any(|b| b.team == team && b.hp > 0.0 && b.defense_slot == Some(slot))
    }

    fn choose_pad_slot(&self, team: Team, kind: BuildingKind) -> Option<DefenseSlot> {
        let open: Vec<DefenseSlot> = self
            .defense_slots
            .iter()
            .copied()
            .filter(|p| p.team == team && !self.pad_occupied(team, p.slot))
            .collect();
        if open.is_empty() {
            return None;
        }
        match kind {
            BuildingKind::OreDepot => {
                let own_half = |o: &OreDeposit| {
                    if team == Team::Player {
                        o.z >= 0.0
                    } else {
                        o.z <= 0.0
                    }
                };
                let flank_score = |p: DefenseSlot| {
                    let sign = p.x.signum();
                    let half_ore: f32 = self
                        .ore
                        .iter()
                        .filter(|o| o.amount > 0.0 && o.x.signum() == sign && own_half(o))
                        .map(|o| o.amount)
                        .sum();
                    let total_ore: f32 = self
                        .ore
                        .iter()
                        .filter(|o| o.amount > 0.0 && o.x.signum() == sign)
                        .map(|o| o.amount)
                        .sum();
                    let has_collector = self.units.iter().any(|u| {
                        u.team == team
                            && u.kind == UnitKind::Collector
                            && u.on_field()
                            && u.deposit
                                .and_then(|id| self.ore.iter().find(|o| o.id == id))
                                .is_some_and(|o| o.x.signum() == sign)
                    });
                    (half_ore, total_ore, has_collector as u8, p.slot)
                };
                open.into_iter().max_by(|&a, &b| {
                    let ka = flank_score(a);
                    let kb = flank_score(b);
                    ka.0.total_cmp(&kb.0)
                        .then_with(|| ka.1.total_cmp(&kb.1))
                        .then_with(|| ka.2.cmp(&kb.2))
                        .then_with(|| ka.3.cmp(&kb.3))
                })
            }
            BuildingKind::Emplacement => {
                let threat = |p: DefenseSlot| -> f32 {
                    self.units
                        .iter()
                        .filter(|u| {
                            u.team != team && u.on_field() && u.kind != UnitKind::Collector
                        })
                        .map(|u| {
                            u.kind.cost() * (u.hp / u.max_hp).clamp(0.0, 1.0)
                                / (1.0 + distance_sq(p.x, p.z, u.x, u.z).sqrt())
                        })
                        .sum()
                };
                open.into_iter().max_by(|&a, &b| {
                    threat(a)
                        .total_cmp(&threat(b))
                        .then_with(|| b.slot.cmp(&a.slot))
                })
            }
            _ => None,
        }
    }

    pub(super) fn build_pad_for(
        &mut self,
        team: Team,
        kind: BuildingKind,
        slot: Option<usize>,
    ) -> bool {
        if self.outcome != Outcome::Playing
            || !kind.is_pad_structure()
            || !self.alive_building(team, BuildingKind::Command)
        {
            return false;
        }
        if kind == BuildingKind::OreDepot
            && (!self.alive_building(team, BuildingKind::Refinery)
                || !self.has_collector_or_queued(team))
        {
            return false;
        }
        let pad = match slot {
            Some(s) => self
                .defense_slots
                .iter()
                .find(|p| p.team == team && p.slot == s && !self.pad_occupied(team, p.slot))
                .copied(),
            None => self.choose_pad_slot(team, kind),
        };
        let Some(pad) = pad else {
            return false;
        };
        let credits = if team == Team::Player {
            &mut self.credits
        } else {
            &mut self.ai_credits
        };
        if *credits < kind.cost() {
            return false;
        }
        *credits -= kind.cost();
        self.add_building(team, kind, pad.x, pad.z, kind.health());
        let structure = self.buildings.last_mut().unwrap();
        structure.defense_slot = Some(pad.slot);
        structure.construction_remaining = kind.build_time();
        structure.construction_time = kind.build_time();
        true
    }

    /// Construct a barracks, factory or refinery on its site (Standard only).
    pub fn construct(&mut self, kind: &str) {
        if self.demo {
            return;
        }
        if let Some(kind) = BuildingKind::parse_structure(kind) {
            self.construct_for(Team::Player, kind);
        }
    }

    /// The structure a side's command center is building, if any. Pad structures
    /// build on their own pads and never occupy the command center.
    fn active_construction(&self, team: Team) -> Option<&Building> {
        self.buildings.iter().find(|b| {
            b.team == team
                && b.hp > 0.0
                && !b.kind.is_pad_structure()
                && b.construction_remaining > 0.0
        })
    }

    // One path for human and AI orders. Paid up front; no queue and no cancel.
    fn construct_for(&mut self, team: Team, kind: BuildingKind) -> bool {
        let Some(site) = self
            .sites
            .iter()
            .find(|s| s.team == team && s.kind == kind)
            .copied()
        else {
            return false;
        };
        if self.outcome != Outcome::Playing
            || !self.alive_building(team, BuildingKind::Command)
            || self.standing(team, kind)
            || self.active_construction(team).is_some()
        {
            return false;
        }
        let credits = if team == Team::Player {
            &mut self.credits
        } else {
            &mut self.ai_credits
        };
        if *credits < kind.cost() {
            return false;
        }
        *credits -= kind.cost();
        self.add_building(team, kind, site.x, site.z, kind.health());
        let structure = self.buildings.last_mut().unwrap();
        structure.construction_remaining = kind.build_time();
        structure.construction_time = kind.build_time();
        true
    }

    /// Advance site construction. Each finished refinery brings one collector.
    fn advance_construction(&mut self, dt: f32) {
        let mut refineries = Vec::new();
        for b in &mut self.buildings {
            if b.kind.is_pad_structure() || b.construction_remaining <= 0.0 {
                continue;
            }
            b.construction_remaining = (b.construction_remaining - dt).max(0.0);
            if b.construction_remaining <= 0.0 && b.kind == BuildingKind::Refinery && b.hp > 0.0 {
                refineries.push((b.team, b.x, b.z));
            }
        }
        for (team, x, z) in refineries {
            self.spawn(team, UnitKind::Collector);
            let collector = self.units.last_mut().unwrap();
            // It starts mining at once, even during Retreat.
            collector.garrison = None;
            collector.state = UnitState::Harvest;
            collector.x = x + 6.5;
            collector.z = z;
        }
    }

    /// Advance Ore Depot construction and stream buffered ore along conveyor belts.
    fn advance_depots(&mut self, dt: f32) {
        let player_refinery = self.alive_building(Team::Player, BuildingKind::Refinery);
        let enemy_refinery = self.alive_building(Team::Enemy, BuildingKind::Refinery);
        for b in &mut self.buildings {
            if b.kind != BuildingKind::OreDepot || b.hp <= 0.0 {
                continue;
            }
            if b.construction_remaining > 0.0 {
                b.construction_remaining = (b.construction_remaining - dt).max(0.0);
                continue;
            }
            let has_refinery = match b.team {
                Team::Player => player_refinery,
                Team::Enemy => enemy_refinery,
            };
            if !has_refinery || b.stored_ore <= 0.0 {
                continue;
            }
            let credits = if b.team == Team::Player {
                &mut self.credits
            } else {
                &mut self.ai_credits
            };
            let room = (CREDIT_CAP - *credits).max(0.0);
            if room <= 0.0 {
                continue;
            }
            let rate = b.conveyor_rate();
            let transfer = (rate * dt).min(b.stored_ore).min(room);
            b.stored_ore -= transfer;
            *credits += transfer;
        }
    }

    fn spawn(&mut self, team: Team, kind: UnitKind) {
        if kind == UnitKind::Demolition && self.has_demolition(team) {
            return;
        }
        let id = self.id();
        // Trucks wait at their own post, so they take no place in the grid.
        let index = self
            .units
            .iter()
            .filter(|u| {
                u.team == team
                    && u.kind != UnitKind::Demolition
                    && matches!(u.state, UnitState::Gather | UnitState::Garrison)
            })
            .count();
        let x = ((index % 7) as f32 - 3.0) * 3.4;
        let row = (index / 7).min(3) as f32;
        let direction = if team == Team::Player { 1.0 } else { -1.0 };
        let (rally_x, rally_z) = if kind == UnitKind::Demolition {
            demolition::post(team)
        } else {
            (x, direction * (27.0 + row * 2.2))
        };
        let mode = self.team_mode(team);
        let shelter = self
            .buildings
            .iter()
            .find(|b| b.team == team && b.kind == kind.production_building() && b.hp > 0.0);
        let garrison = if mode == Mode::Retreat {
            shelter.map(|b| b.id)
        } else {
            None
        };
        let state = if garrison.is_some() {
            UnitState::Garrison
        } else if kind == UnitKind::Collector {
            UnitState::Harvest
        } else if mode == Mode::Attack {
            UnitState::Attack
        } else {
            UnitState::Gather
        };
        self.units.push(Unit {
            id,
            team,
            kind,
            x: if garrison.is_some() {
                shelter.unwrap().x
            } else if kind == UnitKind::Collector {
                10.0
            } else {
                x
            },
            z: if garrison.is_some() {
                shelter.unwrap().z
            } else {
                direction * (35.0 + row * 2.2)
            },
            hp: kind.health(),
            max_hp: kind.health(),
            state,
            cargo: 0.0,
            returning: false,
            unload_progress: 0.0,
            garrison,
            cooldown: 0.2,
            detonated: false,
            fuse: demolition::Fuse::default(),
            navigation: navigation::Navigation::default(),
            deposit: None,
            unload_target: None,
            rally_x,
            rally_z,
            triaged: state == UnitState::Attack,
        });
        if !matches!(kind, UnitKind::Collector | UnitKind::Demolition) {
            self.update_rally_formation(team);
        }
    }
    pub fn set_mode(&mut self, mode: &str) {
        if self.demo || self.outcome != Outcome::Playing {
            return;
        }
        let mode = match mode {
            "attack" => Mode::Attack,
            "gather" => Mode::Gather,
            "retreat" => Mode::Retreat,
            _ => return,
        };
        self.set_team_mode(Team::Player, mode);
    }
    fn team_mode(&self, team: Team) -> Mode {
        if team == Team::Player {
            self.mode
        } else {
            self.enemy_mode
        }
    }
    fn set_team_mode(&mut self, team: Team, mode: Mode) {
        if team == Team::Player {
            self.mode = mode;
        } else {
            self.enemy_mode = mode;
        }
        for u in self
            .units
            .iter_mut()
            .filter(|u| u.team == team && u.hp > 0.0)
        {
            if u.state == UnitState::Garrison {
                if mode == Mode::Retreat {
                    continue;
                }
                if !deploy_garrisoned_unit(u, &self.buildings, mode) {
                    u.hp = 0.0;
                    continue;
                }
            }
            if u.kind != UnitKind::Collector {
                if mode == Mode::Attack && u.state != UnitState::Attack {
                    u.state = UnitState::Attack;
                    if u.kind != UnitKind::Demolition {
                        u.triaged = true;
                    }
                }
                if mode == Mode::Retreat {
                    if u.state == UnitState::Attack && u.kind != UnitKind::Demolition {
                        u.triaged = true;
                    }
                    u.state = UnitState::Gather;
                }
            }
        }
        self.update_rally_formation(team);
        self.resolve_collisions();
    }
    pub fn eject_garrisoned(&mut self, id: u32) {
        if self.demo || self.outcome != Outcome::Playing {
            return;
        }
        let Some(unit) = self.units.iter_mut().find(|u| {
            u.id == id && u.team == Team::Player && u.hp > 0.0 && u.state == UnitState::Garrison
        }) else {
            return;
        };
        if deploy_garrisoned_unit(unit, &self.buildings, self.mode) {
            self.update_rally_formation(Team::Player);
            self.resolve_collisions();
        }
    }

    pub fn attack_selected(&mut self, ids: &[u32]) {
        if self.demo || self.outcome != Outcome::Playing || self.mode == Mode::Retreat {
            return;
        }
        let mut changed = false;
        for u in &mut self.units {
            if u.team == Team::Player && u.state == UnitState::Gather && ids.contains(&u.id) {
                u.state = UnitState::Attack;
                if !matches!(u.kind, UnitKind::Collector | UnitKind::Demolition) {
                    u.triaged = true;
                    changed = true;
                }
            }
        }
        if changed {
            self.update_rally_formation(Team::Player);
        }
    }
    pub fn train(&mut self, kind: &str) {
        if self.demo || self.outcome != Outcome::Playing {
            return;
        }
        let Some(kind) = UnitKind::parse(kind) else {
            return;
        };
        self.queue_unit(Team::Player, kind);
    }

    pub fn cancel_training(&mut self, building: &str, index: usize) {
        if self.demo || self.outcome != Outcome::Playing {
            return;
        }
        let (queue, progress) = match building {
            "barracks" => (&mut self.barracks_queue, &mut self.barracks_progress),
            "factory" => (&mut self.factory_queue, &mut self.factory_progress),
            _ => return,
        };
        if index >= queue.len() {
            return;
        }
        let kind = queue.remove(index);
        self.credits = (self.credits + kind.cost()).min(CREDIT_CAP);
        if index == 0 {
            *progress = 0.0;
        }
    }
    // Reserving the slot at queue time prevents paying for blocked duplicates.
    fn has_demolition(&self, team: Team) -> bool {
        self.units
            .iter()
            .any(|u| u.team == team && u.kind == UnitKind::Demolition && u.hp > 0.0)
            || if team == Team::Player {
                self.factory_queue.contains(&UnitKind::Demolition)
            } else {
                self.enemy_factory_queue.contains(&UnitKind::Demolition)
            }
    }
    /// A finished, standing building of this kind: one that can produce,
    /// accept ore or construct. Structures under construction do not count.
    fn alive_building(&self, team: Team, kind: BuildingKind) -> bool {
        self.buildings.iter().any(|b| {
            b.team == team && b.kind == kind && b.hp > 0.0 && b.construction_remaining <= 0.0
        })
    }
    /// A standing building of this kind, finished or under construction.
    fn standing(&self, team: Team, kind: BuildingKind) -> bool {
        self.buildings
            .iter()
            .any(|b| b.team == team && b.kind == kind && b.hp > 0.0)
    }
    pub fn update(&mut self, dt: f32) {
        if self.outcome != Outcome::Playing || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let mut remaining = dt.min(0.25);
        while remaining > 0.0001 && self.outcome == Outcome::Playing {
            let step = remaining.min(0.05);
            self.step(step);
            remaining -= step;
        }
    }
    fn step(&mut self, dt: f32) {
        self.time += dt;
        self.shots.retain(|shot| self.time - shot.time < 1.0);
        self.explosions.retain(|blast| self.time - blast.time < 1.0);
        let income = self.game_mode.passive_income() * dt;
        self.credits = (self.credits + income).min(CREDIT_CAP);
        self.ai_credits = (self.ai_credits + income).min(CREDIT_CAP);
        self.advance_construction(dt);
        self.advance_depots(dt);
        self.harvest_and_unload(dt);
        self.ai_decision_timer -= dt;
        self.ai_wave_timer -= dt;
        if self.demo {
            self.demo_wave_timer -= dt;
        }
        if self.ai_decision_timer <= 0.0 {
            self.ai_decide();
            if self.demo {
                self.ai_decide_for(Team::Player);
            }
            self.ai_decision_timer = self.difficulty.decision_interval();
        }
        let pb = self.alive_building(Team::Player, BuildingKind::Barracks);
        let pf = self.alive_building(Team::Player, BuildingKind::Factory);
        let eb = self.alive_building(Team::Enemy, BuildingKind::Barracks);
        let ef = self.alive_building(Team::Enemy, BuildingKind::Factory);
        if pb {
            if let Some(k) =
                progress_queue(&mut self.barracks_queue, &mut self.barracks_progress, dt)
            {
                self.spawn(Team::Player, k);
            }
        }
        if pf {
            if let Some(k) = progress_queue(&mut self.factory_queue, &mut self.factory_progress, dt)
            {
                self.spawn(Team::Player, k);
            }
        }
        if eb {
            if let Some(k) = progress_queue(
                &mut self.enemy_barracks_queue,
                &mut self.enemy_barracks_progress,
                dt,
            ) {
                self.spawn(Team::Enemy, k);
            }
        }
        if ef {
            if let Some(k) = progress_queue(
                &mut self.enemy_factory_queue,
                &mut self.enemy_factory_progress,
                dt,
            ) {
                self.spawn(Team::Enemy, k);
            }
        }
        self.combat_and_move(dt);
        self.resolve_collisions();
        self.units.retain(|u| u.hp > 0.0);
        self.buildings.retain(|b| b.hp > 0.0);
        self.update_rally_formation(Team::Player);
        self.update_rally_formation(Team::Enemy);
        if !self.alive_building(Team::Player, BuildingKind::Barracks) {
            self.barracks_queue.clear();
            self.barracks_progress = 0.0;
        }
        if !self.alive_building(Team::Player, BuildingKind::Factory) {
            self.factory_queue.clear();
            self.factory_progress = 0.0;
        }
        if !self.alive_building(Team::Enemy, BuildingKind::Barracks) {
            self.enemy_barracks_queue.clear();
            self.enemy_barracks_progress = 0.0;
        }
        if !self.alive_building(Team::Enemy, BuildingKind::Factory) {
            self.enemy_factory_queue.clear();
            self.enemy_factory_progress = 0.0;
        }
        let player_alive = self.units.iter().any(|u| u.team == Team::Player)
            || self.buildings.iter().any(|b| b.team == Team::Player);
        let enemy_alive = self.units.iter().any(|u| u.team == Team::Enemy)
            || self.buildings.iter().any(|b| b.team == Team::Enemy);
        self.outcome = if !player_alive {
            Outcome::Defeat
        } else if !enemy_alive {
            Outcome::Victory
        } else {
            Outcome::Playing
        };
    }
    fn ai_decide(&mut self) {
        self.ai_decide_for(Team::Enemy);
    }

    fn production_queue(&self, team: Team, building: BuildingKind) -> &[UnitKind] {
        match (team, building) {
            (Team::Player, BuildingKind::Factory) => &self.factory_queue,
            (Team::Player, _) => &self.barracks_queue,
            (Team::Enemy, BuildingKind::Factory) => &self.enemy_factory_queue,
            (Team::Enemy, _) => &self.enemy_barracks_queue,
        }
    }

    fn occupied_production_slots(&self, team: Team, kind: BuildingKind) -> usize {
        let host = self
            .buildings
            .iter()
            .find(|b| b.team == team && b.kind == kind && b.hp > 0.0);
        let sheltered = host.map_or(0, |b| {
            self.units
                .iter()
                .filter(|u| {
                    u.team == team
                        && u.hp > 0.0
                        && u.state == UnitState::Garrison
                        && u.garrison == Some(b.id)
                })
                .count()
        });
        self.production_queue(team, kind).len() + sheltered
    }

    fn queue_unit(&mut self, team: Team, kind: UnitKind) {
        // One purchase path for human and AI orders keeps all production rules equal.
        if !self.alive_building(team, kind.production_building())
            || self.occupied_production_slots(team, kind.production_building()) >= QUEUE_LIMIT
            || (kind == UnitKind::Collector && !self.alive_building(team, BuildingKind::Refinery))
            || (kind == UnitKind::Demolition && self.has_demolition(team))
        {
            return;
        }
        let credits = if team == Team::Player {
            &mut self.credits
        } else {
            &mut self.ai_credits
        };
        if *credits < kind.cost() {
            return;
        }
        *credits -= kind.cost();
        match (team, kind.production_building()) {
            (Team::Player, BuildingKind::Factory) => self.factory_queue.push(kind),
            (Team::Player, _) => self.barracks_queue.push(kind),
            (Team::Enemy, BuildingKind::Factory) => self.enemy_factory_queue.push(kind),
            (Team::Enemy, _) => self.enemy_barracks_queue.push(kind),
        }
    }

    // Both demo commanders use the same production and wave strategy, viewed
    // from their own end of the map. Normal matches still run only the enemy AI.
    fn ai_decide_for(&mut self, team: Team) {
        // Hold the construction budget back from unit and pad spending.
        let reserve = self.ai_construct(team);
        self.adjust_credits(team, -reserve);
        match self.difficulty {
            Difficulty::Easy => self.ai_easy(team),
            Difficulty::Medium => self.ai_medium(team),
            Difficulty::Hard => self.ai_hard(team),
        }
        self.adjust_credits(team, reserve);
    }

    /// Construct the first missing structure in build order once affordable,
    /// rebuilding losses the same way. Returns the credits to hold back for it.
    fn ai_construct(&mut self, team: Team) -> f32 {
        if self.game_mode != GameMode::Standard || !self.alive_building(team, BuildingKind::Command)
        {
            return 0.0;
        }
        if self.difficulty == Difficulty::Hard
            && (self.prepare_standard_opening(team) || self.hard_emergency_defense(team))
        {
            return 0.0;
        }
        let site_order = self.ai_site_order(team);
        let Some(next) = site_order
            .into_iter()
            .find(|&kind| !self.standing(team, kind))
        else {
            return 0.0;
        };
        let mut next = Some(next);
        if self.active_construction(team).is_none() && self.construct_for(team, next.unwrap()) {
            next = site_order
                .into_iter()
                .find(|&kind| !self.standing(team, kind));
        }
        let credits = if team == Team::Player {
            self.credits
        } else {
            self.ai_credits
        };
        if self.difficulty == Difficulty::Hard {
            if let Some(reserve) = self.hard_construction_reserve(team, next, credits) {
                return reserve;
            }
        } else if self.difficulty == Difficulty::Medium {
            #[cfg(any(test, feature = "ai-bench"))]
            let depot_allowed =
                self.allow_ai_ore_depots[if team == Team::Player { 0 } else { 1 }];
            #[cfg(not(any(test, feature = "ai-bench")))]
            let depot_allowed = true;
            if depot_allowed {
                if let Some(active) = self.active_construction(team) {
                    if active.kind == BuildingKind::Barracks
                        && self.alive_building(team, BuildingKind::Refinery)
                        && !self.standing(team, BuildingKind::OreDepot)
                        && self.has_collector_or_queued(team)
                    {
                        let direction = if team == Team::Enemy { 1.0 } else { -1.0 };
                        let opponent = if team == Team::Player {
                            Team::Enemy
                        } else {
                            Team::Player
                        };
                        let pad_threatened = self.units.iter().any(|u| {
                            u.team != team
                                && u.on_field()
                                && u.kind != UnitKind::Collector
                                && u.z * direction < -10.0
                        });
                        if !pad_threatened && !self.alive_building(opponent, BuildingKind::Barracks)
                        {
                            return 0.0;
                        }
                    }
                }
            }
        }
        next.map_or(0.0, |kind| kind.cost().min(credits))
    }

    fn adjust_credits(&mut self, team: Team, amount: f32) {
        if amount == 0.0 {
            return;
        }
        let credits = if team == Team::Player {
            &mut self.credits
        } else {
            &mut self.ai_credits
        };
        *credits += amount;
    }

    fn ai_medium(&mut self, team: Team) {
        self.prepare_emplacement(team);
        let opponent = if team == Team::Enemy {
            Team::Player
        } else {
            Team::Enemy
        };
        let direction = if team == Team::Enemy { 1.0 } else { -1.0 };
        let wave_timer = if team == Team::Enemy {
            self.ai_wave_timer
        } else {
            self.demo_wave_timer
        };
        let collectors = self
            .units
            .iter()
            .filter(|u| u.team == team && u.kind == UnitKind::Collector)
            .count()
            + self
                .production_queue(team, BuildingKind::Factory)
                .iter()
                .filter(|&&k| k == UnitKind::Collector)
                .count();
        let wants_collector = self.time >= 3.0
            && collectors < 2
            && self.alive_building(team, BuildingKind::Refinery)
            && self.alive_building(team, BuildingKind::Factory)
            && self
                .production_queue(team, BuildingKind::Factory)
                .is_empty()
            && self.ore.iter().any(|o| o.amount > 0.0);
        if wants_collector {
            self.queue_unit(team, UnitKind::Collector);
        }
        let threatened_early = self.units.iter().any(|u| {
            u.team == opponent
                && u.on_field()
                && u.kind != UnitKind::Collector
                && u.z * direction < -10.0
        });
        if !threatened_early && self.team_mode(team) != Mode::Retreat {
            self.prepare_ore_depot(team);
            let credits = if team == Team::Player {
                self.credits
            } else {
                self.ai_credits
            };
            if credits >= 100.0 && self.should_buy_ore_depot(team) {
                return;
            }
        }
        // The whole battlefield is visible, but opposing queues and sheltered
        // units are private. Only our own committed production informs planning.
        let mut player = [0.0f32; 4];
        let mut enemy = [0.0f32; 4];
        for u in &self.units {
            if u.hp <= 0.0 || u.kind == UnitKind::Collector {
                continue;
            }
            let index = unit_index(u.kind);
            if u.team == opponent {
                if u.on_field() {
                    player[index] += 1.0;
                }
            } else {
                // A unit deep in enemy territory is less useful as a local reserve.
                enemy[index] += if u.state == UnitState::Attack && u.z * direction > 5.0 {
                    0.5
                } else {
                    1.0
                };
            }
        }
        for k in self
            .production_queue(team, BuildingKind::Barracks)
            .iter()
            .chain(self.production_queue(team, BuildingKind::Factory))
        {
            if *k == UnitKind::Collector {
                continue;
            }
            enemy[unit_index(*k)] += 1.0;
        }

        let threatened = self.units.iter().any(|u| {
            u.team == opponent
                && u.on_field()
                && u.kind != UnitKind::Collector
                && u.z * direction < -10.0
        });
        // Compare the incoming force with units available on our half of the map,
        // including sheltered production. Different entry/exit thresholds keep
        // the commander from switching modes on every decision.
        let strength = |u: &Unit| u.kind.cost() * (u.hp / u.max_hp).clamp(0.0, 1.0);
        let pressure: f32 = self
            .units
            .iter()
            .filter(|u| {
                u.team == opponent
                    && u.on_field()
                    && u.kind != UnitKind::Collector
                    && u.z * direction < -10.0
            })
            .map(strength)
            .sum();
        let defense: f32 = self
            .units
            .iter()
            .filter(|u| {
                u.team == team
                    && u.hp > 0.0
                    && u.kind != UnitKind::Collector
                    && u.z * direction < 5.0
            })
            .map(strength)
            .sum();
        let retreating = self.team_mode(team) == Mode::Retreat;
        let can_rebuild = self.alive_building(team, BuildingKind::Barracks)
            || self.alive_building(team, BuildingKind::Factory);
        let should_retreat = can_rebuild
            && pressure > 0.0
            && pressure > defense * if retreating { 1.05 } else { 1.5 };
        if should_retreat && !retreating {
            self.set_team_mode(team, Mode::Retreat);
        } else if retreating && !should_retreat {
            self.set_team_mode(team, Mode::Gather);
        }
        let reserves = self
            .units
            .iter()
            .filter(|u| {
                u.team == team
                    && u.kind != UnitKind::Collector
                    && matches!(u.state, UnitState::Gather | UnitState::Garrison)
            })
            .count();
        let mobile_reserves = self
            .units
            .iter()
            .filter(|u| {
                u.team == team
                    && !matches!(u.kind, UnitKind::Collector | UnitKind::Demolition)
                    && matches!(u.state, UnitState::Gather | UnitState::Garrison)
                    && u.hp > u.max_hp * CRITICAL_HEALTH
            })
            .count();
        // Opposing guns cover their approach: gather a larger wave before
        // marching into them, and add rifles, which damage guns the most.
        let opposing_guns = self
            .buildings
            .iter()
            .filter(|b| b.team == opponent && b.hp > 0.0 && b.kind == BuildingKind::Emplacement)
            .count();
        if !should_retreat
            && (threatened
                || (wave_timer <= 0.0
                    && (mobile_reserves >= 3 + opposing_guns * 2
                        || (wave_timer <= -4.0 - opposing_guns as f32 * 4.0
                            && (mobile_reserves > 0 || (!can_rebuild && reserves > 0))))))
        {
            let commit_critical = threatened || !can_rebuild || mobile_reserves == 0;
            let mut launched = false;
            for u in &mut self.units {
                if u.team == team
                    && !matches!(u.kind, UnitKind::Collector | UnitKind::Demolition)
                    && u.state == UnitState::Gather
                    && (commit_critical || u.hp > u.max_hp * CRITICAL_HEALTH)
                {
                    u.state = UnitState::Attack;
                    u.triaged = true;
                    launched = true;
                }
            }
            if launched {
                self.update_rally_formation(team);
            }
            let next_wave = if threatened { 7.0 } else { 9.0 };
            if team == Team::Enemy {
                self.ai_wave_timer = next_wave;
            } else {
                self.demo_wave_timer = next_wave;
            }
        }
        // Trucks wait at their post and go only for a worthwhile target.
        self.send_truck(team, ai::TRUCK_STRIKE_VALUE);

        // Soldiers counter rockets, rockets counter armor, and tanks counter infantry.
        // A baseline of every role prevents a single small scout from pulling the
        // entire army into one unit type.
        let desired_soldiers =
            2.0 + player[1] * 1.3 + player[0] * 0.25 + opposing_guns as f32 * 2.0;
        let desired_rockets = 1.0 + player[2] * 1.4 + player[3] * 2.0;
        let desired_tanks = 1.0 + player[0] * 0.55;
        let soldier_need = desired_soldiers - enemy[0];
        let rocket_need = desired_rockets - enemy[1];
        let choice = if rocket_need > soldier_need {
            UnitKind::Rocket
        } else {
            UnitKind::Soldier
        };
        if team == Team::Enemy {
            self.ai_status = if should_retreat {
                "RETREATING TO REGROUP"
            } else if threatened {
                "INTERCEPTING YOUR ADVANCE"
            } else if player[2] > player[0] && player[2] >= player[1] {
                "COUNTERING YOUR ARMOR"
            } else if player[1] > player[2] {
                "COUNTERING YOUR ROCKET TROOPS"
            } else {
                "BUILDING A COMBINED FORCE"
            }
            .into();
        }
        if wants_collector
            && !threatened
            && self
                .production_queue(team, BuildingKind::Factory)
                .is_empty()
        {
            // Save for the economy while reserves still handle wave deployment.
            return;
        }
        // Occasionally breach a large infantry force, after the economy is running.
        // Never replace emergency defenders with a truck or stack queued trucks.
        let wants_demolition = self.time >= 35.0
            && !threatened
            && player[0] + player[1] >= 6.0
            && player[1] <= player[0]
            && reserves >= 3
            && !self.has_demolition(team)
            && self.alive_building(team, BuildingKind::Factory)
            && self
                .production_queue(team, BuildingKind::Factory)
                .is_empty();
        if wants_demolition {
            self.queue_unit(team, UnitKind::Demolition);
        }
        // Avoid feeding armor into a rocket-heavy army. Save for a tank when
        // an infantry-heavy opponent makes armor the most urgent missing role.
        let tank_limit = if player[1] > player[0] {
            1.0
        } else {
            desired_tanks
        };
        let tank_need = tank_limit - enemy[2];
        let wants_tank = self.alive_building(team, BuildingKind::Factory)
            && self
                .production_queue(team, BuildingKind::Factory)
                .is_empty()
            && tank_need > 0.0;
        let prioritize_tank =
            wants_tank && player[0] > player[2] && tank_need > soldier_need.max(rocket_need);
        if prioritize_tank {
            self.queue_unit(team, UnitKind::Tank);
        }
        if (!prioritize_tank
            || !self
                .production_queue(team, BuildingKind::Factory)
                .is_empty())
            && self.alive_building(team, BuildingKind::Barracks)
            && self.production_queue(team, BuildingKind::Barracks).len() < 2
        {
            self.queue_unit(team, choice);
        }
        if wants_tank
            && self
                .production_queue(team, BuildingKind::Factory)
                .is_empty()
        {
            self.queue_unit(team, UnitKind::Tank);
        }
        if !threatened && !retreating {
            self.prepare_ore_depot_with_surplus(team, true);
        }
    }
    fn harvest_and_unload(&mut self, dt: f32) {
        #[derive(Clone, Copy)]
        struct UnloadSite {
            idx: usize,
            id: u32,
            kind: BuildingKind,
            x: f32,
            z: f32,
            reach: f32,
            duration: f32,
        }
        let unload_site = |idx: usize, b: &Building| -> UnloadSite {
            if b.kind == BuildingKind::OreDepot {
                let (x, z) = depot_unload_point(b);
                UnloadSite {
                    idx,
                    id: b.id,
                    kind: b.kind,
                    x,
                    z,
                    reach: ORE_DEPOT_UNLOAD_REACH,
                    duration: ORE_DEPOT_UNLOAD_DURATION,
                }
            } else {
                UnloadSite {
                    idx,
                    id: b.id,
                    kind: b.kind,
                    x: b.x,
                    z: b.z,
                    reach: UNLOAD_REACH,
                    duration: UNLOAD_DURATION,
                }
            }
        };
        let mut snapshot = self.units.clone();
        let ore = &mut self.ore;
        let buildings = &mut self.buildings;
        let units = &mut self.units;
        let credits = &mut self.credits;
        let ai_credits = &mut self.ai_credits;
        for (index, unit) in units.iter_mut().enumerate() {
            if unit.kind != UnitKind::Collector || !unit.on_field() {
                continue;
            }
            navigation::hold(unit);
            let refinery = buildings
                .iter()
                .filter(|b| {
                    b.team == unit.team
                        && b.kind == BuildingKind::Refinery
                        && b.hp > 0.0
                        && b.construction_remaining <= 0.0
                })
                .min_by(|a, b| {
                    distance_sq(unit.x, unit.z, a.x, a.z)
                        .total_cmp(&distance_sq(unit.x, unit.z, b.x, b.z))
                })
                .cloned();
            let Some(refinery) = refinery else {
                unit.unload_progress = 0.0;
                unit.unload_target = None;
                continue;
            };
            if !unit.returning {
                unit.unload_target = None;
                snapshot[index].unload_target = None;
            }
            let mut deposit = unit
                .deposit
                .and_then(|id| ore.iter().position(|o| o.id == id && o.amount > 0.0));
            if deposit.is_none() && !unit.returning {
                deposit = choose_deposit(ore, unit, &refinery, &snapshot, buildings, None);
                unit.deposit = deposit.map(|i| ore[i].id);
                // Collectors choosing later in this step see the choice.
                snapshot[index].deposit = unit.deposit;
            }
            unit.returning |=
                unit.cargo >= COLLECTOR_CAPACITY || (deposit.is_none() && unit.cargo > 0.0);
            let target_site = if unit.returning {
                let depot_has_room = |d: &Building| {
                    let reserved: f32 = snapshot
                        .iter()
                        .filter(|other| {
                            other.id != unit.id
                                && other.team == unit.team
                                && other.kind == UnitKind::Collector
                                && other.on_field()
                                && other.returning
                                && other.unload_target == Some(d.id)
                        })
                        .map(|other| other.cargo)
                        .sum();
                    d.stored_ore + reserved <= ORE_DEPOT_CAPACITY - unit.cargo + 0.001
                };
                let kept = unit.unload_target.and_then(|target_id| {
                    buildings
                        .iter()
                        .enumerate()
                        .find(|(_, b)| {
                            b.id == target_id
                                && b.team == unit.team
                                && b.hp > 0.0
                                && b.construction_remaining <= 0.0
                                && (b.kind == BuildingKind::Refinery
                                    || (b.kind == BuildingKind::OreDepot
                                        && (unit.unload_progress > 0.0 || depot_has_room(b))))
                        })
                        .map(|(idx, b)| unload_site(idx, b))
                });
                if let Some(site) = kept {
                    Some(site)
                } else {
                    unit.unload_progress = 0.0;
                    let chosen = buildings
                        .iter()
                        .enumerate()
                        .filter(|(_, b)| {
                            b.team == unit.team
                                && b.hp > 0.0
                                && b.construction_remaining <= 0.0
                                && (b.kind == BuildingKind::Refinery
                                    || (b.kind == BuildingKind::OreDepot && depot_has_room(b)))
                        })
                        .map(|(idx, b)| unload_site(idx, b))
                        .min_by(|a, b| {
                            distance_sq(unit.x, unit.z, a.x, a.z)
                                .total_cmp(&distance_sq(unit.x, unit.z, b.x, b.z))
                        });
                    if let Some(site) = chosen {
                        unit.unload_target = Some(site.id);
                        snapshot[index].unload_target = unit.unload_target;
                    }
                    chosen
                }
            } else {
                None
            };
            let (x, z, stopping_distance) = if let Some(site) = target_site {
                (site.x, site.z, site.reach)
            } else if let Some(i) = deposit {
                (ore[i].x, ore[i].z, MINING_REACH)
            } else {
                continue;
            };
            let distance = distance_sq(unit.x, unit.z, x, z).sqrt();
            if distance > stopping_distance + 0.01 {
                unit.unload_progress = 0.0;
                // Loaded collectors have right of way, so empty ones leaving
                // the refinery make room for deliveries in narrow gaps.
                let right_of_way = if unit.returning {
                    navigation::RightOfWay::Delivery
                } else {
                    navigation::RightOfWay::Harvest
                };
                navigation::move_toward(
                    unit,
                    (x, z),
                    stopping_distance,
                    dt,
                    &snapshot,
                    buildings,
                    right_of_way,
                );
            } else if let Some(site) = target_site {
                // Keep the load and hold position while the hopper tips, pours,
                // and lowers. Credit or store once the visible delivery is finished.
                unit.unload_progress = (unit.unload_progress + dt / site.duration).min(1.0);
                if unit.unload_progress < 1.0 {
                    continue;
                }
                if site.kind == BuildingKind::OreDepot {
                    buildings[site.idx].stored_ore =
                        (buildings[site.idx].stored_ore + unit.cargo).min(ORE_DEPOT_CAPACITY);
                } else if unit.team == Team::Player {
                    *credits = (*credits + unit.cargo).min(CREDIT_CAP);
                } else {
                    *ai_credits = (*ai_credits + unit.cargo).min(CREDIT_CAP);
                }
                unit.cargo = 0.0;
                unit.returning = false;
                unit.unload_progress = 0.0;
                unit.unload_target = None;
                snapshot[index].cargo = 0.0;
                snapshot[index].returning = false;
                snapshot[index].unload_target = None;
                // Collectors rebalance between deposits after each delivery.
                let next = choose_deposit(ore, unit, &refinery, &snapshot, buildings, deposit);
                unit.deposit = next.map(|i| ore[i].id);
                snapshot[index].deposit = unit.deposit;
            } else if let Some(i) = deposit {
                let deposit_ore = &mut ore[i];
                let mined = (MINING_RATE * dt)
                    .min(deposit_ore.amount)
                    .min(COLLECTOR_CAPACITY - unit.cargo);
                unit.cargo += mined;
                deposit_ore.amount -= mined;
                unit.returning = unit.cargo >= COLLECTOR_CAPACITY;
                if deposit_ore.amount <= 0.0 && !unit.returning {
                    // The deposit ran out: fill up at another one when that
                    // is worth the detour, or deliver a part load.
                    let next = choose_deposit(ore, unit, &refinery, &snapshot, buildings, None);
                    unit.returning = !next
                        .is_some_and(|j| tops_up(ore, unit, &ore[j], &refinery, &snapshot, buildings));
                    unit.deposit = next.map(|j| ore[j].id);
                    snapshot[index].deposit = unit.deposit;
                }
            }
        }
    }
    // Resolve all units together, including collectors and opposing teams. Small
    // simulation steps prevent moving units from tunneling through one another.
    fn resolve_collisions(&mut self) {
        for _ in 0..48 {
            let mut overlap_found = false;
            for unit in &mut self.units {
                if !unit.on_field() {
                    continue;
                }
                let radius = unit.kind.radius();
                for building in self.buildings.iter().filter(|b| b.hp > 0.0) {
                    let (half_x, half_z) = building_half_size(building.kind);
                    let dx = unit.x - building.x;
                    let dz = unit.z - building.z;
                    let closest_x = dx.clamp(-half_x, half_x);
                    let closest_z = dz.clamp(-half_z, half_z);
                    let (ox, oz) = (dx - closest_x, dz - closest_z);
                    let distance = (ox * ox + oz * oz).sqrt();
                    if distance > 0.0 && distance < radius {
                        overlap_found = true;
                        unit.x += ox / distance * (radius - distance);
                        unit.z += oz / distance * (radius - distance);
                    } else if distance == 0.0 {
                        overlap_found = true;
                        // A newly spawned or displaced unit inside the footprint
                        // leaves through its nearest side.
                        let x_gap = half_x - dx.abs();
                        let z_gap = half_z - dz.abs();
                        if x_gap < z_gap {
                            unit.x =
                                building.x + if dx < 0.0 { -1.0 } else { 1.0 } * (half_x + radius);
                        } else {
                            unit.z =
                                building.z + if dz < 0.0 { -1.0 } else { 1.0 } * (half_z + radius);
                        }
                    }
                }
                unit.x = unit.x.clamp(-FIELD_EDGE, FIELD_EDGE);
            }
            for i in 0..self.units.len() {
                let (left, right) = self.units.split_at_mut(i + 1);
                let a = &mut left[i];
                if !a.on_field() {
                    continue;
                }
                for b in right.iter_mut().filter(|u| u.on_field()) {
                    let (dx, dz) = (b.x - a.x, b.z - a.z);
                    let distance = (dx * dx + dz * dz).sqrt();
                    let overlap = a.kind.radius() + b.kind.radius() - distance;
                    if overlap > 0.00001 {
                        overlap_found = true;
                        let (nx, nz) = if distance > 0.0001 {
                            (dx / distance, dz / distance)
                        } else {
                            (if a.id < b.id { 1.0 } else { -1.0 }, 0.0)
                        };
                        a.x = (a.x - nx * overlap * 0.5).clamp(-FIELD_EDGE, FIELD_EDGE);
                        a.z -= nz * overlap * 0.5;
                        b.x = (b.x + nx * overlap * 0.5).clamp(-FIELD_EDGE, FIELD_EDGE);
                        b.z += nz * overlap * 0.5;
                    }
                }
            }
            if !overlap_found {
                break;
            }
        }
    }
    fn combat_and_move(&mut self, dt: f32) {
        // Work from one snapshot so every unit acts simultaneously and targeting is deterministic.
        let snapshot = self.units.clone();
        let buildings = self.buildings.clone();
        let mut unit_damage = vec![0.0f32; snapshot.len()];
        let mut building_damage = vec![0.0f32; buildings.len()];
        let mut detonating = Vec::new();
        let player_retreat = self.mode == Mode::Retreat;
        let enemy_retreat = self.enemy_mode == Mode::Retreat;
        for (unit_index, unit) in self.units.iter_mut().enumerate() {
            if !unit.on_field() || unit.kind == UnitKind::Collector {
                continue;
            }
            navigation::hold(unit);
            unit.cooldown = (unit.cooldown - dt).max(0.0);
            // Trucks wait at their post and choose their own targets, also
            // while their side retreats.
            if unit.kind == UnitKind::Demolition {
                if demolition::drive(unit, dt, &snapshot, &buildings) {
                    detonating.push(unit_index);
                }
                continue;
            }
            let retreating = if unit.team == Team::Player {
                player_retreat
            } else {
                enemy_retreat
            };
            if retreating && distance_sq(unit.x, unit.z, unit.rally_x, unit.rally_z) > 1.0 {
                navigation::move_toward(
                    unit,
                    (unit.rally_x, unit.rally_z),
                    0.15,
                    dt,
                    &snapshot,
                    &buildings,
                    navigation::RightOfWay::Regroup,
                );
                continue;
            }
            let target_unit = snapshot
                .iter()
                .enumerate()
                .filter(|(_, v)| v.team != unit.team && v.on_field())
                .map(|(j, v)| (j, distance_sq(unit.x, unit.z, v.x, v.z)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let target_building = buildings
                .iter()
                .enumerate()
                .filter(|(_, b)| b.team != unit.team && b.hp > 0.0)
                .map(|(j, b)| (j, distance_sq(unit.x, unit.z, b.x, b.z)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let nearest_unit_distance = target_unit.map(|(_, d)| d).unwrap_or(f32::INFINITY);
            let nearest_building_distance =
                target_building.map(|(_, d)| d).unwrap_or(f32::INFINITY);
            // Units in reserve defend locally, but never chase away from the rally area.
            let range = unit.kind.range();
            let firing_target = snapshot
                .iter()
                .enumerate()
                .filter(|(_, v)| {
                    v.team != unit.team
                        && v.on_field()
                        && distance_sq(unit.x, unit.z, v.x, v.z) <= range * range
                })
                .max_by(|(_, a), (_, b)| {
                    let score = |v: &Unit| {
                        unit_fire_preference(
                            unit.kind,
                            v,
                            distance_sq(unit.x, unit.z, v.x, v.z).sqrt(),
                        )
                    };
                    score(a).total_cmp(&score(b))
                })
                .map(|(j, _)| j);
            let unit_in_range = firing_target.is_some();
            let building_range = range + 2.3;
            let building_in_range = nearest_building_distance <= building_range * building_range;
            if unit.cooldown <= 0.0 && (unit_in_range || building_in_range) {
                if unit_in_range {
                    let j = firing_target.unwrap();
                    unit_damage[j] += unit.kind.damage(Some(snapshot[j].kind));
                } else {
                    let (j, _) = target_building.unwrap();
                    building_damage[j] +=
                        if buildings[j].kind.is_pad_structure() && unit.kind == UnitKind::Soldier
                        {
                            24.0
                        } else {
                            unit.kind.damage(None)
                        };
                }
                let (target_id, target_x, target_y, target_z) = if let Some(j) = firing_target {
                    (snapshot[j].id, snapshot[j].x, 1.1, snapshot[j].z)
                } else {
                    let (j, _) = target_building.unwrap();
                    (buildings[j].id, buildings[j].x, 2.0, buildings[j].z)
                };
                self.shots.push(CombatShot {
                    id: self.next_shot_id,
                    time: self.time,
                    source_id: unit.id,
                    source_is_unit: true,
                    target_id,
                    target_is_unit: unit_in_range,
                    kind: unit.kind,
                    source_y: match unit.kind {
                        UnitKind::Tank => 1.7,
                        UnitKind::Rocket => 1.53,
                        _ => 1.1,
                    },
                    target_y,
                    x: unit.x,
                    z: unit.z,
                    target_x,
                    target_z,
                });
                self.next_shot_id += 1;
                unit.cooldown = unit.kind.interval();
            } else if !unit_in_range && !building_in_range {
                let direction = if unit.team == Team::Player { 1.0 } else { -1.0 };
                let engaged_enemy = if unit.state == UnitState::Gather
                    && unit.rally_z * direction > 27.5
                    && unit.z * direction >= 24.0
                {
                    snapshot
                        .iter()
                        .filter(|enemy| {
                            enemy.team != unit.team
                                && enemy.on_field()
                                && matches!(
                                    enemy.kind,
                                    UnitKind::Soldier | UnitKind::Rocket | UnitKind::Tank
                                )
                                && enemy.z * direction >= 14.0
                                && enemy.z * direction + range >= 27.0
                                && snapshot.iter().any(|ally| {
                                    ally.team == unit.team
                                        && ally.on_field()
                                        && ally.state == UnitState::Gather
                                        && !matches!(
                                            ally.kind,
                                            UnitKind::Collector | UnitKind::Demolition
                                        )
                                        && distance_sq(ally.x, ally.z, enemy.x, enemy.z)
                                            <= (enemy.kind.range() + 0.5).powi(2)
                                })
                        })
                        .min_by(|a, b| {
                            distance_sq(unit.x, unit.z, a.x, a.z)
                                .total_cmp(&distance_sq(unit.x, unit.z, b.x, b.z))
                        })
                        .map(|enemy| (enemy.x, enemy.z))
                } else {
                    None
                };
                let (destination, stop) = if let Some((ex, ez)) = engaged_enemy {
                    if (unit.x - ex).abs() > range * 0.3 {
                        (Some((ex, unit.rally_z)), 1.5)
                    } else {
                        (Some((ex, ez)), range * 0.95)
                    }
                } else if unit.state == UnitState::Gather {
                    (Some((unit.rally_x, unit.rally_z)), 0.15)
                } else if nearest_unit_distance <= nearest_building_distance {
                    (
                        target_unit.map(|(j, _)| (snapshot[j].x, snapshot[j].z)),
                        range * 0.95,
                    )
                } else {
                    (
                        target_building.map(|(j, _)| (buildings[j].x, buildings[j].z)),
                        building_range * 0.95,
                    )
                };
                if let Some((x, z)) = destination {
                    let right_of_way = if unit.state == UnitState::Gather {
                        navigation::RightOfWay::Regroup
                    } else {
                        navigation::RightOfWay::Assault
                    };
                    navigation::move_toward(
                        unit,
                        (x, z),
                        stop,
                        dt,
                        &snapshot,
                        &buildings,
                        right_of_way,
                    );
                }
            }
        }
        // Command centers provide short-range point defense to prevent runaway snowballs.
        for b in &mut self.buildings {
            b.cooldown = (b.cooldown - dt).max(0.0);
            if b.kind == BuildingKind::Emplacement {
                if b.construction_remaining > 0.0 {
                    b.construction_remaining = (b.construction_remaining - dt).max(0.0);
                    continue;
                }
                // Prefer armor; rotate at a bounded speed so close infantry can
                // overwhelm an unsupported gun. Never target hidden garrisons.
                if let Some((j, target)) = snapshot
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| {
                        u.team != b.team
                            && u.on_field()
                            && distance_sq(b.x, b.z, u.x, u.z) <= EMPLACEMENT_RANGE.powi(2)
                    })
                    .max_by(|(_, a), (_, c)| {
                        let score = |u: &Unit| {
                            emplacement_preference(u.kind, distance_sq(b.x, b.z, u.x, u.z))
                        };
                        score(a).total_cmp(&score(c))
                    })
                {
                    let desired = (b.x - target.x).atan2(b.z - target.z);
                    let delta = angle_delta(desired, b.facing);
                    b.facing +=
                        delta.clamp(-dt * EMPLACEMENT_TURN_RATE, dt * EMPLACEMENT_TURN_RATE);
                    if angle_delta(desired, b.facing).abs() <= 0.12 && b.cooldown <= 0.0 {
                        unit_damage[j] += emplacement_damage(target.kind);
                        // High-explosive shells also catch troops bunched
                        // around the target. Armor is unaffected by splash.
                        for (k, other) in snapshot.iter().enumerate() {
                            if k != j
                                && other.team != b.team
                                && other.on_field()
                                && matches!(other.kind, UnitKind::Soldier | UnitKind::Rocket)
                                && distance_sq(target.x, target.z, other.x, other.z)
                                    <= EMPLACEMENT_SPLASH_RADIUS.powi(2)
                            {
                                unit_damage[k] +=
                                    emplacement_damage(other.kind) * EMPLACEMENT_SPLASH_SHARE;
                            }
                        }
                        self.shots.push(CombatShot {
                            id: self.next_shot_id,
                            time: self.time,
                            source_id: b.id,
                            source_is_unit: false,
                            target_id: target.id,
                            target_is_unit: true,
                            kind: UnitKind::Tank,
                            source_y: 1.8,
                            target_y: 1.1,
                            x: b.x,
                            z: b.z,
                            target_x: target.x,
                            target_z: target.z,
                        });
                        self.next_shot_id += 1;
                        b.cooldown = EMPLACEMENT_INTERVAL;
                    }
                }
                continue;
            }
            if b.kind == BuildingKind::Command && b.cooldown <= 0.0 {
                if let Some((j, _)) = snapshot
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| {
                        u.team != b.team
                            && u.on_field()
                            && distance_sq(b.x, b.z, u.x, u.z) < COMMAND_RANGE * COMMAND_RANGE
                    })
                    .map(|(j, u)| (j, distance_sq(b.x, b.z, u.x, u.z)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                {
                    unit_damage[j] += COMMAND_DAMAGE;
                    self.shots.push(CombatShot {
                        id: self.next_shot_id,
                        time: self.time,
                        source_id: b.id,
                        source_is_unit: false,
                        target_id: snapshot[j].id,
                        target_is_unit: true,
                        kind: UnitKind::Soldier,
                        source_y: 4.4,
                        target_y: 1.1,
                        x: b.x,
                        z: b.z,
                        target_x: snapshot[j].x,
                        target_z: snapshot[j].z,
                    });
                    self.next_shot_id += 1;
                    b.cooldown = COMMAND_INTERVAL;
                }
            }
        }
        for (u, damage) in self.units.iter_mut().zip(unit_damage) {
            u.hp -= damage;
            if u.hp > 0.0 && u.hp < u.max_hp {
                u.triaged = true;
            }
        }
        for (b, damage) in self.buildings.iter_mut().zip(building_damage) {
            b.hp -= damage;
        }
        for i in detonating {
            self.units[i].hp = 0.0;
        }
        // Resolve deaths before cleanup, including trucks killed by another blast.
        // Mark each source first so simultaneous attack/death only explodes once.
        loop {
            let source = self.units.iter().position(|u| {
                u.kind == UnitKind::Demolition
                    && u.state != UnitState::Garrison
                    && u.hp <= 0.0
                    && !u.detonated
            });
            let Some(i) = source else { break };
            self.units[i].detonated = true;
            let (x, z) = (self.units[i].x, self.units[i].z);
            self.explosions.push(Explosion {
                id: self.next_shot_id,
                time: self.time,
                x,
                z,
                radius: DEMOLITION_RADIUS,
            });
            self.next_shot_id += 1;
            for u in &mut self.units {
                if u.on_field() {
                    u.hp -= demolition_damage(distance_sq(x, z, u.x, u.z).sqrt());
                    if u.hp > 0.0 && u.hp < u.max_hp {
                        u.triaged = true;
                    }
                }
            }
            for b in &mut self.buildings {
                if b.hp > 0.0 {
                    b.hp -= demolition_damage(demolition::footprint_distance(b, x, z));
                }
            }
        }
        // Occupants are protected while their building stands and lost with it.
        for u in &mut self.units {
            if u.state == UnitState::Garrison
                && !self
                    .buildings
                    .iter()
                    .any(|b| Some(b.id) == u.garrison && b.hp > 0.0)
            {
                u.hp = 0.0;
            }
        }
        for (before, after) in snapshot.iter().zip(&self.units) {
            if before.hp > 0.0 && after.hp <= 0.0 {
                if after.team == Team::Enemy {
                    self.player_kills += 1;
                } else {
                    self.enemy_kills += 1;
                }
            }
        }
        for (before, after) in buildings.iter().zip(&self.buildings) {
            if before.hp > 0.0 && after.hp <= 0.0 {
                if after.team == Team::Enemy {
                    self.player_kills += 1;
                } else {
                    self.enemy_kills += 1;
                }
            }
        }
    }
}

// Individual ejection and mode-wide release use the same exit and deployment state.
fn deploy_garrisoned_unit(unit: &mut Unit, buildings: &[Building], mode: Mode) -> bool {
    let Some(building) = buildings
        .iter()
        .find(|b| Some(b.id) == unit.garrison && b.team == unit.team && b.hp > 0.0)
    else {
        return false;
    };
    let direction = if unit.team == Team::Player { 1.0 } else { -1.0 };
    let (_, half_z) = building_half_size(building.kind);
    unit.x = building.x;
    unit.z = building.z - direction * (half_z + unit.kind.radius() + 0.3);
    unit.garrison = None;
    unit.state = if unit.kind == UnitKind::Collector {
        UnitState::Harvest
    } else if mode == Mode::Attack {
        UnitState::Attack
    } else {
        UnitState::Gather
    };
    unit.triaged = true;
    unit.navigation = navigation::Navigation::default();
    true
}

const UNLOAD_REACH: f32 = 5.4;
const UNLOAD_DURATION: f32 = 2.0;
const MINING_REACH: f32 = 3.0;
// Deposit choice is weighed in driving distance per load. Collectors working
// the same deposit crowd its mining spots, and collectors on the same flank
// of the field share the one-lane gap beside the factory or barracks, where
// they stop to let each other through.
const SHARED_DEPOSIT: f32 = 3.0;
const SHARED_FLANK: f32 = 18.0;
// After a delivery, a collector changes deposits only for this gain per load.
const SWITCH_GAIN: f32 = 2.0;

fn depot_unload_point(b: &Building) -> (f32, f32) {
    (b.x + b.x.signum() * 3.5, b.z)
}

fn drop_off_for_deposit(
    flank_east: bool,
    team: Team,
    refinery: &Building,
    buildings: &[Building],
    same_flank_others: usize,
) -> ((f32, f32), f32, bool) {
    if same_flank_others == 0 {
        if let Some(depot) = buildings.iter().find(|b| {
            b.team == team
                && b.kind == BuildingKind::OreDepot
                && b.hp > 0.0
                && b.construction_remaining <= 0.0
                && (b.x > refinery.x) == flank_east
        }) {
            return (depot_unload_point(depot), ORE_DEPOT_UNLOAD_REACH, true);
        }
    }
    ((refinery.x, refinery.z), UNLOAD_REACH, false)
}

/// The deposit for a collector's next load: the cheapest per load, counting
/// the drive to it from where the collector is and on to the drop-off by road,
/// the other collectors sharing it or its flank, and how much of a load it
/// still holds once those working it have theirs.
fn choose_deposit(
    ore: &[OreDeposit],
    unit: &Unit,
    refinery: &Building,
    units: &[Unit],
    buildings: &[Building],
    current: Option<usize>,
) -> Option<usize> {
    let roads = navigation::Roads::new(buildings, unit);
    let here = (unit.x, unit.z);
    let east = |o: &OreDeposit| o.x > refinery.x;
    let others: Vec<_> = units
        .iter()
        .filter(|u| u.id != unit.id && u.kind == UnitKind::Collector && u.on_field())
        .filter_map(|u| {
            let id = u.deposit?;
            ore.iter()
                .find(|o| o.id == id && o.amount > 0.0)
                .map(|o| (u, o))
        })
        .collect();
    let cost = |i: usize| {
        let o = &ore[i];
        let at = (o.x, o.z);
        let flank_east = east(o);
        let sharing = others.iter().filter(|(_, d)| d.id == o.id).count();
        let flank = others
            .iter()
            .filter(|(u, d)| u.team == unit.team && east(d) == flank_east)
            .count();
        let (drop_point, drop_reach, using_depot) =
            drop_off_for_deposit(flank_east, unit.team, refinery, buildings, flank);
        let trip = roads.distance(at, drop_point, drop_reach);
        let reach = roads.distance(here, at, MINING_REACH);
        let reserved: f32 = others
            .iter()
            .filter(|(u, d)| d.id == o.id && !u.returning)
            .map(|(u, _)| COLLECTOR_CAPACITY - u.cargo)
            .sum();
        let load = ((o.amount - reserved) / COLLECTOR_CAPACITY).clamp(0.1, 1.0);
        let flank_penalty = if using_depot {
            0.0
        } else {
            flank as f32 * SHARED_FLANK
        };
        let drive = reach + trip + sharing as f32 * SHARED_DEPOSIT + flank_penalty;
        drive / load - if current == Some(i) { SWITCH_GAIN } else { 0.0 }
    };
    (0..ore.len())
        .filter(|&i| ore[i].amount > 0.0)
        .map(|i| (i, cost(i)))
        .filter(|(_, c)| c.is_finite())
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

// A collector with a part load fills up at `next` first when the detour is
// shorter than the unused share of a round trip from there.
fn tops_up(
    ore: &[OreDeposit],
    unit: &Unit,
    next: &OreDeposit,
    refinery: &Building,
    units: &[Unit],
    buildings: &[Building],
) -> bool {
    let roads = navigation::Roads::new(buildings, unit);
    let (here, at) = ((unit.x, unit.z), (next.x, next.z));
    let same_flank_others = |east_flank: bool| {
        units
            .iter()
            .filter(|u| {
                u.id != unit.id
                    && u.team == unit.team
                    && u.kind == UnitKind::Collector
                    && u.on_field()
            })
            .filter_map(|u| {
                let id = u.deposit?;
                ore.iter().find(|o| o.id == id && o.amount > 0.0)
            })
            .filter(|o| (o.x > refinery.x) == east_flank)
            .count()
    };
    let (next_drop, next_reach, _) = drop_off_for_deposit(
        next.x > refinery.x,
        unit.team,
        refinery,
        buildings,
        same_flank_others(next.x > refinery.x),
    );
    let (here_drop, here_reach, _) = drop_off_for_deposit(
        unit.x > refinery.x,
        unit.team,
        refinery,
        buildings,
        same_flank_others(unit.x > refinery.x),
    );
    let trip = roads.distance(at, next_drop, next_reach);
    let direct = roads
        .distance(here, (refinery.x, refinery.z), UNLOAD_REACH)
        .min(roads.distance(here, here_drop, here_reach));
    let detour = roads.distance(here, at, MINING_REACH) + trip - direct;
    detour < (1.0 - unit.cargo / COLLECTOR_CAPACITY) * 2.0 * trip
}

fn demolition_damage(distance: f32) -> f32 {
    DEMOLITION_DAMAGE
        * ((DEMOLITION_RADIUS - distance) / (DEMOLITION_RADIUS - DEMOLITION_CORE)).clamp(0.0, 1.0)
}

fn building_half_size(kind: BuildingKind) -> (f32, f32) {
    match kind {
        BuildingKind::Command => (3.65, 3.3),
        BuildingKind::Barracks => (2.85, 2.65),
        BuildingKind::Factory => (3.225, 3.05),
        BuildingKind::Refinery => (3.55, 2.8),
        BuildingKind::Emplacement | BuildingKind::OreDepot => (1.7, 1.7),
    }
}

fn emplacement_damage(kind: UnitKind) -> f32 {
    match kind {
        UnitKind::Tank => 100.0,
        UnitKind::Collector | UnitKind::Demolition => 50.0,
        UnitKind::Soldier | UnitKind::Rocket => 34.0,
    }
}

/// Units fire on the target in range they prefer most: the most damage,
/// slightly favoring nearer targets.
fn fire_preference(shooter: UnitKind, target: UnitKind, distance: f32) -> f32 {
    shooter.damage(Some(target)) / (1.0 + distance / shooter.range() * 0.3)
}

/// Focus fire onto visibly Damaged or Critical targets within the same class
/// without overriding rock-paper-scissors counter priorities.
fn unit_fire_preference(shooter: UnitKind, target: &Unit, distance: f32) -> f32 {
    let health = (target.hp / target.max_hp).clamp(0.0, 1.0);
    let finish = if health <= DAMAGED_HEALTH {
        1.0 + (1.0 - health) * 0.15
    } else {
        1.0
    };
    fire_preference(shooter, target.kind, distance) * finish
}

fn triage_tier(u: &Unit) -> u8 {
    if u.state == UnitState::Garrison {
        return 9;
    }
    let health = (u.hp / u.max_hp).clamp(0.0, 1.0);
    if health > DAMAGED_HEALTH {
        match u.kind {
            UnitKind::Tank => 0,
            UnitKind::Soldier => 1,
            UnitKind::Rocket => 2,
            _ => 9,
        }
    } else if health > CRITICAL_HEALTH {
        match u.kind {
            UnitKind::Tank => 3,
            UnitKind::Rocket => 4,
            UnitKind::Soldier => 5,
            _ => 9,
        }
    } else {
        match u.kind {
            UnitKind::Tank => 6,
            UnitKind::Rocket => 7,
            UnitKind::Soldier => 8,
            _ => 9,
        }
    }
}

impl Game {
    fn update_rally_formation(&mut self, team: Team) {
        let mut indices: Vec<usize> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| {
                u.team == team
                    && u.hp > 0.0
                    && !matches!(u.kind, UnitKind::Collector | UnitKind::Demolition)
                    && matches!(u.state, UnitState::Gather | UnitState::Garrison)
            })
            .map(|(i, _)| i)
            .collect();
        if indices.len() <= 1
            || !self
                .units
                .iter()
                .any(|u| u.team == team && u.hp > 0.0 && u.triaged)
        {
            return;
        }
        indices.sort_by(|&a, &b| {
            triage_tier(&self.units[a])
                .cmp(&triage_tier(&self.units[b]))
                .then_with(|| self.units[a].id.cmp(&self.units[b].id))
        });
        let direction = if team == Team::Player { 1.0 } else { -1.0 };
        for (row, chunk) in indices.chunks_mut(7).enumerate() {
            chunk.sort_by(|&a, &b| {
                self.units[a]
                    .x
                    .total_cmp(&self.units[b].x)
                    .then_with(|| self.units[a].id.cmp(&self.units[b].id))
            });
            for (col, &i) in chunk.iter().enumerate() {
                self.units[i].rally_x = (col as f32 - 3.0) * 3.4;
                self.units[i].rally_z = direction * (27.0 + (row.min(3) as f32) * 2.2);
            }
        }
    }
}

// Guns prefer armor; within a class, the nearest target.
fn emplacement_preference(target: UnitKind, distance_sq: f32) -> f32 {
    emplacement_damage(target) * 100.0 - distance_sq
}

fn angle_delta(target: f32, facing: f32) -> f32 {
    (target - facing + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI
}

fn unit_index(kind: UnitKind) -> usize {
    match kind {
        UnitKind::Soldier => 0,
        UnitKind::Rocket => 1,
        UnitKind::Tank => 2,
        UnitKind::Demolition => 3,
        UnitKind::Collector => unreachable!("collectors are excluded from army composition"),
    }
}
fn progress_queue(queue: &mut Vec<UnitKind>, progress: &mut f32, dt: f32) -> Option<UnitKind> {
    if let Some(kind) = queue.first().copied() {
        *progress += dt / kind.build_time();
        if *progress >= 1.0 {
            *progress = 0.0;
            queue.remove(0);
            return Some(kind);
        }
    } else {
        *progress = 0.0;
    }
    None
}
fn distance_sq(x: f32, z: f32, other_x: f32, other_z: f32) -> f32 {
    (x - other_x).powi(2) + (z - other_z).powi(2)
}

#[cfg(test)]
mod tests {
    #[test]
    fn garrisons_and_queues_share_nine_slots_per_producer_and_team() {
        for team in [Team::Player, Team::Enemy] {
            for kind in [UnitKind::Soldier, UnitKind::Tank] {
                let mut g = Game::new();
                g.units.clear();
                g.ai_decision_timer = 1000.0;
                g.credits = CREDIT_CAP;
                g.ai_credits = CREDIT_CAP;
                g.set_team_mode(team, Mode::Retreat);
                for _ in 0..9 {
                    g.queue_unit(team, kind);
                }
                let producer = kind.production_building();
                assert_eq!(g.production_queue(team, producer).len(), 9);
                for _ in 0..800 {
                    g.update(0.05);
                    assert_eq!(g.occupied_production_slots(team, producer), 9);
                    let queued = g.production_queue(team, producer).len();
                    let credits = (g.credits, g.ai_credits);
                    g.queue_unit(team, kind);
                    assert_eq!(g.production_queue(team, producer).len(), queued);
                    assert_eq!((g.credits, g.ai_credits), credits);
                }
                assert!(g.production_queue(team, producer).is_empty());
                assert_eq!(
                    g.units
                        .iter()
                        .filter(|u| u.team == team && u.state == UnitState::Garrison)
                        .count(),
                    9
                );
                // The other producer and opposing team still have their own slots.
                let other_kind = if kind == UnitKind::Soldier {
                    UnitKind::Tank
                } else {
                    UnitKind::Soldier
                };
                g.queue_unit(team, other_kind);
                assert_eq!(
                    g.production_queue(team, other_kind.production_building())
                        .len(),
                    1
                );
                let opponent = if team == Team::Player {
                    Team::Enemy
                } else {
                    Team::Player
                };
                g.queue_unit(opponent, kind);
                assert_eq!(g.production_queue(opponent, producer).len(), 1);
            }
        }
    }

    #[test]
    fn individual_ejection_preserves_retreat_and_frees_only_its_slot() {
        let mut g = Game::new();
        g.units.clear();
        g.credits = CREDIT_CAP;
        g.set_mode("retreat");
        for kind in [
            UnitKind::Soldier,
            UnitKind::Rocket,
            UnitKind::Tank,
            UnitKind::Demolition,
            UnitKind::Collector,
        ] {
            g.spawn(Team::Player, kind);
        }
        for _ in 0..7 {
            g.train("soldier");
        }
        g.barracks_progress = 0.5;
        let ids: Vec<_> = g.units.iter().map(|u| u.id).collect();
        for (index, id) in ids.iter().enumerate() {
            let credits = g.credits;
            g.eject_garrisoned(*id);
            assert_eq!(g.mode, Mode::Retreat);
            assert_eq!(g.credits, credits);
            assert_eq!(g.barracks_progress, 0.5);
            assert_eq!(g.units.len(), ids.len());
            let unit = g.units.iter().find(|u| u.id == *id).unwrap();
            assert_eq!(unit.garrison, None);
            assert_eq!(
                unit.state,
                if unit.kind == UnitKind::Collector {
                    UnitState::Harvest
                } else {
                    UnitState::Gather
                }
            );
            for building in &g.buildings {
                let (hx, hz) = building_half_size(building.kind);
                let dx = ((unit.x - building.x).abs() - hx).max(0.0);
                let dz = ((unit.z - building.z).abs() - hz).max(0.0);
                assert!(dx * dx + dz * dz >= (unit.kind.radius() - 0.01).powi(2));
            }
            assert!(g
                .units
                .iter()
                .filter(|u| ids[index + 1..].contains(&u.id))
                .all(|u| u.state == UnitState::Garrison));
            if index == 0 {
                g.train("soldier");
                assert_eq!(g.barracks_queue.len(), 8);
                assert_eq!(
                    g.occupied_production_slots(Team::Player, BuildingKind::Barracks),
                    9
                );
            }
        }
    }

    #[test]
    fn invalid_ejections_do_not_release_units_or_change_resources() {
        let mut g = Game::new();
        g.units.clear();
        g.set_mode("retreat");
        g.set_team_mode(Team::Enemy, Mode::Retreat);
        g.spawn(Team::Player, UnitKind::Soldier);
        g.spawn(Team::Enemy, UnitKind::Soldier);
        let id = g.units[0].id;
        let credits = g.credits;
        g.eject_garrisoned(u32::MAX);
        g.eject_garrisoned(g.units[1].id);
        g.demo = true;
        g.eject_garrisoned(id);
        g.demo = false;
        g.outcome = Outcome::Victory;
        g.eject_garrisoned(id);
        g.outcome = Outcome::Playing;
        let host = g.units[0].garrison;
        g.buildings
            .iter_mut()
            .find(|b| Some(b.id) == host)
            .unwrap()
            .hp = 0.0;
        g.eject_garrisoned(id);
        assert!(g.units.iter().all(|u| u.state == UnitState::Garrison));
        assert_eq!(g.credits, credits);
    }

    #[test]
    fn production_queues_hold_nine_units_for_both_teams() {
        for team in [Team::Player, Team::Enemy] {
            for kind in [UnitKind::Soldier, UnitKind::Tank] {
                let mut g = Game::new();
                g.credits = CREDIT_CAP;
                g.ai_credits = CREDIT_CAP;
                for _ in 0..10 {
                    g.queue_unit(team, kind);
                }
                assert_eq!(
                    g.production_queue(team, kind.production_building()).len(),
                    9
                );
                let credits = if team == Team::Player {
                    g.credits
                } else {
                    g.ai_credits
                };
                assert_eq!(credits, CREDIT_CAP - 9.0 * kind.cost());
            }
        }
    }

    #[test]
    fn cancel_training_refunds_and_only_resets_active_production() {
        let mut g = Game::new();
        g.train("soldier");
        g.train("rocket");
        g.train("soldier");
        g.barracks_progress = 1.0;
        g.cancel_training("barracks", 1);
        assert_eq!(g.barracks_queue, vec![UnitKind::Soldier; 2]);
        assert_eq!(g.barracks_progress, 1.0);
        assert_eq!(g.credits, STARTING_CREDITS - 120.0);
        g.cancel_training("barracks", 0);
        assert_eq!(g.barracks_progress, 0.0);
        g.update(0.1);
        assert_eq!(g.barracks_queue, vec![UnitKind::Soldier]);
        g.cancel_training("barracks", 0);
        assert!(g.barracks_queue.is_empty());
        assert_eq!(g.barracks_progress, 0.0);

        g.train("demolition");
        g.factory_progress = 3.0;
        g.cancel_training("factory", 0);
        assert_eq!(g.factory_progress, 0.0);
        g.train("demolition");
        assert_eq!(g.factory_queue, vec![UnitKind::Demolition]);
        g.credits = CREDIT_CAP - 1.0;
        g.cancel_training("factory", 0);
        assert_eq!(g.credits, CREDIT_CAP);
    }

    #[test]
    fn invalid_or_disabled_cancellations_do_not_change_state() {
        let mut g = Game::new();
        g.train("tank");
        g.factory_progress = 1.0;
        let credits = g.credits;
        g.cancel_training("factory", 1);
        g.cancel_training("command", 0);
        g.cancel_training("barracks", 0);
        g.demo = true;
        g.cancel_training("factory", 0);
        g.demo = false;
        g.outcome = Outcome::Victory;
        g.cancel_training("factory", 0);
        assert_eq!(g.factory_queue, vec![UnitKind::Tank]);
        assert_eq!(g.factory_progress, 1.0);
        assert_eq!(g.credits, credits);
    }

    fn isolated_units(kinds: &[(Team, UnitKind, f32, f32)]) -> Game {
        let mut g = Game::new();
        g.units.clear();
        g.buildings.clear();
        for &(team, kind, x, z) in kinds {
            g.spawn(team, kind);
            let u = g.units.last_mut().unwrap();
            u.x = x;
            u.z = z;
            u.rally_x = x;
            u.rally_z = z;
            u.cooldown = 0.0;
        }
        g
    }

    #[test]
    fn demo_commanders_produce_mine_deploy_and_fight_without_input() {
        let mut g = Game::demo_with_seed(1941);
        assert_eq!(g.credits, g.ai_credits);
        let first_new_id = g.next_id;
        for _ in 0..400 {
            g.update(0.05);
        }
        for team in [Team::Player, Team::Enemy] {
            assert!(g
                .units
                .iter()
                .any(|u| u.team == team && u.id >= first_new_id));
            assert!(g
                .units
                .iter()
                .any(|u| u.team == team && u.kind == UnitKind::Collector));
            assert!(g
                .units
                .iter()
                .any(|u| u.team == team && u.state == UnitState::Attack));
        }
        for _ in 0..1400 {
            g.update(0.05);
        }
        assert!(g.player_kills > 0, "blue AI must engage the red army");
        assert!(g.enemy_kills > 0, "red AI must engage the blue army");
        assert!(g.ore.iter().any(|o| o.amount < o.max_amount));
        assert!((0.0..=CREDIT_CAP).contains(&g.credits));
        assert!((0.0..=CREDIT_CAP).contains(&g.ai_credits));
    }

    #[test]
    fn demo_ignores_player_commands_and_normal_matches_remain_controllable() {
        let mut g = Game::demo_with_seed(5);
        let initial = serde_json::to_string(&g).unwrap();
        let ids: Vec<_> = g.units.iter().map(|u| u.id).collect();
        g.train("tank");
        g.set_mode("attack");
        g.attack_selected(&ids);
        assert_eq!(serde_json::to_string(&g).unwrap(), initial);

        let mut normal = Game::with_seed(5);
        normal.train("tank");
        normal.set_mode("attack");
        assert!(!normal.demo);
        assert_eq!(normal.factory_queue, vec![UnitKind::Tank]);
        assert_eq!(normal.mode, Mode::Attack);
        assert_eq!(normal.time, 0.0);
    }

    #[test]
    fn demo_stops_when_either_side_is_eliminated() {
        for loser in [Team::Player, Team::Enemy] {
            let mut g = Game::demo_with_seed(26);
            g.units.retain(|u| u.team != loser);
            g.buildings.retain(|b| b.team != loser);
            g.update(0.05);
            assert_eq!(
                g.outcome,
                if loser == Team::Player {
                    Outcome::Defeat
                } else {
                    Outcome::Victory
                }
            );
            let finished = serde_json::to_string(&g).unwrap();
            g.update(0.25);
            assert_eq!(serde_json::to_string(&g).unwrap(), finished);
        }
    }

    #[test]
    fn demolition_reserves_one_slot_per_team_and_can_be_replaced_after_death() {
        let mut g = Game::new();
        g.train("demolition");
        assert_eq!(g.credits, 250.0);
        assert_eq!(g.factory_queue, vec![UnitKind::Demolition]);
        g.train("demolition");
        assert_eq!(g.credits, 250.0);
        assert_eq!(g.factory_queue.len(), 1);
        g.ai_decision_timer = 1000.0;
        for _ in 0..119 {
            g.update(0.05);
        }
        assert!(!g.units.iter().any(|u| u.kind == UnitKind::Demolition));
        for _ in 0..2 {
            g.update(0.05);
        }
        assert!(g.factory_queue.is_empty());
        assert!(g.has_demolition(Team::Player));
        let credits = g.credits;
        g.train("demolition");
        g.spawn(Team::Player, UnitKind::Demolition);
        assert_eq!(g.credits, credits);
        assert!(g.factory_queue.is_empty());
        g.spawn(Team::Enemy, UnitKind::Demolition);
        assert_eq!(
            g.units
                .iter()
                .filter(|u| u.kind == UnitKind::Demolition)
                .count(),
            2
        );
        g.units
            .iter_mut()
            .find(|u| u.team == Team::Player && u.kind == UnitKind::Demolition)
            .unwrap()
            .hp = 0.0;
        g.update(0.05);
        g.train("demolition");
        assert_eq!(g.factory_queue, vec![UnitKind::Demolition]);
        assert_eq!(g.credits, credits + 1.2 - 250.0);
    }

    #[test]
    fn demolition_training_requires_factory_money_and_queue_space() {
        let mut g = Game::new();
        g.credits = 249.0;
        g.train("demolition");
        assert!(g.factory_queue.is_empty());
        assert_eq!(g.credits, 249.0);
        g.credits = 500.0;
        g.factory_queue = vec![UnitKind::Tank; QUEUE_LIMIT];
        g.train("demolition");
        assert_eq!(g.factory_queue.len(), QUEUE_LIMIT);
        assert_eq!(g.credits, 500.0);
        g.factory_queue.clear();
        g.buildings
            .retain(|b| b.team != Team::Player || b.kind != BuildingKind::Factory);
        g.train("demolition");
        assert!(g.factory_queue.is_empty());
        assert_eq!(g.credits, 500.0);
    }

    #[test]
    fn demolition_damage_is_fifty_percent_stronger_across_the_same_radius() {
        for (distance, previous_damage) in [
            (0.0, 300.0),
            (2.0, 300.0),
            (3.0, 240.0),
            (4.0, 180.0),
            (6.0, 60.0),
            (7.0, 0.0),
            (8.0, 0.0),
        ] {
            assert!((demolition_damage(distance) - previous_damage * 1.5).abs() < 0.001);
        }
    }

    #[test]
    fn death_blast_hits_both_teams_collectors_and_buildings_with_falloff() {
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Demolition, 0.0, 0.0),
            (Team::Player, UnitKind::Collector, -3.0, 0.0),
            (Team::Enemy, UnitKind::Collector, 3.0, 0.0),
            (Team::Enemy, UnitKind::Collector, 6.0, 0.0),
            (Team::Player, UnitKind::Collector, -7.0, 0.0),
            (Team::Enemy, UnitKind::Collector, 8.0, 0.0),
        ]);
        g.units[0].hp = 0.0;
        for team in [Team::Player, Team::Enemy] {
            g.add_building(
                team,
                BuildingKind::Factory,
                0.0,
                if team == Team::Player { 5.0 } else { -5.0 },
                1000.0,
            );
        }
        g.add_building(Team::Enemy, BuildingKind::Factory, 14.0, 0.0, 1000.0);
        g.combat_and_move(0.05);
        assert_eq!(g.explosions.len(), 1);
        assert_eq!(g.explosions[0].radius, DEMOLITION_RADIUS);
        assert!(g.units[1].hp <= 0.0 && g.units[2].hp <= 0.0);
        assert_eq!(g.units[3].hp, 130.0);
        assert_eq!(g.units[4].hp, 220.0);
        assert_eq!(g.units[5].hp, 220.0);
        assert_eq!(g.buildings[0].hp, 550.0);
        assert_eq!(g.buildings[1].hp, 550.0);
        assert_eq!(g.buildings[2].hp, 1000.0);
        let deaths = (g.player_kills, g.enemy_kills);
        g.combat_and_move(0.05);
        assert_eq!(g.explosions.len(), 1, "a corpse must not explode again");
        assert_eq!((g.player_kills, g.enemy_kills), deaths);
    }

    #[test]
    fn friendly_factory_destroyed_by_blast_loses_production_and_events_expire() {
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Demolition, 4.8, 0.0),
            (Team::Enemy, UnitKind::Collector, 15.0, 0.0),
        ]);
        g.add_building(Team::Player, BuildingKind::Factory, 0.0, 0.0, 200.0);
        g.add_building(Team::Player, BuildingKind::Barracks, -15.0, 20.0, 800.0);
        g.units[0].hp = 0.0;
        g.factory_queue.push(UnitKind::Tank);
        g.factory_progress = 0.5;
        g.ai_decision_timer = 1000.0;
        g.update(0.05);
        assert!(!g.alive_building(Team::Player, BuildingKind::Factory));
        assert!(g.factory_queue.is_empty());
        assert_eq!(g.factory_progress, 0.0);
        assert_eq!(g.explosions.len(), 1);
        for _ in 0..21 {
            g.update(0.05);
        }
        assert!(g.explosions.is_empty());
    }

    #[test]
    fn attack_and_lethal_hit_detonate_once_and_do_not_emit_a_projectile() {
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Demolition, 0.0, 0.0),
            (Team::Enemy, UnitKind::Tank, 3.0, 0.0),
        ]);
        g.units[0].hp = 1.0;
        g.combat_and_move(0.05);
        assert!(g.units[0].hp <= 0.0);
        assert!(
            g.units[1].hp <= 0.0,
            "the stronger blast kills a tank at close range"
        );
        assert_eq!(g.explosions.len(), 1);
        assert!(g.shots.iter().all(|shot| shot.kind != UnitKind::Demolition));
    }

    #[test]
    fn blast_chains_to_opposing_truck_once_and_reaches_units_beyond_first_radius() {
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Demolition, 0.0, 0.0),
            (Team::Enemy, UnitKind::Demolition, 4.0, 0.0),
            (Team::Player, UnitKind::Collector, 8.0, 0.0),
        ]);
        g.units[0].hp = 0.0;
        g.combat_and_move(0.05);
        assert!(g.units[1].hp <= 0.0);
        assert_eq!(g.explosions.len(), 2);
        assert!(g.units[2].hp <= 0.0);
        g.combat_and_move(0.05);
        assert_eq!(g.explosions.len(), 2);
    }

    #[test]
    fn demolition_reaches_each_structure_footprint_without_stalling() {
        for kind in [
            BuildingKind::Command,
            BuildingKind::Barracks,
            BuildingKind::Factory,
            BuildingKind::Refinery,
        ] {
            for (x, z) in [(12.0, 0.0), (0.0, 12.0), (12.0, 12.0)] {
                let mut g = isolated_units(&[(Team::Player, UnitKind::Demolition, x, z)]);
                g.units[0].state = UnitState::Attack;
                g.add_building(Team::Enemy, kind, 0.0, 0.0, 1000.0);
                g.buildings[0].cooldown = 1000.0;
                for _ in 0..180 {
                    g.combat_and_move(0.05);
                    g.resolve_collisions();
                    if !g.explosions.is_empty() {
                        break;
                    }
                }
                assert_eq!(
                    g.explosions.len(),
                    1,
                    "truck stalled approaching {kind:?} from {x}, {z}"
                );
                assert!((549.9..=551.0).contains(&g.buildings[0].hp));
            }
        }
    }

    #[test]
    fn demolition_balance_rewards_clusters_but_rockets_stop_an_unsupported_charge() {
        // A 250-credit truck can beat 300 credits of tightly clustered rifles.
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Demolition, 0.0, 0.0),
            (Team::Enemy, UnitKind::Soldier, -2.0, -2.0),
            (Team::Enemy, UnitKind::Soldier, 0.0, -2.0),
            (Team::Enemy, UnitKind::Soldier, 2.0, -2.0),
            (Team::Enemy, UnitKind::Soldier, -1.0, -4.0),
            (Team::Enemy, UnitKind::Soldier, 1.0, -4.0),
        ]);
        g.combat_and_move(0.05);
        assert!(g.units.iter().all(|u| u.hp <= 0.0));
        // Three rockets alone cannot stop a truck before it closes, but with
        // two tanks their first volley destroys it outside its blast radius.
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Demolition, 0.0, 10.0),
            (Team::Enemy, UnitKind::Rocket, -2.5, 0.0),
            (Team::Enemy, UnitKind::Rocket, 0.0, 0.0),
            (Team::Enemy, UnitKind::Rocket, 2.5, 0.0),
        ]);
        g.units[0].state = UnitState::Attack;
        for _ in 0..100 {
            g.combat_and_move(0.05);
            g.resolve_collisions();
        }
        assert!(g.units[1..].iter().all(|u| u.hp <= 0.0));
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Demolition, 0.0, 12.0),
            (Team::Enemy, UnitKind::Rocket, -2.5, 0.0),
            (Team::Enemy, UnitKind::Rocket, 0.0, 0.0),
            (Team::Enemy, UnitKind::Rocket, 2.5, 0.0),
            (Team::Enemy, UnitKind::Tank, -5.5, 0.0),
            (Team::Enemy, UnitKind::Tank, 5.5, 0.0),
        ]);
        g.units[0].state = UnitState::Attack;
        for _ in 0..100 {
            g.combat_and_move(0.05);
            g.resolve_collisions();
            if g.units[0].hp <= 0.0 {
                break;
            }
        }
        assert!(g.units[0].hp <= 0.0);
        assert!(
            g.units[1..].iter().all(|u| u.hp > 0.0),
            "ranged counters must survive the death blast"
        );
        assert!(
            demolition_damage(2.0) < 800.0,
            "even the weakest starting structure survives"
        );
    }

    fn run_until_blast(g: &mut Game, steps: usize) {
        for _ in 0..steps {
            g.combat_and_move(0.05);
            g.resolve_collisions();
            if !g.explosions.is_empty() {
                break;
            }
        }
    }

    #[test]
    fn waiting_truck_parks_ahead_of_the_rally_line_without_taking_a_place() {
        for team in [Team::Player, Team::Enemy] {
            let mut g = Game::new();
            g.units.clear();
            g.spawn(team, UnitKind::Soldier);
            g.spawn(team, UnitKind::Soldier);
            g.spawn(team, UnitKind::Demolition);
            g.spawn(team, UnitKind::Soldier);
            let truck = &g.units[2];
            assert_eq!((truck.rally_x, truck.rally_z), demolition::post(team));
            let front_row = g.units[0].rally_z;
            assert!(
                (truck.rally_z - front_row).abs() > DEMOLITION_RADIUS,
                "a blast at the post must not reach the line"
            );
            assert!(truck.rally_z.abs() < front_row.abs());
            // The next soldier takes the place the truck would have used.
            assert_eq!(g.units[3].rally_x, -3.4);
        }
    }

    #[test]
    fn sent_truck_passes_a_lone_rifleman_for_the_group_behind_it() {
        let mut units = vec![
            (Team::Player, UnitKind::Demolition, 0.0, 0.0),
            (Team::Enemy, UnitKind::Soldier, 6.0, -5.0),
        ];
        for (x, z) in [
            (-2.4, -14.0),
            (0.0, -14.0),
            (2.4, -14.0),
            (-1.2, -16.2),
            (1.2, -16.2),
        ] {
            units.push((Team::Enemy, UnitKind::Soldier, x, z));
        }
        let mut g = isolated_units(&units);
        g.units[0].state = UnitState::Attack;
        run_until_blast(&mut g, 200);
        assert_eq!(g.explosions.len(), 1);
        assert!(g.explosions[0].z < -9.0, "the blast belongs in the group");
        assert!(g.units[1].hp > 0.0, "the lone rifleman is not worth it");
        assert!(g.units[2..].iter().filter(|u| u.hp <= 0.0).count() >= 4);
    }

    #[test]
    fn truck_holds_its_blast_when_it_would_hurt_its_own_side_more() {
        for state in [UnitState::Gather, UnitState::Attack] {
            let mut g = isolated_units(&[
                (Team::Player, UnitKind::Demolition, 0.0, 0.0),
                (Team::Player, UnitKind::Soldier, -2.5, 0.0),
                (Team::Player, UnitKind::Soldier, 2.5, 0.0),
                (Team::Player, UnitKind::Soldier, 0.0, 2.5),
                (Team::Player, UnitKind::Rocket, 0.0, -2.5),
                (Team::Enemy, UnitKind::Soldier, 2.0, -2.0),
            ]);
            g.units[0].state = state;
            for _ in 0..60 {
                g.combat_and_move(0.05);
                g.resolve_collisions();
            }
            assert!(g.explosions.is_empty(), "{state:?}");
            assert!(g.units[5].hp <= 0.0, "the troops deal with the rifleman");
            assert!(g.units[1..5].iter().all(|u| u.hp > 0.0));
        }
    }

    #[test]
    fn waiting_truck_strikes_a_rifle_wave_that_reaches_its_post() {
        let mut units = vec![(Team::Player, UnitKind::Demolition, 0.0, 19.0)];
        for i in 0..8 {
            units.push((
                Team::Enemy,
                UnitKind::Soldier,
                (i % 4) as f32 * 2.4 - 3.6,
                -(i / 4) as f32 * 2.2,
            ));
        }
        let mut g = isolated_units(&units);
        for u in g.units.iter_mut().skip(1) {
            u.state = UnitState::Attack;
        }
        run_until_blast(&mut g, 300);
        assert_eq!(g.explosions.len(), 1);
        assert_eq!(g.units[0].state, UnitState::Gather);
        assert!(g.units[1..].iter().filter(|u| u.hp <= 0.0).count() >= 5);
    }

    #[test]
    fn waiting_truck_presses_its_strike_under_fire_at_any_frame_rate() {
        // Medium's first wave walks into a lone truck. Turning back to the
        // post once hit would only get it destroyed there for nothing.
        for dt in [0.05, 1.0 / 60.0, 1.0 / 144.0] {
            let mut g = Game::with_difficulty(26, Difficulty::Medium);
            g.update(0.5);
            g.train("demolition");
            let mut killed = None;
            for _ in 0..(25.0 / dt) as usize {
                let enemies = g.units.iter().filter(|u| u.team == Team::Enemy).count();
                g.update(dt);
                if g.explosions.iter().any(|e| g.time - e.time < dt * 0.99) {
                    killed =
                        Some(enemies - g.units.iter().filter(|u| u.team == Team::Enemy).count());
                    break;
                }
            }
            assert!(killed.is_some_and(|k| k >= 3), "{dt}: {killed:?}");
        }
    }

    #[test]
    fn waiting_truck_does_not_leave_its_post_for_distant_targets() {
        let mut units = vec![(Team::Player, UnitKind::Demolition, 0.0, 19.0)];
        for (x, z) in [(-2.4, -10.0), (0.0, -10.0), (2.4, -10.0), (0.0, -12.2)] {
            units.push((Team::Enemy, UnitKind::Soldier, x, z));
        }
        let mut g = isolated_units(&units);
        for _ in 0..60 {
            g.combat_and_move(0.05);
            g.resolve_collisions();
        }
        assert!(g.explosions.is_empty());
        assert!(distance_sq(g.units[0].x, g.units[0].z, 0.0, 19.0) < 0.25);
    }

    #[test]
    fn sent_truck_finishes_a_damaged_building_rather_than_chipping_a_healthy_one() {
        let mut g = isolated_units(&[(Team::Player, UnitKind::Demolition, 0.0, 0.0)]);
        g.units[0].state = UnitState::Attack;
        g.add_building(Team::Enemy, BuildingKind::Factory, 9.0, -14.0, 1000.0);
        g.add_building(Team::Enemy, BuildingKind::Barracks, -9.0, -14.0, 800.0);
        g.buildings[1].hp = 300.0;
        run_until_blast(&mut g, 200);
        assert_eq!(g.explosions.len(), 1);
        assert!(g.buildings[1].hp <= 0.0);
        assert_eq!(g.buildings[0].hp, 1000.0);
    }

    #[test]
    fn ai_fields_limited_demolition_trucks_and_counters_player_trucks() {
        let mut g = Game::new();
        for _ in 0..3 {
            g.spawn(Team::Player, UnitKind::Soldier);
        }
        g.time = 35.0;
        g.ai_wave_timer = 1000.0;
        g.spawn(Team::Enemy, UnitKind::Collector);
        g.spawn(Team::Enemy, UnitKind::Collector);
        g.ai_credits = 800.0;
        g.ai_decide();
        assert_eq!(g.enemy_factory_queue, vec![UnitKind::Demolition]);
        g.ai_decide();
        assert_eq!(g.enemy_factory_queue, vec![UnitKind::Demolition]);
        g.enemy_factory_queue.clear();
        g.spawn(Team::Enemy, UnitKind::Demolition);
        g.ai_credits = 800.0;
        g.ai_decide();
        assert!(!g.enemy_factory_queue.contains(&UnitKind::Demolition));
        let mut g = Game::new();
        g.spawn(Team::Player, UnitKind::Demolition);
        g.ai_decide();
        assert_eq!(g.enemy_barracks_queue.first(), Some(&UnitKind::Rocket));
    }

    #[test]
    fn every_weapon_records_actual_target_even_on_lethal_hit() {
        for kind in [UnitKind::Soldier, UnitKind::Rocket, UnitKind::Tank] {
            let mut g = Game::new();
            g.units.clear();
            g.buildings.clear();
            g.spawn(Team::Player, kind);
            g.spawn(Team::Enemy, UnitKind::Soldier);
            g.units[0].x = 0.0;
            g.units[0].z = 0.0;
            g.units[0].cooldown = 0.0;
            g.units[1].x = 3.0;
            g.units[1].z = 0.0;
            g.units[1].hp = 1.0;
            g.units[1].cooldown = 10.0;
            let source_id = g.units[0].id;
            g.combat_and_move(0.05);
            assert!(g.units[1].hp <= 0.0);
            assert_eq!(g.shots.len(), 1);
            let shot = &g.shots[0];
            assert_eq!(shot.source_id, source_id);
            assert!(shot.source_is_unit);
            assert_eq!((shot.target_id, shot.target_is_unit), (g.units[1].id, true));
            assert_eq!(shot.kind, kind);
            assert_eq!(
                (shot.x, shot.z, shot.target_x, shot.target_z),
                (0.0, 0.0, 3.0, 0.0)
            );
            g.combat_and_move(0.05);
            assert_eq!(g.shots.len(), 1, "cooldown prevents duplicate shots");
        }
    }
    #[test]
    fn shots_include_building_targets_and_command_defense() {
        let mut g = Game::new();
        g.units.clear();
        g.buildings.clear();
        g.spawn(Team::Player, UnitKind::Rocket);
        g.units[0].x = 0.0;
        g.units[0].z = 0.0;
        g.units[0].cooldown = 0.0;
        g.add_building(Team::Enemy, BuildingKind::Command, 5.0, 0.0, 1400.0);
        g.buildings[0].cooldown = 0.0;
        g.combat_and_move(0.05);
        assert_eq!(g.shots.len(), 2);
        let attack = &g.shots[0];
        assert_eq!(
            (attack.target_x, attack.target_y, attack.target_z),
            (5.0, 2.0, 0.0)
        );
        assert_eq!(
            (attack.target_id, attack.target_is_unit),
            (g.buildings[0].id, false)
        );
        let defense = &g.shots[1];
        assert_eq!(
            (defense.target_id, defense.target_is_unit),
            (g.units[0].id, true)
        );
        assert!(!defense.source_is_unit);
        assert_eq!(defense.source_id, g.buildings[0].id);
        assert_eq!((defense.x, defense.source_y, defense.z), (5.0, 4.4, 0.0));
        assert_eq!((defense.target_x, defense.target_z), (0.0, 0.0));
        assert!(defense.id > attack.id);
    }
    #[test]
    fn collectors_never_emit_shots_and_old_events_expire() {
        let mut g = Game::new();
        g.units.clear();
        g.spawn(Team::Player, UnitKind::Collector);
        g.spawn(Team::Enemy, UnitKind::Collector);
        for unit in &mut g.units {
            unit.x = 0.0;
            unit.z = 0.0;
            unit.cooldown = 0.0;
        }
        g.combat_and_move(0.05);
        assert!(g.shots.is_empty());
        g.units[0].kind = UnitKind::Soldier;
        g.combat_and_move(0.05);
        assert_eq!(g.shots.len(), 1);
        g.shots[0].time = -2.0;
        g.units[0].kind = UnitKind::Collector;
        g.update(0.05);
        assert!(g.shots.is_empty());
    }
    use super::*;
    #[test]
    fn gathering_unit_routes_around_building_and_stationary_unit() {
        let mut g = Game::new();
        g.units.clear();
        g.buildings.clear();
        g.add_building(Team::Player, BuildingKind::Factory, 0.0, 0.0, 1000.0);
        g.spawn(Team::Player, UnitKind::Soldier);
        g.spawn(Team::Player, UnitKind::Tank);
        g.units[0].x = 0.0;
        g.units[0].z = -10.0;
        g.units[0].rally_x = 0.0;
        g.units[0].rally_z = 12.0;
        g.units[1].x = 4.0;
        g.units[1].z = 0.0;
        g.units[1].rally_x = 4.0;
        g.units[1].rally_z = 0.0;
        for _ in 0..240 {
            g.combat_and_move(0.05);
            g.resolve_collisions();
        }
        let unit = &g.units[0];
        assert!(
            distance_sq(unit.x, unit.z, 0.0, 12.0) < 1.0,
            "unit failed to reach rally: {}, {}",
            unit.x,
            unit.z
        );
    }

    #[test]
    fn damage_slows_units_at_half_and_quarter_health() {
        // Distance covered toward a far rally point in one second.
        let advance = |kind: UnitKind, health: f32| {
            let mut g = isolated_units(&[(Team::Player, kind, 0.0, 20.0)]);
            g.units[0].hp = kind.health() * health;
            g.units[0].rally_z = -20.0;
            for _ in 0..20 {
                g.combat_and_move(0.05);
                g.resolve_collisions();
            }
            20.0 - g.units[0].z
        };
        for kind in [
            UnitKind::Soldier,
            UnitKind::Rocket,
            UnitKind::Tank,
            UnitKind::Demolition,
        ] {
            let full = advance(kind, 1.0);
            assert!((full - kind.speed()).abs() < 0.01, "{kind:?}: {full}");
            for (health, share) in [
                (0.51, 1.0),
                (0.5, DAMAGED_SPEED),
                (0.26, DAMAGED_SPEED),
                (0.25, CRITICAL_SPEED),
                (0.01, CRITICAL_SPEED),
            ] {
                let covered = advance(kind, health);
                assert!(
                    (covered - full * share).abs() < 0.01,
                    "{kind:?} at {health} health covered {covered} of {full}"
                );
            }
        }
    }

    #[test]
    fn damaged_collectors_haul_ore_more_slowly() {
        let drive = |health: f32| {
            let mut g = collectors_at(Team::Player, &[(5.4, 20.0, COLLECTOR_CAPACITY)]);
            g.units[0].hp = UnitKind::Collector.health() * health;
            let start = (g.units[0].x, g.units[0].z);
            for _ in 0..20 {
                g.harvest_and_unload(0.05);
            }
            distance_sq(g.units[0].x, g.units[0].z, start.0, start.1).sqrt()
        };
        let full = drive(1.0);
        assert!((full - UnitKind::Collector.speed()).abs() < 0.01, "{full}");
        assert!((drive(0.5) - full * DAMAGED_SPEED).abs() < 0.01);
        assert!((drive(0.25) - full * CRITICAL_SPEED).abs() < 0.01);
    }

    #[test]
    fn units_passing_in_opposite_directions_do_not_deadlock() {
        let mut g = Game::new();
        g.units.clear();
        g.buildings.clear();
        for _ in 0..2 {
            g.spawn(Team::Player, UnitKind::Tank);
        }
        g.units[0].x = 0.0;
        g.units[0].z = -9.0;
        g.units[0].rally_x = 0.0;
        g.units[0].rally_z = 9.0;
        g.units[1].x = 0.0;
        g.units[1].z = 9.0;
        g.units[1].rally_x = 0.0;
        g.units[1].rally_z = -9.0;
        for _ in 0..240 {
            g.combat_and_move(0.05);
            g.resolve_collisions();
        }
        assert!(
            g.units[0].z > 7.0 && g.units[1].z < -7.0,
            "units stalled: ({}, {}), ({}, {})",
            g.units[0].x,
            g.units[0].z,
            g.units[1].x,
            g.units[1].z
        );
    }

    #[test]
    fn attacking_unit_routes_around_friendly_building() {
        let mut g = Game::new();
        g.units.clear();
        g.buildings.clear();
        g.add_building(Team::Player, BuildingKind::Command, 0.0, 0.0, 1400.0);
        g.add_building(Team::Enemy, BuildingKind::Factory, 0.0, 24.0, 1000.0);
        g.spawn(Team::Player, UnitKind::Soldier);
        g.units[0].state = UnitState::Attack;
        g.units[0].x = 0.0;
        g.units[0].z = -12.0;
        for _ in 0..220 {
            g.combat_and_move(0.05);
            g.resolve_collisions();
        }
        assert!(
            g.buildings[1].hp < g.buildings[1].max_hp,
            "unit did not reach firing range: {}, {}",
            g.units[0].x,
            g.units[0].z
        );
    }

    #[test]
    fn collision_separates_all_units_and_building_footprints() {
        let mut g = Game::new();
        g.units.clear();
        g.spawn(Team::Player, UnitKind::Collector);
        g.spawn(Team::Enemy, UnitKind::Tank);
        for unit in &mut g.units {
            unit.x = 0.0;
            unit.z = 39.0;
        }
        g.resolve_collisions();
        let a = &g.units[0];
        let b = &g.units[1];
        assert!(
            distance_sq(a.x, a.z, b.x, b.z).sqrt() >= a.kind.radius() + b.kind.radius() - 0.001
        );
        for unit in &g.units {
            let dx = (unit.x.abs() - 3.65).max(0.0);
            let dz = ((unit.z - 43.0).abs() - 3.3).max(0.0);
            assert!((dx * dx + dz * dz).sqrt() >= unit.kind.radius() - 0.001);
        }
    }

    #[test]
    fn collectors_on_both_teams_make_repeated_deliveries_in_traffic() {
        let mut g = Game::new();
        g.units.clear();
        for team in [Team::Player, Team::Enemy] {
            g.spawn(team, UnitKind::Collector);
            g.spawn(team, UnitKind::Collector);
        }
        g.resolve_collisions();
        g.credits = 0.0;
        g.ai_credits = 0.0;
        for _ in 0..2400 {
            g.harvest_and_unload(0.05);
            g.resolve_collisions();
        }
        assert!(
            g.credits >= 200.0,
            "player collectors delivered {}",
            g.credits
        );
        assert!(
            g.ai_credits >= 200.0,
            "enemy collectors delivered {}",
            g.ai_credits
        );
    }

    #[test]
    fn collector_escapes_building_contact_after_unloading() {
        for team in [Team::Player, Team::Enemy] {
            let mut g = Game::with_seed(26);
            g.units.clear();
            g.spawn(team, UnitKind::Collector);
            // A position reached after unloading between the command center,
            // factory and refinery. Collision resolution used to pin it here.
            g.units[0].x = 5.2535853;
            g.units[0].z = if team == Team::Player {
                46.688587
            } else {
                -46.688587
            };
            for _ in 0..200 {
                g.harvest_and_unload(0.05);
                g.resolve_collisions();
            }
            let u = &g.units[0];
            assert!(u.cargo > 0.0, "collector stalled at ({}, {})", u.x, u.z);
        }
    }

    #[test]
    fn collectors_keep_delivering_across_seeded_ore_layouts() {
        // Seeds 5 and 26 reproduce stalls at the command center and refinery;
        // keep additional layouts here without making the regular suite slow.
        for seed in [0, 5, 26, 73] {
            let mut g = Game::with_seed(seed);
            for team in [Team::Player, Team::Enemy] {
                for _ in 0..4 {
                    g.spawn(team, UnitKind::Collector);
                }
            }
            g.resolve_collisions();
            let mut deliveries = vec![0; g.units.len()];
            let mut last_delivery = vec![0; g.units.len()];
            for step in 0..3600 {
                let cargo: Vec<_> = g.units.iter().map(|u| u.cargo).collect();
                g.harvest_and_unload(0.05);
                g.resolve_collisions();
                for (i, u) in g.units.iter().enumerate() {
                    if cargo[i] > 0.0 && u.cargo == 0.0 {
                        deliveries[i] += 1;
                        last_delivery[i] = step;
                    }
                }
            }
            for (i, u) in g
                .units
                .iter()
                .enumerate()
                .filter(|(_, u)| u.kind == UnitKind::Collector)
            {
                assert!(deliveries[i] >= 2 && last_delivery[i] > 2400,
                    "seed {seed}: {:?} collector {} stalled at ({}, {}), cargo {}, returning {}, deliveries {}",
                    u.team, u.id, u.x, u.z, u.cargo, u.returning, deliveries[i]);
            }
        }
    }

    // Collectors only, so harvest_and_unload and collisions move everything.
    fn collectors_at(team: Team, placements: &[(f32, f32, f32)]) -> Game {
        let mut g = Game::with_seed(26);
        g.units.clear();
        for &(x, z, cargo) in placements {
            g.spawn(team, UnitKind::Collector);
            let u = g.units.last_mut().unwrap();
            u.x = x;
            u.z = if team == Team::Player { z } else { -z };
            u.cargo = cargo;
            u.returning = cargo >= COLLECTOR_CAPACITY;
        }
        g
    }

    #[test]
    fn empty_collector_makes_way_for_a_loaded_one_in_the_factory_gap() {
        for team in [Team::Player, Team::Enemy] {
            // The gap beside the factory fits one collector. The loaded one
            // enters from the ore field as the empty one comes down.
            let mut g = collectors_at(team, &[(15.2, 34.0, 100.0), (15.6, 46.5, 0.0)]);
            let (mut delivered, mut mining) = (None, None);
            for step in 0..300 {
                g.harvest_and_unload(0.05);
                g.resolve_collisions();
                if delivered.is_none() && g.units[0].cargo == 0.0 {
                    delivered = Some(step);
                }
                if mining.is_none() && g.units[1].cargo > 0.0 {
                    mining = Some(step);
                }
            }
            assert!(
                delivered.is_some_and(|step| step < 120 + (UNLOAD_DURATION / 0.05) as usize),
                "{team:?}: loaded collector delivered at {delivered:?}"
            );
            assert!(
                mining.is_some_and(|step| step < 200),
                "{team:?}: empty collector reached ore at {mining:?}"
            );
        }
    }

    #[test]
    fn collectors_follow_each_other_to_the_refinery() {
        for team in [Team::Player, Team::Enemy] {
            let file: Vec<_> = (0..3)
                .map(|i| (12.0, 26.0 - i as f32 * 4.0, 100.0))
                .collect();
            let mut g = collectors_at(team, &file);
            let mut delivered = [None; 3];
            for step in 0..300 {
                g.harvest_and_unload(0.05);
                g.resolve_collisions();
                for (i, u) in g.units.iter().enumerate() {
                    if delivered[i].is_none() && u.cargo == 0.0 {
                        delivered[i] = Some(step);
                    }
                }
            }
            // Alone, the leader needs about 110 driving steps plus its dump.
            // Followers keep pace a few lengths behind it.
            assert!(
                delivered
                    .iter()
                    .all(|d| d.is_some_and(|step| step < 190 + (UNLOAD_DURATION / 0.05) as usize)),
                "{team:?}: deliveries at steps {delivered:?}"
            );
        }
    }

    #[test]
    fn parked_units_step_aside_for_allies_but_not_opponents() {
        for opponent in [false, true] {
            let mut g = Game::new();
            g.units.clear();
            g.buildings.clear();
            g.spawn(Team::Player, UnitKind::Soldier);
            g.spawn(
                if opponent { Team::Enemy } else { Team::Player },
                UnitKind::Tank,
            );
            g.units[0].x = 0.0;
            g.units[0].z = 0.0;
            g.units[1].x = 0.0;
            g.units[1].z = 9.0;
            let mut moved: f32 = 0.0;
            for _ in 0..100 {
                let snapshot = g.units.clone();
                let (parked, passing) = g.units.split_at_mut(1);
                navigation::hold(&mut parked[0]);
                navigation::move_toward(
                    &mut parked[0],
                    (0.0, 0.0),
                    0.15,
                    0.05,
                    &snapshot,
                    &[],
                    navigation::RightOfWay::Regroup,
                );
                navigation::hold(&mut passing[0]);
                navigation::move_toward(
                    &mut passing[0],
                    (0.0, -12.0),
                    0.15,
                    0.05,
                    &snapshot,
                    &[],
                    navigation::RightOfWay::Assault,
                );
                g.resolve_collisions();
                moved = moved.max(distance_sq(g.units[0].x, g.units[0].z, 0.0, 0.0).sqrt());
            }
            if opponent {
                assert!(moved < 0.2, "made way for an opponent: {moved}");
                assert!(g.units[1].z < -9.0, "the opponent went around");
            } else {
                assert!(moved > 1.5, "did not make way for an ally: {moved}");
            }
        }
    }

    #[test]
    fn two_collectors_work_opposite_flanks() {
        // On seed 42 the second collector used to follow the first to the
        // same flank and meet it head-on in the gap beside the factory.
        for team in [Team::Player, Team::Enemy] {
            let mut g = Game::with_seed(42);
            g.units.clear();
            g.spawn(team, UnitKind::Collector);
            let mut deliveries = 0;
            for step in 0..1200 {
                if step == 100 {
                    g.spawn(team, UnitKind::Collector);
                }
                let cargo: Vec<_> = g.units.iter().map(|u| u.cargo).collect();
                g.harvest_and_unload(0.05);
                g.resolve_collisions();
                deliveries += g
                    .units
                    .iter()
                    .zip(&cargo)
                    .filter(|(u, &c)| c > 0.0 && u.cargo == 0.0)
                    .count();
            }
            let flanks: Vec<_> = g
                .units
                .iter()
                .map(|u| {
                    let ore = g.ore.iter().find(|o| Some(o.id) == u.deposit).unwrap();
                    ore.x > 0.0
                })
                .collect();
            assert_ne!(
                flanks[0], flanks[1],
                "{team:?}: both collectors on one flank"
            );
            assert!(deliveries >= 7, "{team:?}: {deliveries} deliveries in 60s");
        }
    }

    #[test]
    fn collector_fills_up_elsewhere_when_its_deposit_runs_out() {
        let mut g = Game::new();
        g.units.clear();
        g.credits = 0.0;
        let refinery = g
            .buildings
            .iter()
            .find(|b| b.team == Team::Player && b.kind == BuildingKind::Refinery)
            .map(|b| (b.x, b.z))
            .unwrap();
        let nearest = (0..g.ore.len())
            .filter(|&i| g.ore[i].z > 0.0)
            .min_by(|&a, &b| {
                let d = |i: usize| distance_sq(g.ore[i].x, g.ore[i].z, refinery.0, refinery.1);
                d(a).total_cmp(&d(b))
            })
            .unwrap();
        // Working the deposit nearest the refinery as it runs low.
        g.ore[nearest].amount = 30.0;
        g.spawn(Team::Player, UnitKind::Collector);
        g.units[0].x = g.ore[nearest].x;
        g.units[0].z = g.ore[nearest].z;
        g.units[0].deposit = Some(g.ore[nearest].id);
        for _ in 0..1200 {
            g.harvest_and_unload(0.05);
            if g.credits > 0.0 {
                break;
            }
        }
        assert_eq!(g.ore[nearest].amount, 0.0);
        assert_eq!(g.credits, COLLECTOR_CAPACITY, "delivered a part load");
    }

    #[test]
    fn collector_pushed_into_a_gap_narrower_than_itself_gets_out() {
        for team in [Team::Player, Team::Enemy] {
            // Between the command center and factory, overlapping both.
            let mut g = collectors_at(team, &[(5.25, 46.7, 100.0)]);
            for _ in 0..100 {
                g.harvest_and_unload(0.05);
                g.resolve_collisions();
            }
            assert_eq!(g.units[0].cargo, 0.0, "{team:?} collector stayed wedged");
        }
    }

    #[test]
    fn collector_can_deliver_with_collisions_enabled() {
        let mut g = Game::new();
        g.units.clear();
        g.spawn(Team::Player, UnitKind::Collector);
        g.credits = 0.0;
        g.ai_decision_timer = 1000.0;
        g.ai_wave_timer = 1000.0;
        for _ in 0..800 {
            g.update(0.05);
        }
        // Passive income is 960 credits; a delivery adds up to 100.
        assert!(
            g.credits > 1000.0,
            "collector must complete a delivery: {}, position {}, {}, cargo {}",
            g.credits,
            g.units[0].x,
            g.units[0].z,
            g.units[0].cargo
        );
    }

    #[test]
    fn mirror_demos_stay_exactly_symmetric() {
        // With identical commanders, each side must see a mirror image of the
        // other's situation and act identically: a match may not favor a side.
        let side = |g: &Game, team: Team| {
            let sign = if team == Team::Player { 1.0 } else { -1.0 };
            let mut state: Vec<String> =
                g.units
                    .iter()
                    .filter(|u| u.team == team)
                    .map(|u| {
                        format!(
                            "{:?} {:.4} {:.4} {:.2} {:?} {:.2}",
                            u.kind,
                            u.x,
                            u.z * sign,
                            u.hp,
                            u.state,
                            u.cargo
                        )
                    })
                    .chain(g.buildings.iter().filter(|b| b.team == team).map(|b| {
                        format!("{:?} {:.2} {:.2}", b.kind, b.hp, b.construction_remaining)
                    }))
                    .collect();
            state.sort();
            state
        };
        for game_mode in [GameMode::Deathmatch, GameMode::Standard] {
            for seed in [3, 26] {
                let mut g = Game::demo_with_options(seed, Difficulty::Medium, game_mode);
                while g.time < 240.0 && g.outcome == Outcome::Playing {
                    g.update(0.05);
                    assert_eq!(
                        side(&g, Team::Player),
                        side(&g, Team::Enemy),
                        "{game_mode:?} seed {seed} diverged at {:.2}s",
                        g.time
                    );
                    assert_eq!(g.credits, g.ai_credits);
                }
            }
        }
    }
    #[test]
    fn ore_is_seeded_symmetric_and_clear_of_starting_buildings() {
        for seed in 0..128 {
            let g = Game::with_seed(seed);
            assert_eq!(g.ore.len(), 12);
            for pair in g.ore.chunks_exact(2) {
                assert_eq!(pair[0].x, pair[1].x);
                assert_eq!(pair[0].z, -pair[1].z);
                assert_eq!(pair[0].amount, pair[1].amount);
                assert!((1400.0..=2200.0).contains(&pair[0].amount));
            }
            for ore in &g.ore {
                assert!(ore.x.abs() <= FIELD_EDGE - 2.5);
                assert!(ore.x.abs() >= 8.0);
                for b in &g.buildings {
                    assert!(distance_sq(ore.x, ore.z, b.x, b.z) > 7.0 * 7.0);
                }
                for other in &g.ore {
                    if ore.id != other.id {
                        assert!(distance_sq(ore.x, ore.z, other.x, other.z) > 5.0 * 5.0);
                    }
                }
            }
        }
        let a = Game::with_seed(12);
        let b = Game::with_seed(13);
        let repeat = Game::with_seed(12);
        assert_ne!(a.ore[0].x, b.ore[0].x);
        assert_eq!(a.ore[0].x, repeat.ore[0].x);
        assert_eq!(a.ore[0].amount, repeat.ore[0].amount);
    }
    #[test]
    fn both_teams_start_with_a_refinery() {
        let g = Game::new();
        for team in [Team::Player, Team::Enemy] {
            assert!(g.alive_building(team, BuildingKind::Refinery));
            assert_eq!(g.buildings.iter().filter(|b| b.team == team).count(), 4);
        }
    }
    #[test]
    fn collectors_use_the_factory_and_ignore_army_orders() {
        let mut g = Game::new();
        g.set_mode("attack");
        g.train("collector");
        assert_eq!(g.credits, 300.0);
        assert_eq!(g.factory_queue, vec![UnitKind::Collector]);
        for _ in 0..110 {
            g.update(0.05);
        }
        let id = g
            .units
            .iter()
            .find(|u| u.team == Team::Player && u.kind == UnitKind::Collector)
            .unwrap()
            .id;
        g.set_mode("attack");
        g.attack_selected(&[id]);
        g.set_mode("gather");
        assert_eq!(
            g.units.iter().find(|u| u.id == id).unwrap().state,
            UnitState::Harvest
        );
    }
    #[test]
    fn collector_training_checks_refinery_factory_credits_and_queue() {
        for missing in [BuildingKind::Refinery, BuildingKind::Factory] {
            let mut g = Game::new();
            g.buildings
                .retain(|b| !(b.team == Team::Player && b.kind == missing));
            g.train("collector");
            assert!(g.factory_queue.is_empty());
            assert_eq!(g.credits, 500.0);
        }
        let mut g = Game::new();
        g.credits = 199.0;
        g.train("collector");
        assert!(g.factory_queue.is_empty());
        assert_eq!(g.credits, 199.0);
        g.credits = 500.0;
        g.factory_queue = vec![UnitKind::Tank; QUEUE_LIMIT];
        g.train("collector");
        assert_eq!(g.factory_queue.len(), QUEUE_LIMIT);
        assert_eq!(g.credits, 500.0);
        g.factory_queue.clear();
        g.outcome = Outcome::Defeat;
        g.train("collector");
        assert!(g.factory_queue.is_empty());
    }
    #[test]
    fn collectors_stop_at_the_refinery_for_a_visible_dump() {
        for team in [Team::Player, Team::Enemy] {
            for load in [12.0, COLLECTOR_CAPACITY] {
                let mut g = collectors_at(team, &[(5.4, 50.0, load)]);
                g.units[0].returning = true;
                g.credits = 0.0;
                g.ai_credits = 0.0;
                let parked = (g.units[0].x, g.units[0].z);
                for _ in 0..10 {
                    g.harvest_and_unload(0.05);
                    assert_eq!(
                        g.units[0].cargo, load,
                        "load disappeared without a dump phase"
                    );
                    assert_eq!((g.units[0].x, g.units[0].z), parked);
                    assert!(g.units[0].unload_progress > 0.0);
                    assert_eq!(g.credits + g.ai_credits, 0.0);
                }
                for _ in 0..50 {
                    g.harvest_and_unload(0.05);
                    if g.units[0].cargo == 0.0 {
                        break;
                    }
                }
                assert_eq!(g.units[0].cargo, 0.0);
                assert_eq!(g.units[0].unload_progress, 0.0);
                assert_eq!(g.credits + g.ai_credits, load);
            }
        }
    }

    #[test]
    fn destroying_a_refinery_mid_dump_preserves_the_uncredited_load() {
        let mut g = collectors_at(Team::Player, &[(5.4, 50.0, COLLECTOR_CAPACITY)]);
        g.credits = 0.0;
        for _ in 0..20 {
            g.harvest_and_unload(0.05);
        }
        assert!(g.units[0].unload_progress > 0.0);
        g.buildings
            .retain(|b| b.team != Team::Player || b.kind != BuildingKind::Refinery);
        for _ in 0..60 {
            g.harvest_and_unload(0.05);
        }
        assert_eq!(g.units[0].unload_progress, 0.0);
        assert_eq!(g.units[0].cargo, COLLECTOR_CAPACITY);
        assert_eq!(g.credits, 0.0);
    }

    #[test]
    fn collectors_mine_and_deliver_without_creating_ore() {
        let mut g = Game::new();
        g.credits = 0.0;
        g.spawn(Team::Player, UnitKind::Collector);
        let initial_ore: f32 = g.ore.iter().map(|o| o.amount).sum();
        for _ in 0..1200 {
            g.harvest_and_unload(0.05);
        }
        let collector = g
            .units
            .iter()
            .find(|u| u.kind == UnitKind::Collector)
            .unwrap();
        let remaining_ore: f32 = g.ore.iter().map(|o| o.amount).sum();
        assert!(g.credits >= 200.0, "must complete multiple round trips");
        assert!((initial_ore - remaining_ore - g.credits - collector.cargo).abs() < 0.1);
        assert!((0.0..=COLLECTOR_CAPACITY).contains(&collector.cargo));
        assert!(g.ore.iter().all(|o| o.amount >= 0.0));
    }
    #[test]
    fn collectors_deliver_partial_loads_after_depletion_and_stop_without_refinery() {
        let mut g = Game::new();
        g.credits = 0.0;
        g.ore.truncate(1);
        g.ore[0].amount = 12.0;
        g.spawn(Team::Player, UnitKind::Collector);
        let collector = g.units.last_mut().unwrap();
        collector.x = g.ore[0].x;
        collector.z = g.ore[0].z;
        for _ in 0..400 {
            g.harvest_and_unload(0.05);
        }
        assert_eq!(g.credits, 12.0);
        assert_eq!(g.ore[0].amount, 0.0);
        assert_eq!(g.units.last().unwrap().cargo, 0.0);
        g.ore[0].amount = 200.0;
        g.buildings
            .retain(|b| !(b.team == Team::Player && b.kind == BuildingKind::Refinery));
        g.units.last_mut().unwrap().cargo = 100.0;
        for _ in 0..400 {
            g.harvest_and_unload(0.05);
        }
        assert_eq!(g.credits, 12.0);
        assert_eq!(g.ore[0].amount, 200.0);
        assert_eq!(g.units.last().unwrap().cargo, 100.0);
    }
    #[test]
    fn collectors_are_unarmed_and_can_be_destroyed() {
        let mut g = Game::new();
        g.units.clear();
        g.spawn(Team::Player, UnitKind::Collector);
        g.spawn(Team::Enemy, UnitKind::Rocket);
        for u in &mut g.units {
            u.x = 0.0;
            u.z = 0.0;
        }
        g.combat_and_move(0.25);
        assert!(g.units[0].hp < g.units[0].max_hp);
        assert_eq!(g.units[1].hp, g.units[1].max_hp);
        for _ in 0..140 {
            g.combat_and_move(0.05);
        }
        assert!(g.units[0].hp <= 0.0);
    }
    #[test]
    fn ai_builds_collectors_and_does_not_treat_them_as_soldiers() {
        let mut g = Game::new();
        g.train("collector");
        g.spawn(Team::Player, UnitKind::Collector);
        g.spawn(Team::Enemy, UnitKind::Collector);
        g.time = 3.0;
        g.ai_credits = 500.0;
        g.ai_decide();
        assert_eq!(g.enemy_factory_queue.first(), Some(&UnitKind::Collector));
        assert!(g
            .units
            .iter()
            .filter(|u| u.kind == UnitKind::Collector)
            .all(|u| u.state == UnitState::Harvest));
        let mut g = Game::new();
        for _ in 0..400 {
            g.update(0.05);
        }
        assert!(g
            .units
            .iter()
            .any(|u| u.team == Team::Enemy && u.kind == UnitKind::Collector));
    }
    #[test]
    fn retreat_recalls_attackers_under_fire_without_recalling_active_collectors() {
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Tank, 0.0, 0.0),
            (Team::Enemy, UnitKind::Soldier, 0.0, -5.0),
            (Team::Player, UnitKind::Collector, 12.0, 25.0),
        ]);
        g.units[0].rally_z = 27.0;
        g.set_mode("attack");
        let collector = g.units[2].clone();
        g.set_mode("retreat");
        assert_eq!(g.units[0].state, UnitState::Gather);
        assert_eq!(g.units[1].state, UnitState::Gather);
        assert_eq!(g.units[2].state, UnitState::Harvest);
        assert_eq!((g.units[2].x, g.units[2].z), (collector.x, collector.z));
        let id = g.units[0].id;
        g.attack_selected(&[id]);
        assert_eq!(g.units[0].state, UnitState::Gather);
        g.combat_and_move(0.05);
        assert!(
            g.units[0].z > 0.0,
            "retreat must move even with a target in firing range"
        );
        assert!(!g.shots.iter().any(|s| s.source_id == id));
        for _ in 0..120 {
            g.combat_and_move(0.05);
            g.resolve_collisions();
        }
        assert!((g.units[0].z - 27.0).abs() < 1.0);
    }

    #[test]
    fn retreat_holds_completed_production_and_releases_it_in_either_mode() {
        for release in ["gather", "attack"] {
            let mut g = Game::new();
            g.ai_decision_timer = 1000.0;
            g.credits = 2000.0;
            g.set_mode("retreat");
            let first_id = g.next_id;
            for kind in ["soldier", "rocket", "tank", "collector", "demolition"] {
                g.train(kind);
            }
            for _ in 0..320 {
                g.update(0.05);
            }
            let sheltered: Vec<_> = g
                .units
                .iter()
                .filter(|u| u.id >= first_id)
                .cloned()
                .collect();
            assert_eq!(sheltered.len(), 5);
            for u in &sheltered {
                assert_eq!(u.state, UnitState::Garrison);
                assert_eq!(u.hp, u.max_hp);
                assert_eq!(u.cargo, 0.0);
                let host = g
                    .buildings
                    .iter()
                    .find(|b| Some(b.id) == u.garrison)
                    .unwrap();
                assert_eq!(host.kind, u.kind.production_building());
                assert_eq!((u.x, u.z), (host.x, host.z));
            }
            g.set_mode("retreat");
            let ids: Vec<_> = sheltered.iter().map(|u| u.id).collect();
            g.attack_selected(&ids);
            assert!(g
                .units
                .iter()
                .filter(|u| ids.contains(&u.id))
                .all(|u| u.state == UnitState::Garrison));
            g.set_mode(release);
            for u in g.units.iter().filter(|u| ids.contains(&u.id)) {
                assert_eq!(u.garrison, None);
                assert_eq!(
                    u.state,
                    if u.kind == UnitKind::Collector {
                        UnitState::Harvest
                    } else if release == "attack" {
                        UnitState::Attack
                    } else {
                        UnitState::Gather
                    }
                );
                assert_eq!(u.hp, u.max_hp);
                for b in &g.buildings {
                    let (hx, hz) = building_half_size(b.kind);
                    let dx = ((u.x - b.x).abs() - hx).max(0.0);
                    let dz = ((u.z - b.z).abs() - hz).max(0.0);
                    assert!(dx * dx + dz * dz >= (u.kind.radius() - 0.01).powi(2));
                }
            }
            assert_eq!(g.units.iter().filter(|u| ids.contains(&u.id)).count(), 5);
        }
    }

    #[test]
    fn sheltered_units_are_protected_and_lost_only_with_their_own_building() {
        let mut g = Game::new();
        g.units.clear();
        g.set_mode("retreat");
        g.spawn(Team::Player, UnitKind::Soldier);
        g.spawn(Team::Player, UnitKind::Demolition);
        g.spawn(Team::Player, UnitKind::Collector);
        let barracks = g.units[0].garrison.unwrap();
        g.add_building(Team::Enemy, BuildingKind::Command, -10.0, 35.0, 1400.0);
        g.spawn(Team::Enemy, UnitKind::Demolition);
        let truck = g.units.last_mut().unwrap();
        truck.x = -10.0;
        truck.z = 40.0;
        truck.hp = 0.0;
        g.combat_and_move(0.05);
        assert_eq!(
            g.units[0].hp, g.units[0].max_hp,
            "blast must not hit occupants"
        );
        assert!(
            g.shots.is_empty(),
            "sheltered units cannot fire or be targeted by point defense"
        );
        assert_eq!(g.explosions.len(), 1);
        g.buildings
            .iter_mut()
            .find(|b| b.id == barracks)
            .unwrap()
            .hp = 0.0;
        g.combat_and_move(0.05);
        assert_eq!(g.units[0].hp, 0.0);
        assert_eq!(g.units[1].hp, g.units[1].max_hp);
        assert_eq!(g.units[2].hp, g.units[2].max_hp);
        assert_eq!(g.enemy_kills, 1);
        for b in g.buildings.iter_mut().filter(|b| b.team == Team::Player) {
            b.hp = 0.0;
        }
        g.ai_decision_timer = 1000.0;
        g.update(0.05);
        assert_eq!(g.outcome, Outcome::Defeat);
        assert_eq!(
            g.explosions.len(),
            1,
            "a sheltered truck is lost without detonating"
        );
    }

    #[test]
    fn both_ai_commanders_retreat_when_overwhelmed_and_release_regrouped_reserves() {
        for team in [Team::Player, Team::Enemy] {
            let mut g = Game::demo_with_seed(1941);
            let opponent = if team == Team::Player {
                Team::Enemy
            } else {
                Team::Player
            };
            let direction = if team == Team::Player { -1.0 } else { 1.0 };
            for _ in 0..6 {
                g.spawn(opponent, UnitKind::Tank);
            }
            for u in &mut g.units {
                if u.team == opponent {
                    u.state = UnitState::Attack;
                    u.z = -18.0 * direction;
                } else {
                    u.state = UnitState::Attack;
                }
            }
            g.ai_decide_for(team);
            assert_eq!(g.team_mode(team), Mode::Retreat);
            assert!(g
                .units
                .iter()
                .filter(|u| u.team == team)
                .all(|u| u.state == UnitState::Gather));
            g.spawn(team, UnitKind::Tank);
            let reserve_id = g.units.last().unwrap().id;
            assert_eq!(g.units.last().unwrap().state, UnitState::Garrison);
            g.ai_decide_for(team);
            assert_eq!(g.team_mode(team), Mode::Retreat);
            // Rebuilding enough strength should release reserves even while the
            // incoming army remains on our side of the map.
            for _ in 0..7 {
                g.spawn(team, UnitKind::Tank);
            }
            g.ai_decide_for(team);
            assert_eq!(g.team_mode(team), Mode::Gather);
            assert!(g
                .units
                .iter()
                .filter(|u| u.team == team)
                .all(|u| u.state == UnitState::Attack));
            assert!(g
                .units
                .iter()
                .any(|u| u.id == reserve_id && u.garrison.is_none()));
        }
    }

    #[test]
    fn ai_releases_reserves_when_threat_passes_or_production_is_lost() {
        for loses_production in [false, true] {
            let mut g = Game::new();
            g.set_team_mode(Team::Enemy, Mode::Retreat);
            g.spawn(Team::Enemy, UnitKind::Soldier);
            if loses_production {
                for _ in 0..10 {
                    g.spawn(Team::Player, UnitKind::Tank);
                }
                for u in g.units.iter_mut().filter(|u| u.team == Team::Player) {
                    u.state = UnitState::Attack;
                    u.z = -15.0;
                }
                g.buildings
                    .retain(|b| b.team != Team::Enemy || b.kind == BuildingKind::Command);
            }
            g.ai_wave_timer = 0.0;
            g.ai_decide();
            assert_eq!(g.enemy_mode, Mode::Gather);
            assert!(g
                .units
                .iter()
                .filter(|u| u.team == Team::Enemy && u.hp > 0.0)
                .all(|u| u.state == UnitState::Attack));
        }
    }

    #[test]
    fn modes_commit_only_the_correct_units() {
        let mut g = Game::new();
        let player_ids: Vec<_> = g
            .units
            .iter()
            .filter(|u| u.team == Team::Player)
            .map(|u| u.id)
            .collect();
        g.attack_selected(&player_ids[..1]);
        assert_eq!(
            g.units
                .iter()
                .filter(|u| u.team == Team::Player && u.state == UnitState::Attack)
                .count(),
            1
        );
        g.set_mode("attack");
        g.set_mode("gather");
        assert_eq!(
            g.units
                .iter()
                .filter(|u| u.team == Team::Player && u.state == UnitState::Attack)
                .count(),
            player_ids.len()
        );
    }
    #[test]
    fn training_respects_cost_and_mode() {
        let mut g = Game::new();
        g.set_mode("attack");
        g.train("soldier");
        assert_eq!(g.credits, 440.0);
        for _ in 0..42 {
            g.update(0.05);
        }
        assert!(g.units.iter().any(|u| u.id > 14
            && u.team == Team::Player
            && u.kind == UnitKind::Soldier
            && u.state == UnitState::Attack));
    }
    #[test]
    fn ai_produces_rockets_to_counter_a_tank_force() {
        let mut g = Game::new();
        for _ in 0..4 {
            g.spawn(Team::Player, UnitKind::Tank);
        }
        g.ai_decide();
        assert_eq!(g.enemy_barracks_queue.first(), Some(&UnitKind::Rocket));
        assert_eq!(g.ai_status, "COUNTERING YOUR ARMOR");
    }
    #[test]
    fn ai_counters_visible_units_and_deploys_defenders() {
        let mut g = Game::new();
        for _ in 0..4 {
            g.spawn(Team::Player, UnitKind::Tank);
        }
        g.ai_decide();
        assert_eq!(g.enemy_barracks_queue.first(), Some(&UnitKind::Rocket));

        let mut g = Game::new();
        for _ in 0..4 {
            g.spawn(Team::Player, UnitKind::Rocket);
        }
        g.ai_decide();
        assert_eq!(g.enemy_barracks_queue.first(), Some(&UnitKind::Soldier));
        assert!(
            g.enemy_factory_queue.is_empty(),
            "avoid extra tanks against rocket troops"
        );

        let mut g = Game::new();
        for _ in 0..6 {
            g.spawn(Team::Player, UnitKind::Soldier);
        }
        g.ai_decide();
        assert_eq!(g.enemy_factory_queue.first(), Some(&UnitKind::Tank));

        let mut g = Game::new();
        let intruder = g.units.iter_mut().find(|u| u.team == Team::Player).unwrap();
        intruder.state = UnitState::Attack;
        intruder.z = -15.0;
        g.ai_decide();
        assert!(g
            .units
            .iter()
            .filter(|u| u.team == Team::Enemy)
            .all(|u| u.state == UnitState::Attack));
        assert_eq!(g.ai_status, "INTERCEPTING YOUR ADVANCE");
    }
    #[test]
    fn ai_respects_its_economy() {
        let mut g = Game::new();
        g.ai_credits = 0.0;
        g.ai_decide();
        assert!(g.enemy_barracks_queue.is_empty());
        assert!(g.enemy_factory_queue.is_empty());
    }
    #[test]
    fn victory_and_defeat_require_all_units_and_buildings_to_be_gone() {
        let mut g = Game::new();
        g.buildings.retain(|b| b.team == Team::Player);
        g.update(0.05);
        assert_eq!(g.outcome, Outcome::Playing);
        g.units.retain(|u| u.team == Team::Player);
        g.update(0.05);
        assert_eq!(g.outcome, Outcome::Victory);
        let mut g = Game::new();
        g.units.retain(|u| u.team == Team::Enemy);
        g.buildings.retain(|b| b.team == Team::Enemy);
        g.update(0.05);
        assert_eq!(g.outcome, Outcome::Defeat);
    }
    #[test]
    fn destroyed_factory_cannot_train() {
        let mut g = Game::new();
        g.buildings
            .retain(|b| !(b.team == Team::Player && b.kind == BuildingKind::Factory));
        g.train("tank");
        assert!(g.factory_queue.is_empty());
        assert_eq!(g.credits, 500.0);
    }

    #[test]
    fn triage_rally_formation_places_wounded_and_critical_units_behind_healthy_screen() {
        let mut g = Game::new();
        g.units.clear();
        g.ai_decision_timer = f32::INFINITY;
        for team in [Team::Player, Team::Enemy] {
            let sign = if team == Team::Player { 1.0 } else { -1.0 };
            let specs = [
                (UnitKind::Soldier, 0.2),
                (UnitKind::Rocket, 0.2),
                (UnitKind::Tank, 0.2),
                (UnitKind::Rocket, 0.4),
                (UnitKind::Rocket, 1.0),
                (UnitKind::Soldier, 1.0),
                (UnitKind::Soldier, 1.0),
                (UnitKind::Soldier, 1.0),
                (UnitKind::Tank, 1.0),
                (UnitKind::Tank, 1.0),
            ];
            for (i, (kind, health)) in specs.into_iter().enumerate() {
                g.spawn(team, kind);
                let u = g.units.last_mut().unwrap();
                u.hp = u.max_hp * health;
                u.x = (i as f32 - 4.5) * 2.5;
                u.z = sign * 28.0;
            }
            g.set_team_mode(team, Mode::Attack);
            g.set_team_mode(team, Mode::Retreat);
        }
        let slots = |team: Team| {
            let mut list: Vec<_> = g
                .units
                .iter()
                .filter(|u| u.team == team)
                .map(|u| (u.rally_x, u.rally_z.abs(), u.hp / u.max_hp))
                .collect();
            list.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
            list
        };
        let player_slots = slots(Team::Player);
        let enemy_slots = slots(Team::Enemy);
        assert_eq!(player_slots, enemy_slots, "triage must stay symmetric");
        let unique: std::collections::HashSet<(i32, i32)> = player_slots
            .iter()
            .map(|(x, z, _)| ((x * 100.0).round() as i32, (z * 100.0).round() as i32))
            .collect();
        assert_eq!(unique.len(), 10, "each unit needs a distinct rally slot");
        for u in &g.units {
            let health = u.hp / u.max_hp;
            if health <= CRITICAL_HEALTH {
                assert!(
                    (u.rally_z.abs() - 29.2).abs() < 0.01,
                    "critical unit {:?} should sit in rear row, got {}",
                    u.kind,
                    u.rally_z
                );
            } else {
                assert!(
                    (u.rally_z.abs() - 27.0).abs() < 0.01,
                    "front/support unit {:?} ({health}) should sit in row 0, got {}",
                    u.kind,
                    u.rally_z
                );
            }
        }
    }

    #[test]
    fn rear_rank_defenders_step_into_firing_range_when_front_line_is_engaged() {
        let mut game = Game::with_seed(26);
        game.units.clear();
        game.ai_decision_timer = f32::INFINITY;
        game.build_emplacement_for(Team::Player, 0);
        for b in &mut game.buildings {
            b.construction_remaining = 0.0;
        }
        for _ in 0..12 {
            game.spawn(Team::Player, UnitKind::Soldier);
            let u = game.units.last_mut().unwrap();
            u.x = u.rally_x;
            u.z = u.rally_z;
        }
        for _ in 0..12 {
            game.spawn(Team::Enemy, UnitKind::Soldier);
            let u = game.units.last_mut().unwrap();
            u.x = u.rally_x;
            u.z = u.rally_z;
            u.state = UnitState::Attack;
        }
        let mut saw_rear_step_up = false;
        for _ in 0..1200 {
            game.update(0.05);
            if game
                .units
                .iter()
                .any(|u| u.team == Team::Player && u.rally_z > 27.5 && u.z < 28.5)
            {
                saw_rear_step_up = true;
            }
            let enemy_alive = game.units.iter().any(|u| u.team == Team::Enemy && u.hp > 0.0);
            let player_alive = game.units.iter().any(|u| u.team == Team::Player && u.hp > 0.0);
            if !enemy_alive || !player_alive {
                break;
            }
        }
        assert!(
            saw_rear_step_up,
            "rear-rank defenders must step up when row 0 is engaged"
        );
        let value = |team: Team| -> f32 {
            game.units
                .iter()
                .filter(|u| u.team == team && u.hp > 0.0)
                .map(|u| u.kind.cost() * u.hp / u.max_hp)
                .sum()
        };
        assert!(
            value(Team::Player) > value(Team::Enemy),
            "gun-backed 12-rifle defender should hold: player {}, enemy {}",
            value(Team::Player),
            value(Team::Enemy)
        );
    }

    #[test]
    fn focus_fire_prefers_damaged_and_critical_targets_without_flipping_counters() {
        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Tank, 0.0, 0.0),
            (Team::Enemy, UnitKind::Tank, -2.0, -9.0),
            (Team::Enemy, UnitKind::Tank, 2.0, -9.0),
        ]);
        let shooter_id = g.units[0].id;
        let damaged_id = g.units[1].id;
        g.units[1].hp = UnitKind::Tank.health() * 0.5;
        g.combat_and_move(0.05);
        let player_shot = g
            .shots
            .iter()
            .find(|s| s.source_id == shooter_id)
            .expect("tank should fire");
        assert_eq!(player_shot.target_id, damaged_id);

        let mut g = isolated_units(&[
            (Team::Player, UnitKind::Tank, 0.0, 0.0),
            (Team::Enemy, UnitKind::Tank, -2.0, -9.0),
            (Team::Enemy, UnitKind::Soldier, 2.0, -9.0),
        ]);
        let shooter_id = g.units[0].id;
        let soldier_id = g.units[2].id;
        g.units[1].hp = 1.0;
        g.combat_and_move(0.05);
        let player_shot = g
            .shots
            .iter()
            .find(|s| s.source_id == shooter_id)
            .expect("tank should fire");
        assert_eq!(
            player_shot.target_id, soldier_id,
            "focus fire must not override rock-paper-scissors counter priority"
        );
    }

    #[test]
    fn sheltered_garrison_units_do_not_displace_active_gather_defenders_from_row_zero() {
        let mut g = Game::new();
        g.units.clear();
        g.ai_decision_timer = f32::INFINITY;
        for _ in 0..4 {
            g.spawn(Team::Player, UnitKind::Tank);
            let u = g.units.last_mut().unwrap();
            u.hp = u.max_hp * 0.4;
        }
        g.set_mode("attack");
        g.set_mode("retreat");
        for _ in 0..7 {
            g.spawn(Team::Player, UnitKind::Tank);
        }
        g.update(0.05);
        assert!(
            g.units
                .iter()
                .filter(|u| u.state == UnitState::Gather)
                .all(|u| (u.rally_z - 27.0).abs() < 0.01),
            "field defenders must keep row 0 while healthy reinforcements remain sheltered"
        );
        g.set_mode("gather");
        assert_eq!(
            g.units
                .iter()
                .filter(|u| {
                    u.state == UnitState::Gather
                        && (u.rally_z - 27.0).abs() < 0.01
                        && u.hp == u.max_hp
                })
                .count(),
            7,
            "releasing sheltered healthy tanks promotes them into row 0"
        );
    }
}
