use crate::{Cost, Resource::*, Tech, book};

kinds_with_room! {
    /// A unit is a squad: one simulated entity drawn as several figures.
    UnitKind in "unit" {
        Settler = "settler", "Settlers";
        Scout = "scout", "Scouts";
        Caravan = "caravan", "Trade Caravan";
        Pilgrim = "pilgrim", "Pilgrims";
        Militia = "militia", "Militia";
        Spearman = "spearman", "Spearmen";
        Swordsman = "swordsman", "Swordsmen";
        Archer = "archer", "Archers";
        Crossbowman = "crossbowman", "Crossbowmen";
        Horseman = "horseman", "Horsemen";
        Knight = "knight", "Knights";
        Catapult = "catapult", "Catapult";
        Cannon = "cannon", "Bombard";
        Raider = "raider", "Raiders";
        RaiderArcher = "raider_archer", "Raider Archers";
        Warlord = "warlord", "Raider Warlord";
        // Ships
        FishingBoat = "fishing_boat", "Fishing Boat";
        TransportCog = "transport_cog", "Transport Cog";
        TradeShip = "trade_ship", "Trade Ship";
        Galley = "galley", "Galley";
        Frigate = "frigate", "Frigate";
        PirateShip = "pirate_ship", "Pirate Ship";
    }
    + spare {
        Added1 = "added_unit_1";
        Added2 = "added_unit_2";
        Added3 = "added_unit_3";
        Added4 = "added_unit_4";
        Added5 = "added_unit_5";
        Added6 = "added_unit_6";
        Added7 = "added_unit_7";
        Added8 = "added_unit_8";
    }
}

