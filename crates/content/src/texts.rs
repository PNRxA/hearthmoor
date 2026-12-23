//! Every text in the tables of the game, for translators. `hm-texts` puts them into the template together with the messages in the
//! code. Whoever adds a table with something to read adds it here; a test in the simulation finds what is missing.

use crate::*;

/// A text as a translator gets it.
#[derive(Clone, Debug)]
pub struct Text {
    /// For short ones that could mean several things.
    pub context: Option<&'static str>,
    pub text: String,
    /// What it is about.
    pub note: String,
}

/// "The Grey Stag" within a sentence.
pub fn title_inside(name: &str) -> String {
    match name.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => name.into(),
    }
}

/// Contexts of short texts in tables, for those who show them.
pub const ANSWER: &str = "answer to a story";
pub const HOUSE: &str = "house";
pub const HALL: &str = "town hall";
pub const JOB: &str = "job";
pub const LEADER: &str = "ruler of a realm";
pub const AGENT_NAME: &str = "name of an agent";
pub const CHAPTER: &str = "chapter of the saga";
/// Of a house, within a sentence.
pub const HOUSE_INSIDE: &str = "house, in a sentence";

impl HouseTier {
    pub fn word(&self) -> String {
        hm_words::known_in(HOUSE, self.name, &[])
    }
    pub fn inside(&self) -> String {
        hm_words::known_in(HOUSE_INSIDE, &self.name.to_lowercase(), &[])
    }
}
impl HallDef {
    pub fn word(&self) -> String {
        hm_words::known_in(HALL, self.name, &[])
    }
}

struct Pen(Vec<Text>);

impl Pen {
    /// A text that speaks for itself. Empty ones are skipped.
    fn text(&mut self, text: &str, note: impl Into<String>) {
        self.put(None, text, note);
    }
    fn put(&mut self, context: Option<&'static str>, text: &str, note: impl Into<String>) {
        if !text.is_empty() {
            self.0.push(Text {
                context,
                text: text.into(),
                note: note.into(),
            });
        }
    }
    fn lines(&mut self, lines: &[&str], note: &str) {
        for l in lines {
            self.text(l, note);
        }
    }
}

/// The names of all kinds of something.
macro_rules! names {
    ($pen:ident, $($kind:ident)*) => {$(
        for k in $kind::ALL { $pen.put(Some($kind::CONTEXT), k.name(), ""); }
    )*};
}
/// Those that are also needed within a sentence, where English has small letters.
macro_rules! inside {
    ($pen:ident, $($kind:ident)*) => {$(
        for k in $kind::ALL { $pen.put(Some($kind::CONTEXT_INSIDE), &k.name().to_lowercase(), ""); }
    )*};
}
/// All of them, in the order in which a translator would like to meet them. Some are there twice. The book must be closed.
pub fn all() -> Vec<Text> {
    let mut pen = Pen(Vec::new());
    let p = &mut pen;
    things(p);
    realms(p);
    stories(p);
    wild(p);
    heroes(p);
    people(p);
    gazette(p);
    pen.0
}

fn things(p: &mut Pen) {
    names!(p, Resource);
    inside!(p, Resource);
    for r in Resource::ALL {
        p.text(r.desc(), format!("About the goods \"{}\".", r.name()));
    }
    for b in BuildingKind::ALL {
        p.put(Some(BuildingKind::CONTEXT), b.name(), "");
        p.put(Some(BuildingKind::CONTEXT_INSIDE), &b.within_text(), "");
        p.text(b.def().desc, format!("About the building \"{}\".", b.name()));
    }
    for t in HOUSE_TIERS {
        p.put(Some(HOUSE), t.name, "");
        p.put(Some(HOUSE_INSIDE), &t.name.to_lowercase(), "");
    }
    for u in UnitKind::ALL {
        p.put(Some(UnitKind::CONTEXT), u.name(), "");
        p.put(Some(UnitKind::CONTEXT_INSIDE), &u.name().to_lowercase(), "");
        p.text(u.def().desc, format!("About the unit \"{}\".", u.name()));
    }
    names!(p, BuildCategory UnitClass Service Terrain Feature Season Weather PoiKind);
    inside!(p, Season);
}

