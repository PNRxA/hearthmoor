//! How a new world can differ from the usual one.

kinds! {
    /// The lie of the land.
    MapKind in "shape of the land" {
        Continent = "continent", "Continent";
        Islands = "islands", "Islands";
        TwoLands = "two_lands", "Two Lands";
        Highlands = "highlands", "Highlands";
    }
}

impl MapKind {
    pub const fn desc(self) -> &'static str {
        match self {
            MapKind::Continent => "One broad land with islands off its coast. Neighbours are a walk away.",
            MapKind::Islands => "Many lands with sea between. Most neighbours can only be reached by ship.",
            MapKind::TwoLands => "Two lands and a wide strait. Half the world will be a rumour for a long time.",
            MapKind::Highlands => "Peaks, passes and narrow valleys. Rich in stone and ore, mean with flat ground.",
        }
    }
}

kinds! {
    /// How rival realms led by the computer see the world.
    Temperament in "temper of rivals" {
        Gentle = "gentle", "Gentle";
        Mixed = "mixed", "Mixed";
        Fierce = "fierce", "Fierce";
    }
}

impl Temperament {
    pub const fn desc(self) -> &'static str {
        match self {
            Temperament::Gentle => "They never start a war, and forgive more than you deserve.",
            Temperament::Mixed => "Some trade, some sulk, and now and then one of them marches.",
            Temperament::Fierce => "They arm early, bear grudges and count your soldiers.",
        }
    }
    /// Multiplies how warlike a ruler is.
    pub const fn war(self) -> f32 {
        match self {
            Temperament::Gentle => 0.6,
            Temperament::Mixed => 1.0,
            Temperament::Fierce => 1.45,
        }
    }
}

kinds! {
    /// How many turn up when raiders come.
    RaiderMight in "raiders" {
        Timid = "timid", "Timid";
        Usual = "usual", "Usual";
        Bold = "bold", "Bold";
    }
}

impl RaiderMight {
    pub const fn desc(self) -> &'static str {
        match self {
            RaiderMight::Timid => "Smaller bands, and longer naps between raids.",
            RaiderMight::Usual => "As many as your riches deserve.",
            RaiderMight::Bold => "Larger bands that come back sooner. Build walls.",
        }
    }
    /// Multiplies the number of bands in a raid.
    pub const fn bands(self) -> f32 {
        match self {
            RaiderMight::Timid => 0.6,
            RaiderMight::Usual => 1.0,
            RaiderMight::Bold => 1.6,
        }
    }
    /// Multiplies the time between raids.
    pub const fn rest(self) -> f32 {
        match self {
            RaiderMight::Timid => 1.5,
            RaiderMight::Usual => 1.0,
            RaiderMight::Bold => 0.7,
        }
    }
}

kinds! {
    /// How fast realms work, eat, learn and grow. Marching, fighting and the seasons keep their own time.
    Pace in "pace of the world" {
        Relaxed = "relaxed", "Relaxed";
        Normal = "normal", "Normal";
        Brisk = "brisk", "Brisk";
    }
}

impl Pace {
    pub const fn desc(self) -> &'static str {
        match self {
            Pace::Relaxed => "Realms work, eat and learn a quarter slower. Time for a second cup.",
            Pace::Normal => "The pace the world was made for.",
            Pace::Brisk => "Realms work, eat and learn half as fast again. Keep up.",
        }
    }
    /// Seconds of economy in one second of the world.
    pub const fn rate(self) -> f32 {
        match self {
            Pace::Relaxed => 0.75,
            Pace::Normal => 1.0,
            Pace::Brisk => 1.5,
        }
    }
    /// How often a realm's economy moves on in the `n`th second of the world. Averages [`Pace::rate`].
    pub const fn beats(self, n: u64) -> u32 {
        match self {
            Pace::Relaxed => !n.is_multiple_of(4) as u32,
            Pace::Normal => 1,
            Pace::Brisk => 1 + (n % 2) as u32,
        }
    }
}