kinds! {
    UnitClass in "class of units" {
        Civilian = "civilian", "Civilian";
        Infantry = "infantry", "Infantry";
        Spear = "spear", "Anti-cavalry";
        Ranged = "ranged", "Ranged";
        Cavalry = "cavalry", "Cavalry";
        Siege = "siege", "Siege";
        Ship = "ship", "Warship";
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UnitDef {
    pub class: UnitClass,
    pub desc: &'static str,
    pub cost: Cost,
    /// Citizens who leave the population to form the squad.
    pub pop: u32,
    pub train_secs: f32,
    pub hp: f32,
    /// Damage per attack.
    pub attack: f32,
    pub armor: f32,
    /// Its shots go straight through armour.
    pub pierce: bool,
    /// In tiles; about 1.2 for melee.
    pub range: f32,
    pub attack_secs: f32,
    /// Tiles per second on open ground.
    pub speed: f32,
    /// In tiles.
    pub vision: f32,
    /// Gold per minute.
    pub upkeep: f32,
    pub tech: Option<Tech>,
    /// Figures drawn at full strength.
    pub figures: u8,
    /// `false` for raiders and other units that players cannot train.
    pub trainable: bool,
}

impl UnitClass {
    /// Damage multiplier of `self` attacking `target`.
    pub const fn versus(self, target: UnitClass) -> f32 {
        use UnitClass::*;
        match (self, target) {
            (Spear, Cavalry) => 2.0,
            (Cavalry, Ranged) | (Cavalry, Siege) => 1.6,
            (Infantry, Spear) => 1.35,
            (Ranged, Spear) | (Ranged, Infantry) => 1.2,
            (Ranged, Cavalry) => 0.8,
            (Siege, Civilian) | (Siege, Infantry) | (Siege, Cavalry) => 0.5,
            // Arrows stick in planks; from a rolling deck it is hard to hit people ashore.
            (Ranged, Ship) => 0.7,
            (Ship, Infantry) | (Ship, Spear) | (Ship, Ranged) | (Ship, Cavalry) | (Ship, Siege) => 0.7,
            _ => 1.0,
        }
    }
    /// Damage multiplier against buildings.
    pub const fn versus_buildings(self) -> f32 {
        match self {
            UnitClass::Siege => 5.0,
            UnitClass::Ranged => 0.25,
            UnitClass::Civilian => 0.0,
            UnitClass::Ship => 0.5,
            _ => 0.6,
        }
    }
}

/// What stands in a spare place nobody uses.
const NOBODY: UnitDef = UnitDef {
    class: UnitClass::Civilian,
    desc: "",
    cost: &[],
    pop: 1,
    train_secs: 1.0,
    hp: 1.0,
    attack: 0.0,
    armor: 0.0,
    pierce: false,
    range: 0.0,
    attack_secs: 1.0,
    speed: 1.0,
    vision: 1.0,
    upkeep: 0.0,
    tech: None,
    figures: 1,
    trainable: false,
};

macro_rules! unit {
    ($class:ident, $desc:literal, cost $cost:expr, pop $pop:literal, train $train:literal, hp $hp:literal, atk $atk:literal,
     armor $armor:literal, range $range:literal, every $every:literal, speed $speed:literal, vision $vision:literal,
     upkeep $up:literal, tech $tech:expr, figures $fig:literal, trainable $t:literal) => {
        UnitDef {
            class: UnitClass::$class,
            desc: $desc,
            cost: $cost,
            pop: $pop,
            train_secs: $train,
            hp: $hp,
            attack: $atk,
            armor: $armor,
            pierce: false,
            range: $range,
            attack_secs: $every,
            speed: $speed,
            vision: $vision,
            upkeep: $up,
            tech: $tech,
            figures: $fig,
            trainable: $t,
        }
    };
}

impl UnitKind {
    /// As this world has it: the open book first, and the table below if there is none.
    pub fn def(self) -> &'static UnitDef {
        match book::open() {
            Some(b) => &b.units[self.index()].1,
            None => self.usual(),
        }
    }
    pub fn name(self) -> &'static str {
        match book::open() {
            Some(b) => b.units[self.index()].0,
            None => self.usual_name(),
        }
    }
    /// As it is in the game as it comes.
    pub const fn usual(self) -> &'static UnitDef {
        const T: &[UnitDef; UnitKind::ALL.len()] = &[
            unit!(Civilian, "Families ready to found a new town anywhere inside or beyond your borders.",
                cost &[(Food, 120.0), (Wood, 120.0), (Tools, 5.0)], pop 5, train 45.0, hp 60.0, atk 0.0, armor 0.0, range 0.0, every 1.0, speed 1.4, vision 6.0, upkeep 0.0, tech Some(Tech::Wayfinding), figures 4, trainable true),
            unit!(Civilian, "Fast and far-sighted. Explores ruins and hidden places. Can explore on its own.",
                cost &[(Food, 40.0), (Gold, 15.0)], pop 1, train 15.0, hp 50.0, atk 3.0, armor 0.0, range 1.2, every 1.5, speed 3.0, vision 10.0, upkeep 0.5, tech None, figures 1, trainable true),
            unit!(Civilian, "Carries goods between towns and realms, earning gold with every trip.",
                cost &[(Wood, 60.0), (Gold, 40.0)], pop 1, train 25.0, hp 70.0, atk 0.0, armor 0.0, range 0.0, every 1.0, speed 1.8, vision 5.0, upkeep 0.0, tech Some(Tech::Trade), figures 1, trainable true),
            unit!(Civilian, "Walk to a town in another realm by themselves, singing. They bring back gold and stories, and leave a little of their faith behind.",
                cost &[(Food, 40.0), (Cloth, 5.0)], pop 1, train 30.0, hp 70.0, atk 0.0, armor 0.0, range 0.0, every 1.0, speed 1.7, vision 5.0, upkeep 0.0, tech Some(Tech::Theology), figures 4, trainable true),
            unit!(Infantry, "Townsfolk with clubs and courage. Cheap, quick to raise, quick to fall.",
                cost &[(Food, 30.0), (Wood, 20.0)], pop 2, train 12.0, hp 80.0, atk 7.0, armor 0.0, range 1.2, every 1.2, speed 1.8, vision 6.0, upkeep 1.0, tech None, figures 4, trainable true),
            unit!(Spear, "A wall of spears that stops cavalry cold.",
                cost &[(Food, 45.0), (Wood, 35.0), (Gold, 10.0)], pop 2, train 18.0, hp 120.0, atk 10.0, armor 1.0, range 1.5, every 1.3, speed 1.7, vision 6.0, upkeep 2.0, tech Some(Tech::BronzeWorking), figures 5, trainable true),
            unit!(Infantry, "Armoured professionals. The backbone of any army.",
                cost &[(Food, 60.0), (Weapons, 12.0), (Gold, 25.0)], pop 2, train 24.0, hp 170.0, atk 16.0, armor 3.0, range 1.2, every 1.2, speed 1.7, vision 6.0, upkeep 3.5, tech Some(Tech::IronWorking), figures 5, trainable true),
            unit!(Ranged, "Rain arrows from behind the lines.",
                cost &[(Food, 40.0), (Wood, 45.0), (Gold, 15.0)], pop 2, train 18.0, hp 80.0, atk 9.0, armor 0.0, range 5.0, every 1.6, speed 1.8, vision 8.0, upkeep 2.0, tech Some(Tech::Archery), figures 5, trainable true),
            UnitDef {
                pierce: true,
                ..unit!(Ranged, "Slow to load, but bolts punch straight through armour.",
                cost &[(Food, 50.0), (Weapons, 10.0), (Gold, 35.0)], pop 2, train 26.0, hp 110.0, atk 20.0, armor 1.0, range 5.5, every 2.4, speed 1.6, vision 8.0, upkeep 4.0, tech Some(Tech::Machinery), figures 5, trainable true)
            },
            unit!(Cavalry, "Swift riders for raids and for running down archers.",
                cost &[(Food, 80.0), (Gold, 40.0)], pop 2, train 24.0, hp 140.0, atk 13.0, armor 1.0, range 1.2, every 1.2, speed 3.2, vision 8.0, upkeep 3.5, tech Some(Tech::HorsebackRiding), figures 3, trainable true),
            unit!(Cavalry, "Heavy horse in full plate. Devastating on the charge.",
                cost &[(Food, 110.0), (Weapons, 20.0), (Gold, 80.0)], pop 2, train 36.0, hp 240.0, atk 24.0, armor 5.0, range 1.2, every 1.3, speed 2.8, vision 8.0, upkeep 7.0, tech Some(Tech::Chivalry), figures 3, trainable true),
            unit!(Siege, "Hurls boulders at walls from a safe distance. Guard it well.",
                cost &[(Planks, 60.0), (Stone, 40.0), (Gold, 50.0)], pop 2, train 40.0, hp 100.0, atk 30.0, armor 0.0, range 7.0, every 4.0, speed 1.0, vision 6.0, upkeep 5.0, tech Some(Tech::Engineering), figures 1, trainable true),
            unit!(Siege, "Gunpowder has ended the age of walls.",
                cost &[(Metal, 80.0), (Planks, 40.0), (Gold, 120.0)], pop 2, train 50.0, hp 130.0, atk 60.0, armor 1.0, range 8.0, every 4.5, speed 1.0, vision 6.0, upkeep 9.0, tech Some(Tech::Gunpowder), figures 1, trainable true),
            unit!(Infantry, "Lawless bands from the wilds.",
                cost &[], pop 0, train 0.0, hp 85.0, atk 8.0, armor 0.0, range 1.2, every 1.2, speed 1.9, vision 6.0, upkeep 0.0, tech None, figures 4, trainable false),
            unit!(Ranged, "Outlaws with hunting bows.",
                cost &[], pop 0, train 0.0, hp 60.0, atk 7.0, armor 0.0, range 4.5, every 1.7, speed 1.9, vision 7.0, upkeep 0.0, tech None, figures 4, trainable false),
            unit!(Infantry, "Leads the raids. Bring an army.",
                cost &[], pop 0, train 0.0, hp 420.0, atk 26.0, armor 4.0, range 1.4, every 1.4, speed 1.6, vision 7.0, upkeep 0.0, tech None, figures 3, trainable false),
            unit!(Civilian, "Works the nearest fish shoal by itself and brings the catch home to your harbour.",
                cost &[(Wood, 60.0), (Gold, 15.0)], pop 1, train 20.0, hp 90.0, atk 0.0, armor 0.0, range 0.0, every 1.0, speed 1.8, vision 6.0, upkeep 0.0, tech Some(Tech::Sailing), figures 1, trainable true),
            unit!(Civilian, "Carries up to six squads across the sea. Right-click it to go aboard, then right-click a shore to land.",
                cost &[(Planks, 70.0), (Cloth, 10.0), (Gold, 20.0)], pop 1, train 30.0, hp 220.0, atk 0.0, armor 1.0, range 0.0, every 1.0, speed 2.4, vision 8.0, upkeep 1.0, tech Some(Tech::Sailing), figures 1, trainable true),
            unit!(Civilian, "Trades between docks. The further it sails, the better it pays, far beyond what a caravan earns.",
                cost &[(Planks, 80.0), (Cloth, 10.0), (Gold, 60.0)], pop 1, train 35.0, hp 170.0, atk 0.0, armor 0.0, range 0.0, every 1.0, speed 2.5, vision 7.0, upkeep 0.0, tech Some(Tech::Sailing), figures 1, trainable true),
            unit!(Ship, "Oars, archers and a bronze ram. Hunts pirates and guards your traders.",
                cost &[(Planks, 80.0), (Metal, 15.0), (Gold, 40.0)], pop 2, train 35.0, hp 280.0, atk 16.0, armor 1.0, range 5.0, every 1.6, speed 2.9, vision 9.0, upkeep 4.0, tech Some(Tech::Shipbuilding), figures 1, trainable true),
            unit!(Ship, "Two decks of cannon. Rules the waves and breaks the walls of any town within reach of the sea.",
                cost &[(Planks, 160.0), (Metal, 90.0), (Cloth, 40.0), (Gold, 180.0)], pop 3, train 70.0, hp 560.0, atk 44.0, armor 4.0, range 8.0, every 3.2, speed 2.7, vision 10.0, upkeep 11.0, tech Some(Tech::Gunpowder), figures 1, trainable true),
            unit!(Ship, "Black sails and bad manners. Preys on traders and quiet harbours.",
                cost &[], pop 0, train 0.0, hp 190.0, atk 11.0, armor 0.0, range 4.5, every 1.8, speed 2.6, vision 9.0, upkeep 0.0, tech None, figures 1, trainable false),
        ];
        if self.is_spare() {
            return &NOBODY;
        }
        &T[self as usize]
    }
    pub fn is_military(self) -> bool {
        !matches!(self.def().class, UnitClass::Civilian)
    }
    /// Moves on water and never on land.
    pub const fn is_ship(self) -> bool {
        use UnitKind::*;
        matches!(
            self,
            FishingBoat | TransportCog | TradeShip | Galley | Frigate | PirateShip
        )
    }
    /// Squads it can carry.
    pub const fn hold(self) -> usize {
        if matches!(self, UnitKind::TransportCog) { 6 } else { 0 }
    }
    /// Runs trade routes.
    pub const fn trades(self) -> bool {
        matches!(self, UnitKind::Caravan | UnitKind::TradeShip)
    }
}