fn realms(p: &mut Pen) {
    names!(p, Age TechBranch);
    for t in Tech::ALL {
        p.put(Some(Tech::CONTEXT), t.name(), "");
        p.text(t.def().desc, format!("About the technology \"{}\".", t.name()));
    }
    for k in Policy::ALL {
        p.put(Some(Policy::CONTEXT), k.name(), "");
        p.text(k.def().desc, format!("About the policy \"{}\".", k.name()));
    }
    names!(p, TaxRate);
    for c in Culture::ALL {
        let d = c.def();
        p.text(d.motto, format!("Motto of the people of {}.", c.name()));
        p.text(d.desc, format!("About the people of {}.", c.name()));
        p.put(
            Some(LEADER),
            d.leader,
            format!("Leads {}. Only the title needs translating.", c.name()),
        );
    }
    for k in MapKind::ALL {
        p.put(Some(MapKind::CONTEXT), k.name(), "");
        p.text(k.desc(), "");
    }
    for k in Temperament::ALL {
        p.put(Some(Temperament::CONTEXT), k.name(), "");
        p.text(k.desc(), "About rivals led by the computer.");
    }
    for k in RaiderMight::ALL {
        p.put(Some(RaiderMight::CONTEXT), k.name(), "");
        p.text(k.desc(), "About raiders.");
    }
    for k in Pace::ALL {
        p.put(Some(Pace::CONTEXT), k.name(), "");
        p.text(k.desc(), "About how fast the world runs.");
    }
    for k in Focus::ALL {
        p.put(Some(Focus::CONTEXT), k.name(), "What a town is known for.");
        p.put(
            Some(Focus::CONTEXT_INSIDE),
            &k.name().to_lowercase(),
            "What a town is known for.",
        );
        p.text(k.def().desc, format!("About towns known for \"{}\".", k.name()));
        p.text(
            k.def().wants,
            format!("The buildings that make a town known for \"{}\".", k.name()),
        );
    }
    for h in HALLS {
        p.put(Some(HALL), h.name, "");
        p.text(h.desc, format!("About the {}.", h.name));
    }
    for k in Project::ALL {
        p.put(Some(Project::CONTEXT), k.name(), "");
        p.text(k.def().desc, format!("About the {}, which a town can build.", k.name()));
    }
    for k in GovernorTrait::ALL {
        p.put(Some(GovernorTrait::CONTEXT), k.name(), "");
        p.text(k.def().desc, format!("About a governor who is \"{}\".", k.name()));
    }
    for k in Plea::ALL {
        p.put(Some(Plea::CONTEXT), k.name(), "What a governor asks the ruler for.");
        p.put(
            Some(Plea::CONTEXT_INSIDE),
            &k.name().to_lowercase(),
            "What a governor asks the ruler for.",
        );
        p.text(k.def().text, format!("A governor says why they want \"{}\".", k.name()));
    }
    p.lines(GOVERNOR_QUIRKS, "About a governor, of any gender. Has no subject.");
    p.lines(GOSSIP, "Small news. {g} is a governor, {t} a town.");
    for k in Deed::ALL {
        p.put(Some(Deed::CONTEXT), k.name(), "");
        p.text(k.def().desc, format!("How to do the great deed \"{}\".", k.name()));
        p.text(
            k.def().news,
            format!(
                "The great deed \"{}\" is done. {{realm}} is the name of a realm.",
                k.name()
            ),
        );
    }
    for s in SAGA {
        p.put(Some(CHAPTER), s.title, "");
        p.text(s.desc, format!("What to do for the chapter \"{}\".", s.title));
    }
    for k in Faith::ALL {
        p.put(Some(Faith::CONTEXT), k.name(), "");
        p.put(Some(Faith::CONTEXT_INSIDE), &title_inside(k.name()), "");
        p.text(k.def().desc, format!("About the faith \"{}\".", k.name()));
        p.text(k.def().saying, format!("What followers of \"{}\" say.", k.name()));
    }
    for k in Tenet::ALL {
        p.put(Some(Tenet::CONTEXT), k.name(), "");
        p.text(k.def().desc, format!("About the tenet \"{}\".", k.name()));
        p.text(k.def().rule, format!("What the tenet \"{}\" does.", k.name()));
    }
    for k in FaithStance::ALL {
        p.put(Some(FaithStance::CONTEXT), k.name(), "");
        p.text(k.desc(), format!("About \"{}\" towards other faiths.", k.name()));
        p.lines(k.rules(), &format!("What \"{}\" towards other faiths does.", k.name()));
    }
    for k in Mission::ALL {
        p.put(Some(Mission::CONTEXT), k.name(), "");
        p.text(k.def().desc, format!("About the errand \"{}\".", k.name()));
        p.text(k.def().gain, format!("What comes of the errand \"{}\".", k.name()));
    }
    for n in AGENT_NAMES {
        p.put(Some(AGENT_NAME), n, "A made-up name. Play with it, or leave it.");
    }
    p.lines(AGENT_QUIRKS, "About an agent, of any gender. Has no subject.");
}

fn stories(p: &mut Pen) {
    for k in Dilemma::ALL {
        let (d, name) = (k.def(), k.name());
        p.put(Some(Dilemma::CONTEXT), name, "");
        p.text(d.text, format!("The story \"{name}\"."));
        for (label, hint) in d.options {
            p.put(Some(ANSWER), label, format!("The story \"{name}\": a button."));
            p.text(hint, format!("The story \"{name}\": what the answer \"{label}\" does."));
        }
    }
    for k in Scenario::ALL {
        let (d, name) = (k.def(), k.name());
        p.put(Some(Scenario::CONTEXT), name, "");
        for (text, what) in [
            (d.tagline, "one line about it"),
            (d.setup, "how it begins"),
            (d.goal, "the goal"),
            (d.twist, "what is special"),
            (d.hint, "a hint"),
            (d.endings[0], "the end, without a medal"),
            (d.endings[1], "the end, with bronze"),
            (d.endings[2], "the end, with silver"),
            (d.endings[3], "the end, with gold"),
        ] {
            p.text(text, format!("The scenario \"{name}\": {what}."));
        }
    }
    names!(p, Medal);
}

fn wild(p: &mut Pen) {
    for k in Wildness::ALL {
        p.put(Some(Wildness::CONTEXT), k.name(), "How wild the nature of a world is.");
        p.text(k.desc(), "How wild the nature of a world is.");
    }
    for k in Cover::ALL {
        p.put(Some(Cover::CONTEXT), k.name(), "");
        p.text(k.desc(), format!("About the ground: {}.", k.name()));
    }
    for k in Hazard::ALL {
        let (d, name) = (k.def(), k.name());
        p.put(Some(Hazard::CONTEXT), name, "");
        p.text(d.desc, format!("About the danger \"{name}\"."));
        p.text(d.omen, format!("The danger \"{name}\" is coming."));
        p.text(d.news, format!("The danger \"{name}\" is here."));
        p.text(d.after, format!("The danger \"{name}\" is over."));
        p.lines(d.advice, &format!("What helps against the danger \"{name}\"."));
    }
    for k in Trouble::ALL {
        p.put(Some(Trouble::CONTEXT), k.name(), "Why a building stands still.");
        p.text(k.desc(), format!("A building is \"{}\".", k.name()));
    }
    for k in Beast::ALL {
        p.put(Some(Beast::CONTEXT), k.name(), "");
        p.text(k.def().desc, format!("About {}. Has no subject.", k.name()));
    }
    for k in Legend::ALL {
        p.put(Some(Legend::CONTEXT), k.name(), "");
        p.put(Some(Legend::CONTEXT_INSIDE), &title_inside(k.name()), "");
        p.text(k.def().desc, format!("About the legendary beast \"{}\".", k.name()));
        p.lines(
            &k.def().sightings,
            &format!("Signs of the legendary beast \"{}\".", k.name()),
        );
    }
    names!(p, LegendFate);
}

fn heroes(p: &mut Pen) {
    for k in Craft::ALL {
        p.put(Some(Craft::CONTEXT), k.name(), "Something a hero can be good at.");
        p.text(k.desc(), format!("About the craft \"{}\".", k.name()));
    }
    for k in Calling::ALL {
        p.put(Some(Calling::CONTEXT), k.name(), "A kind of hero, of any gender.");
        p.put(
            Some(Calling::CONTEXT_INSIDE),
            &k.name().to_lowercase(),
            "A kind of hero, of any gender.",
        );
        p.text(
            k.def().desc,
            format!("About the calling \"{}\". Has no subject.", k.name()),
        );
    }
    for k in Knack::ALL {
        p.put(Some(Knack::CONTEXT), k.name(), "Something a hero has learnt.");
        p.text(k.def().desc, format!("About the knack \"{}\".", k.name()));
        p.text(k.def().gain, format!("What the knack \"{}\" does.", k.name()));
    }
    for k in Kit::ALL {
        p.put(Some(Kit::CONTEXT), k.name(), "Something to pack for an expedition.");
        p.text(
            k.def().desc,
            format!("About \"{}\", packed for an expedition.", k.name()),
        );
        p.text(k.def().gain, format!("What packing \"{}\" does.", k.name()));
    }
    names!(p, Slot);
    for k in Relic::ALL {
        p.put(Some(Relic::CONTEXT), k.name(), "");
        p.text(k.def().desc, format!("About the relic \"{}\".", k.name()));
        p.text(
            k.def().gain,
            format!("What the relic \"{}\" does for whoever carries it.", k.name()),
        );
    }
    for k in Quest::ALL {
        p.put(Some(Quest::CONTEXT), k.name(), "Where an expedition goes.");
        p.text(
            k.def().desc,
            format!("About \"{}\", where an expedition goes.", k.name()),
        );
        p.text(k.def().rumour, format!("\"{}\" can be visited now.", k.name()));
        p.text(k.def().fades, format!("\"{}\" can no longer be visited.", k.name()));
    }
    for k in Scene::ALL {
        let (d, name) = (k.def(), k.name());
        p.put(Some(Scene::CONTEXT), name, "");
        p.text(d.text, format!("The scene \"{name}\"."));
        for c in &d.choices {
            p.put(Some(ANSWER), c.label, format!("The scene \"{name}\": a button."));
            let about = format!("The scene \"{name}\", after \"{}\"", c.label);
            p.text(
                c.win.text,
                format!("{about}: it went well. {{name}} is a hero, of any gender."),
            );
            p.text(
                c.lose.text,
                format!("{about}: it went badly. {{name}} is a hero, of any gender."),
            );
        }
    }
    for (k, (asks, strangers)) in Calling::ALL.iter().zip(ASKS.iter().zip(&STRANGERS)) {
        let note = format!(
            "Somebody wants to be a hero, as \"{}\". {{name}} can have any gender.",
            k.name()
        );
        p.lines(asks, &format!("{note} {{town}} is a town."));
        p.lines(strangers, &note);
    }
    p.lines(HERO_STONES, "On the gravestone of a hero. {name} can have any gender.");
    p.lines(
        &[
            WHY_SKILL, WHY_HARD, WHY_HELP, WHY_KIT, WHY_NO_KIT, WHY_HURT, WHY_DEADLY, WHY_SURE,
        ],
        "Why a chance is what it is. {name} is a hero, {n} a number, {thing} something to pack, {craft} what is asked for.",
    );
    p.lines(
        &[
            SET_OUT, ARRIVED, DECIDE, HOME_AGAIN, TURNED_BACK, GONE_ALREADY, LOST_PARTY, RIVALS, JOINED, INVITED,
        ],
        "News of an expedition. {name} is a hero, {realm} a realm, {place} the name of the goal and {scene} the name of a scene. Both names stand alone, as in a title.",
    );
    p.lines(
        &[
            NEW_HERO,
            WANTS_IN,
            NEW_LEVEL,
            HURT,
            HERO_DIED,
            HERO_FELL,
            HERO_SURVIVED,
            HERO_RETIRED,
            DIED_AMONG_FRIENDS,
            DIED_ALONE,
            NO_HARM,
        ],
        "News of a hero. {name} can have any gender, {calling} is a kind of hero.",
    );
    p.lines(
        &[
            RELIC_FOUND,
            RELIC_LOST,
            RELIC_TAKEN,
            RELIC_WON,
            RELIC_GIFT,
            PIECE_FOUND,
            MAP_WHOLE,
            FIRE_FOUND,
            EMBER_FOUND,
            EMBER_COLD,
            BROUGHT,
            NOTHING_FOUND,
        ],
        "What an expedition found. {thing} is the name of a relic, {things} a list, {realm} a realm, {name} a hero.",
    );
    p.lines(
        &[WAY_WALKED, WAY_PIECES, WAY_RESTS],
        "Why an expedition cannot go somewhere now.",
    );
}

fn people(p: &mut Pen) {
    for k in Nature::ALL {
        p.put(
            Some(Nature::CONTEXT),
            k.name(),
            "A person, of any gender, is like this.",
        );
        p.text(
            k.desc(),
            format!("About a person who is \"{}\". Has no subject.", k.name()),
        );
        p.lines(k.lines(), &format!("Somebody who is \"{}\" thinks this.", k.name()));
    }
    for k in Fame::ALL {
        let d = k.def();
        p.put(
            Some(Fame::CONTEXT),
            k.name(),
            "A title people give somebody, of any gender.",
        );
        p.text(d.desc, format!("How somebody became \"{}\". Has no subject.", k.name()));
        p.text(
            d.news,
            format!(
                "Somebody becomes \"{}\". {{name}} is the person, {{n}} their age, {{thing}} a wonder or an age.",
                k.name()
            ),
        );
        p.lines(d.epitaphs, &format!("On the gravestone of \"{}\".", k.name()));
    }
    for c in Cue::ALL {
        p.lines(
            c.lines(),
            &format!(
                "Somebody thinks this. What it is about: {}. {}",
                spaced(&format!("{c:?}")),
                ABOUT
            ),
        );
    }
    for k in BuildingKind::ALL {
        job(p, job_in(*k));
    }
    for j in [&BUILDER, &GOVERNOR, &AGENT, &HERO, &MARCHER, &JOBLESS] {
        job(p, j);
    }
    for t in [TODDLER, SCHOOL_AGE, HELPER, RETIRED] {
        p.put(Some(JOB), t, "In place of a job.");
    }
    p.text(MARCHING, "In place of a job. {thing} is a kind of squad.");
    p.text(
        LIVES_IN,
        "Where somebody lives. {thing} is a kind of house, {town} a town.",
    );
    p.lines(&[LODGES, SLEEPS_ROUGH, ON_THE_ROAD], "Where somebody lives.");
    for c in Chapter::ALL {
        p.lines(
            c.lines(),
            &format!(
                "From the story of somebody's life: {}. Has no subject. {}",
                spaced(&format!("{c:?}")),
                ABOUT
            ),
        );
    }
    p.text(PIN_NEWS, "{name} is a person, {what} a sentence about them.");
    for list in [PIN_DIED, PIN_FELL, PIN_LEFT, TAKEN] {
        p.lines(
            list,
            "News of somebody we follow. {name} can have any gender, {n} is an age, {realm} took {town}.",
        );
    }
    p.lines(
        &[NO_LONGER_WAITING, TOOK_OVER_ERRANDS],
        "{name} has died, {other} is somebody else.",
    );
    p.lines(
        BOOK_DIED,
        "A line in the chronicle. {name} was known as {thing} and died, aged {n}.",
    );
    p.lines(
        BOOK_STATUE,
        "A line in the chronicle. {name}, known as {thing}, has a statue in {town}.",
    );
    p.lines(EPITAPHS, "On a gravestone. {name} can have any gender.");
    p.lines(
        EPITAPHS_FALLEN,
        "On the gravestone of a soldier. {name} can have any gender.",
    );
    p.lines(PLINTHS, "On a statue. {name} can have any gender.");
    p.lines(FEUD_CAUSES, "Why two families have fallen out. Stands alone.");
    p.lines(FRIEND_CAUSES, "Why two families are friends. Stands alone.");
}

fn job(p: &mut Pen, j: &JobDef) {
    p.put(Some(JOB), j.title, "Somebody of any gender does this.");
    p.lines(j.lines, &format!("Somebody thinks this. Job: \"{}\".", j.title));
}

fn gazette(p: &mut Pen) {
    p.lines(MASTHEADS, "Name of a newspaper. {town} is a town.");
    p.lines(MOTTOES, "Motto of a newspaper.");
    for n in News::ALL {
        let note = format!("In the newspaper: {}. {ABOUT}", spaced(&format!("{n:?}")));
        for (title, text) in n.stories() {
            p.text(title, format!("Headline. {note}"));
            p.text(text, note.clone());
        }
    }
    for (title, text) in QUIET {
        p.text(title, "Headline of a day without news.");
        p.text(text, "In the newspaper, on a day without news.");
    }
    p.lines(
        AT_THE_FEAST,
        "In the newspaper, after a festival. {name} can have any gender.",
    );
    p.lines(SMALL_NEWS, "Small news in the newspaper.");
    for l in Letter::ALL {
        p.lines(l.lines(), "A letter to the newspaper.");
    }
    p.lines(ADS, "An advertisement in the newspaper.");
    for s in Season::ALL {
        p.lines(
            forecasts(*s),
            &format!("Weather forecast in the newspaper, for {}.", s.name()),
        );
    }
    for list in [
        REGISTER_ONE_BORN,
        REGISTER_ONE_DIED,
        REGISTER_ONE_CAME,
        REGISTER_ONE_WED,
    ] {
        p.lines(
            list,
            "In the newspaper: births, weddings, deaths and newcomers, when there was only one.",
        );
    }
    for list in [REGISTER_BORN, REGISTER_WED, REGISTER_DIED, REGISTER_CAME] {
        p.lines(
            list,
            "In the newspaper: births, weddings, deaths and newcomers. {n} is 2 or more. If your language has several forms for that, find words that fit all of them.",
        );
    }
    p.text(REGISTER_NOBODY, "In the newspaper.");
    p.text(GAZETTE_OUT, "{name} is a newspaper, {thing} its headline.");
}

const ABOUT: &str = "Places: {name} and {other} are people of any gender, {family} a family, {realm} a realm, {town} a town, {faith} a faith, {thing} and {place} what it is about, {n} a number.";

/// "TookWork" as "took work".
fn spaced(id: &str) -> String {
    let mut out = String::new();
    for c in id.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push(' ');
        }
        out.extend(c.to_lowercase());
    }
    out
}
