//! The `Workshop` class: maps, scenarios and mods that players make. The rules are in `hm-mods`; this shows them to GDScript.
//!
//! The map being drawn lives in [`desk`], so that it is still there after it has been tried out in a world of its own.

pub mod desk;
mod form;

use crate::{
    dict::{dict_of, dicts, or_null, shown, strings},
    game_client::user_path,
    mirror::mirror,
    view::terrain_color,
};
use desk::desk;
use godot::{
    classes::{Image, ImageTexture, RefCounted, image::Format},
    prelude::*,
};
use hm_content::*;
use hm_mods::{
    Kind, Library, Loadout, MapFile, Problem, Problems,
    art::Picture,
    check::{Finding, check},
    edit::{Editor, Ground, Symmetry, Tool},
    library::{Entry, already},
    limits,
    pack::ENDING,
    scenario::{self, Source},
};
use hm_words::{known, say, told};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Where the game keeps what players make. It is laid out like the library of a server.
pub fn root() -> PathBuf {
    user_path("workshop")
}
fn library() -> Library {
    Library::new(root())
}
/// Where files to give away are put.
fn shared() -> PathBuf {
    root().join("shared")
}

/// All of it for the player to read, one line for each. Each is put into words by itself, so that the last is not cut off.
fn words(p: &Problems) -> String {
    p.iter().map(|p| told(&p.said())).collect::<Vec<_>>().join("\n")
}
fn outcome(r: Result<(), Problems>) -> GString {
    GString::from(&r.err().as_ref().map(words).unwrap_or_default())
}

fn texts(v: Option<Variant>) -> Vec<String> {
    let all = v.and_then(|v| v.try_to::<VarArray>().ok()).unwrap_or_default();
    all.iter_shared()
        .map(|v| v.to_string())
        .take(limits::MODS * 2)
        .collect()
}
fn text(d: &VarDictionary, key: &str) -> Option<String> {
    d.get(key)
        .filter(|v| !v.is_nil())
        .map(|v| v.to_string())
        .filter(|s| !s.is_empty())
}

/// What `start_solo` was told about mods: `mods`, `custom_map`, `custom_scenario`, or `draft` for what lies on the desk, which is a
/// scenario if `draft_scenario` says so.
pub fn loadout(opts: &VarDictionary) -> Result<Arc<Loadout>, String> {
    let mods = texts(opts.get("mods"));
    let on = |key: &str| opts.get(key).is_some_and(|v| v.booleanize());
    let made = if on("draft") {
        desk().borrow().loadout(&library(), on("draft_scenario"))
    } else {
        let (scenario, map) = (text(opts, "custom_scenario"), text(opts, "custom_map"));
        library().loadout(&mods, scenario.as_deref(), map.as_deref())
    };
    made.map(Arc::new).map_err(|p| words(&p))
}

fn kind_of(id: &GString) -> Option<Kind> {
    let kind = Kind::from_id(&id.to_string());
    if kind.is_none() {
        godot_error!("Workshop: there is no kind \"{id}\"");
    }
    kind
}

fn entry(kind: Kind, e: &Entry) -> VarDictionary {
    // The examples are translated like the rest of the game.
    let say = |text: &str| {
        if e.sample { known(text, &[]) } else { text.to_string() }
    };
    let mut d = dict_of! {
        "id": e.id, "name": say(&e.name), "author": e.author, "about": say(&e.about), "version": e.version, "sample": e.sample,
        "problems": strings(e.problems.iter().map(String::as_str)), "w": e.size.0, "h": e.size.1, "starts": e.starts as i64,
    };
    if kind == Kind::Mod
        && let Ok(m) = library().a_mod(&e.id)
    {
        let c = m.contents();
        let parts = |ids: Vec<(String, String)>| {
            dicts(
                ids.into_iter()
                    .map(|(id, name)| dict_of! { "id": format!("{}/{id}", e.id), "name": say(&name) }),
            )
        };
        let maps = m.maps.iter().map(|(id, m)| (id.clone(), m.name.clone())).collect();
        let named = |id: String| {
            let name = m.scenario(&id).card().map(|c| c.name).unwrap_or_default();
            (id, name)
        };
        let scenarios = m.scenarios().into_iter().map(named).collect();
        d.set("maps", &parts(maps));
        d.set("scenarios", &parts(scenarios));
        d.set(
            "contents",
            &dict_of! {
                "new_buildings": c.new_buildings as i64, "changed_buildings": c.changed_buildings as i64,
                "new_units": c.new_units as i64, "changed_units": c.changed_units as i64, "stories": c.stories as i64,
                "names": c.names as i64, "maps": c.maps as i64, "scenarios": c.scenarios as i64,
            },
        );
    }
    if kind == Kind::Scenario
        && let Ok(c) = library().scenario(&e.id).and_then(|s| s.card())
    {
        d.set("map", &or_null(c.map.as_deref()));
        d.set("mods", &strings(c.mods.iter().map(String::as_str)));
    }
    d
}

fn finding(f: &Finding) -> VarDictionary {
    dict_of! { "fatal": f.fatal, "text": f.text, "at": f.at.map_or(Vector2i::new(-1, -1), crate::dict::tile) }
}

fn problem(p: &Problem) -> VarDictionary {
    dict_of! { "file": p.file, "field": p.field, "text": p.what }
}

/// A picture from a mod.
pub fn texture(p: &Picture) -> Option<Gd<ImageTexture>> {
    let px = PackedByteArray::from(&p.px[..]);
    let img = Image::create_from_data(p.w as i32, p.h as i32, false, Format::RGBA8, &px)?;
    ImageTexture::create_from_image(&img)
}

/// One pixel for each tile, with dots where realms begin.
fn paint(m: &MapFile) -> Option<Gd<ImageTexture>> {
    let mut px = Vec::with_capacity(m.terrain.len() * 3);
    for (t, f) in m.terrain.iter().zip(&m.feature) {
        let (r, g, b) = match f {
            Feature::Forest | Feature::Palm => (0x3f, 0x74, 0x43),
            Feature::Pine => (0x2d, 0x61, 0x50),
            _ => terrain_color(*t),
        };
        px.extend([r, g, b]);
    }
    for s in &m.starts {
        for (dx, dy) in (-2..=2).flat_map(|y| (-2..=2).map(move |x| (x, y))) {
            if let Some(p) = m.has(i32::from(s.x) + dx, i32::from(s.y) + dy) {
                let rim = dx.abs() == 2 || dy.abs() == 2;
                let c = if rim { [0x1f, 0x1b, 0x2e] } else { [0xfb, 0xdf, 0x6b] };
                let i = m.idx(p) * 3;
                px[i..i + 3].copy_from_slice(&c);
            }
        }
    }
    let img = Image::create_from_data(m.w.into(), m.h.into(), false, Format::RGB8, &PackedByteArray::from(px))?;
    ImageTexture::create_from_image(&img)
}

fn tool(d: &VarDictionary) -> Option<Tool> {
    let what = text(d, "what").unwrap_or_default();
    let ground = || {
        Some(Ground {
            terrain: Terrain::from_id(&what)?,
            fresh: d.get("fresh").is_some_and(|v| v.booleanize()),
        })
    };
    let density = d
        .get("density")
        .and_then(|v| v.try_to_relaxed::<i64>().ok())
        .unwrap_or(100);
    Some(match text(d, "tool")?.as_str() {
        "ground" => Tool::Ground(ground()?),
        "fill" => Tool::Fill(ground()?),
        "growth" => Tool::Growth(Feature::from_id(&what)?, density.clamp(1, 100) as u8),
        "raise" => Tool::Raise,
        "lower" => Tool::Lower,
        "river" => Tool::River,
        "start" => Tool::Start,
        "site" => Tool::Site(PoiKind::from_id(&what)?),
        "herd" => Tool::Herd(Beast::from_id(&what)?),
        "clear" => Tool::Clear,
        _ => return None,
    })
}

const SYMMETRIES: [&str; 6] = ["none", "left_right", "top_bottom", "both", "turned", "quarters"];

fn side(n: i64) -> u16 {
    n.clamp(limits::MAP_LEAST.into(), limits::MAP_MOST.into()) as u16
}

/// Everything here belongs to the game and not to an object, so call it on the class: `Workshop.list("map")`. Kinds are "map",
/// "scenario" and "mod". Functions that can fail return "" or say what is wrong, one line for each problem.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct Workshop {
    base: Base<RefCounted>,
}

#[godot_api]
impl Workshop {
    // -- what there is --

    /// Where it all lies on disk, with the guide to it.
    #[func]
    fn folder() -> GString {
        for sub in ["maps", "scenarios", "mods", "shared"] {
            // Without them there is nothing to open, and saying so is up to whoever opens it.
            let _ = fs::create_dir_all(root().join(sub));
        }
        let _ = fs::write(root().join("MODDING.md"), include_str!("../../../../docs/MODDING.md"));
        GString::from(&root().to_string_lossy().into_owned())
    }

    /// `[{id, name, author, about, version, sample, problems, w, h, starts}]`, and for mods `maps`, `scenarios` and `contents`.
    #[func]
    fn list(kind: GString) -> Array<VarDictionary> {
        let Some(kind) = kind_of(&kind) else {
            return Array::new();
        };
        dicts(library().list(kind).iter().map(|e| entry(kind, e)))
    }

    #[func]
    fn entry(kind: GString, id: GString) -> VarDictionary {
        let Some(kind) = kind_of(&kind) else {
            return VarDictionary::new();
        };
        entry(kind, &library().entry(kind, &id.to_string()))
    }

    /// A picture of a map, one pixel for each tile. A map of a mod is called `mod_id/map_id`.
    #[func]
    fn picture(id: GString) -> Option<Gd<ImageTexture>> {
        let id = id.to_string();
        let map = match id.split_once('/') {
            Some((m, i)) => library().a_mod(m).ok()?.maps.get(i)?.clone(),
            None => library().map(&id).ok()?,
        };
        paint(&map)
    }

    /// How many places a map has for realms, 0 if it cannot be read.
    #[func]
    fn starts_of(id: GString) -> i64 {
        let id = id.to_string();
        let n = match id.split_once('/') {
            Some((m, i)) => library()
                .a_mod(m)
                .ok()
                .and_then(|m| m.maps.get(i).map(|m| m.starts.len())),
            None => library().map(&id).ok().map(|m| m.starts.len()),
        };
        n.unwrap_or(0) as i64
    }

    /// Whether these can be played together: "" or why not.
    #[func]
    fn try_out(opts: VarDictionary) -> GString {
        GString::from(&loadout(&opts).err().unwrap_or_default())
    }

    // -- keeping things in order --

    /// What the scenarios are called that could not be played any more without this map.
    #[func]
    fn played_on(map: GString) -> PackedStringArray {
        let all = library().played_on(&map.to_string());
        all.iter().map(|t| shown(t)).collect()
    }

    #[func]
    fn delete(kind: GString, id: GString) -> GString {
        let Some(kind) = kind_of(&kind) else {
            return GString::new();
        };
        outcome(library().delete(kind, &id.to_string()))
    }

    /// Returns `{id, error}` of a copy that belongs to the player. A mod keeps its id, so its copy takes the place of the one that
    /// came with the game or as one file.
    #[func]
    fn duplicate(kind: GString, id: GString) -> VarDictionary {
        let Some(kind) = kind_of(&kind) else {
            return VarDictionary::new();
        };
        let (lib, id) = (library(), id.to_string());
        let made = match kind {
            Kind::Map => lib.map(&id).and_then(|mut m| {
                m.name = copy_name(&m.name);
                let new = lib.free_id(kind, &m.name);
                lib.save_map(&new, &m).map(|()| new)
            }),
            Kind::Scenario => lib.scenario(&id).and_then(|mut s| {
                let name = copy_name(&s.card()?.name);
                let new = lib.free_id(kind, &name);
                s.table.insert("name".into(), toml::Value::String(name));
                lib.save_scenario(&new, &s).map(|()| new)
            }),
            Kind::Mod => lib.a_mod(&id).and_then(|m| lib.save_mod(&m).map(|()| id.clone())),
        };
        done(made)
    }

    /// Changes what a map or scenario is called. Its file keeps its name, because scenarios ask for maps by it.
    #[func]
    fn rename(kind: GString, id: GString, name: GString) -> GString {
        let Some(kind) = kind_of(&kind) else {
            return GString::new();
        };
        let (lib, id, name) = (library(), id.to_string(), clean(&name, limits::NAME));
        if name.is_empty() {
            return shown(&say!("Give it a name."));
        }
        outcome(match kind {
            Kind::Map => lib.map(&id).and_then(|mut m| {
                m.name = name;
                lib.save_map(&id, &m)
            }),
            Kind::Scenario => lib.scenario(&id).and_then(|mut s| {
                s.table.insert("name".into(), toml::Value::String(name));
                lib.save_scenario(&id, &s)
            }),
            Kind::Mod => return shown(&say!("The name of a mod is in its file \"mod.toml\".")),
        })
    }

    // -- giving and taking --

    /// Packs something into one file to give away. Returns `{path, error}`. Without a path it goes to the folder for shared files.
    #[func]
    fn export(kind: GString, id: GString, path: GString) -> VarDictionary {
        let Some(kind) = kind_of(&kind) else {
            return VarDictionary::new();
        };
        let (id, path) = (id.to_string(), path.to_string());
        let made = library().export(kind, &id).map_err(|p| words(&p)).and_then(|bytes| {
            let path = if path.is_empty() {
                let _ = fs::create_dir_all(shared());
                free_place(&shared(), &id, &bytes)
            } else {
                PathBuf::from(path)
            };
            let done = fs::write(&path, bytes).map(|()| path);
            done.map_err(|e| told(&say!("The file could not be written: {why}.", why = e.to_string())))
        });
        let (path, error) = match made {
            Ok(path) => (path.to_string_lossy().into_owned(), GString::new()),
            Err(what) => (String::new(), GString::from(&what)),
        };
        dict_of! { "path": path, "error": error }
    }

    /// Files that could be taken in: `[{path, name, place}]`, from the folder for shared files and the one for downloads.
    #[func]
    fn offers() -> Array<VarDictionary> {
        let downloads = godot::classes::Os::singleton()
            .get_system_dir(godot::classes::os::SystemDir::DOWNLOADS)
            .to_string();
        let mut out = Vec::new();
        for (place, dir) in [("shared", shared()), ("downloads", PathBuf::from(&downloads))] {
            let Some(files) = Some(&dir)
                .filter(|d| !d.as_os_str().is_empty())
                .and_then(|d| fs::read_dir(d).ok())
            else {
                continue;
            };
            let mut found: Vec<PathBuf> = files.flatten().take(5000).map(|e| e.path()).collect();
            found.retain(|p| p.extension().is_some_and(|e| e == ENDING) && p.is_file());
            found.sort();
            out.extend(found.into_iter().take(100).map(|p| {
                let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                dict_of! { "path": p.to_string_lossy().into_owned(), "name": name, "place": place }
            }));
        }
        dicts(out)
    }

    /// Takes in a file somebody has made. Returns `{kind, id, error, exists}`. `exists` means that there is a mod with this id already;
    /// call it again with `replace` to put the new one in its place.
    #[func]
    fn import(path: GString, replace: bool) -> VarDictionary {
        let most = limits::PACK as u64 + 64 * 1024;
        let mut bytes = Vec::new();
        let read = fs::File::open(path.to_string()).and_then(|f| f.take(most + 1).read_to_end(&mut bytes));
        let made = match read {
            Err(e) => Err(vec![Problem::plain(say!(
                "The file could not be read: {why}.",
                why = e.to_string()
            ))]),
            Ok(_) => library().import(&bytes, replace),
        };
        match made {
            Ok((kind, id)) => dict_of! { "kind": kind.id(), "id": id, "error": "", "exists": false },
            Err(p) => {
                let exists = p.iter().any(|p| p.what == already());
                dict_of! { "kind": "", "id": "", "error": GString::from(&words(&p)), "exists": exists }
            }
        }
    }

    // -- scenarios --

    /// A scenario as a dictionary with the same fields as its file. Without an id it is a new one. One of a mod is `mod_id/its_id`.
    #[func]
    fn scenario(id: GString) -> VarDictionary {
        let table = match id.to_string().as_str() {
            "" => Ok(scenario::blank(
                &hm_words::told(&say!("New scenario")),
                godot::global::randi() as u32 % 1_000_000,
            )),
            id => match id.split_once('/') {
                Some((m, i)) => library().a_mod(m).map(|a| {
                    let mut t = a.scenario(i).table;
                    // Whose buildings it may count without saying so.
                    t.insert("home".into(), toml::Value::String(m.into()));
                    t
                }),
                None => library().scenario(id).map(|s| s.table),
            },
        };
        table.map(|t| form::to_dict(&t)).unwrap_or_default()
    }

    /// Everything that is wrong with it: `[{file, field, text}]`.
    #[func]
    fn check_scenario(form: VarDictionary) -> Array<VarDictionary> {
        let made = source(&form).and_then(|s| library().gather(Vec::new(), Some(s), None));
        dicts(made.err().unwrap_or_default().iter().map(problem))
    }

    /// Saves it under this id, or a new one if that is "". One that cannot be played yet can be saved all the same. Returns `{id, error}`.
    #[func]
    fn save_scenario(id: GString, form: VarDictionary) -> VarDictionary {
        let lib = library();
        let id = id.to_string();
        done(source(&form).and_then(|s| {
            let name = s.card()?.name;
            let id = if id.is_empty() {
                lib.free_id(Kind::Scenario, &name)
            } else {
                id
            };
            lib.save_scenario(&id, &s).map(|()| id)
        }))
    }

    /// Lays a scenario on the desk, to try it out with `start_solo("", {draft: true, draft_scenario: true})`.
    #[func]
    fn lay_out_scenario(form: VarDictionary) -> GString {
        let s = source(&form);
        outcome(s.map(|s| desk().borrow_mut().scenario = Some(s)))
    }

    /// What these mods add that a scenario can name: `[{sort, id, name}]`, where `sort` is "building", "unit", "story" or "mood".
    #[func]
    fn things_of(mods: VarArray) -> Array<VarDictionary> {
        let mut out = Vec::new();
        for id in texts(Some(mods.to_variant())) {
            let Ok(m) = library().a_mod(&id) else { continue };
            out.extend(
                (m.things().into_iter())
                    .map(|(sort, i, name)| dict_of! { "sort": sort, "id": format!("{id}.{i}"), "name": name }),
            );
        }
        dicts(out)
    }

    // -- the map on the desk --

    /// Lays out a new map: `{w, h}` for grassland in the sea, with `seed` and `kind` for a world like those the game makes.
    #[func]
    fn new_map(opts: VarDictionary) {
        let num = |key: &str, or: i64| opts.get(key).and_then(|v| v.try_to_relaxed::<i64>().ok()).unwrap_or(or);
        let (w, h) = (side(num("w", 160)), side(num("h", 160)));
        let kind = text(&opts, "kind").and_then(|k| MapKind::from_id(&k));
        let mut m = match kind {
            Some(k) => Editor::random(num("seed", 1) as u64, w, h, k),
            None => Editor::blank(w, h),
        };
        m.name = clean(
            &GString::from(&text(&opts, "name").unwrap_or_else(|| told(&say!("New map")))),
            limits::NAME,
        );
        m.author = clean(&GString::from(&text(&opts, "author").unwrap_or_default()), limits::NAME);
        let desk = desk();
        desk.borrow_mut().lay_out(m, None);
        desk.borrow_mut().set(Editor::is_new);
    }

    /// Makes the map on the desk anew by chance, which can be undone.
    #[func]
    fn scramble(seed: i64, kind: GString) {
        let kind = MapKind::from_id(&kind.to_string()).unwrap_or(MapKind::ALL[0]);
        desk().borrow_mut().edit(&mut mirror().borrow_mut(), |e| {
            let (w, h) = (e.map().w, e.map().h);
            e.replace(Editor::random(seed as u64, w, h, kind));
        });
    }

    /// Lays out a map from the library. Returns "" or what is wrong.
    #[func]
    fn open_map(id: GString) -> GString {
        let (lib, id) = (library(), id.to_string());
        outcome(lib.map(&id).map(|m| {
            // Those that came with the game are only a model.
            let own = lib.has(Kind::Map, &id).then_some(id);
            desk().borrow_mut().lay_out(m, own);
        }))
    }

    /// Whether there is a map on the desk.
    #[func]
    fn has_map() -> bool {
        desk().borrow().editor.is_some()
    }

    /// Shows the map on the desk in the world view. Call it whenever the view is new.
    #[func]
    fn show_map() {
        desk().borrow_mut().show(&mut mirror().borrow_mut());
    }

    /// Puts the map away. Whatever was not saved is lost.
    #[func]
    fn close_map() {
        *desk().borrow_mut() = desk::Desk::default();
        mirror().borrow_mut().clear();
    }

    /// Saves the map on the desk. Returns `{id, error}`.
    #[func]
    fn save_map() -> VarDictionary {
        let desk = desk();
        let mut d = desk.borrow_mut();
        let lib = library();
        let d = &mut *d;
        let Some(e) = &mut d.editor else {
            return VarDictionary::new();
        };
        // A stroke in progress is part of what is saved, so it ends here.
        e.release();
        let id = d.id.clone().unwrap_or_else(|| lib.free_id(Kind::Map, &e.map().name));
        let made = lib.save_map(&id, e.map());
        if made.is_ok() {
            e.has_saved();
            d.id = Some(id.clone());
            d.revision += 1;
        }
        done(made.map(|()| id))
    }

    /// The map on the desk as its file would say it, for a copy in case the program dies.
    #[func]
    fn map_text() -> GString {
        let text = desk().borrow().editor.as_ref().map(|e| e.map().write());
        GString::from(&text.unwrap_or_default())
    }

    /// Lays out what `map_text` once returned, as a map with changes that are not saved. `id` is where it was saved before, or "".
    /// Returns "" or what is wrong.
    #[func]
    fn lay_out_text(text: GString, id: GString) -> GString {
        let id = Some(id.to_string()).filter(|i| !i.is_empty());
        outcome(MapFile::read("", text.to_string().as_bytes()).map(|m| {
            let desk = desk();
            desk.borrow_mut().lay_out(m, id);
            desk.borrow_mut().set(Editor::is_new);
        }))
    }

    #[func]
    fn describe_map(name: GString, author: GString, about: GString) {
        let desk = desk();
        let mut d = desk.borrow_mut();
        d.revision += 1;
        if let Some(e) = &mut d.editor {
            let name = Some(clean(&name, limits::NAME))
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| told(&say!("New map")));
            e.describe(name, clean(&author, limits::NAME), clean(&about, limits::TEXT));
        }
    }

    /// Goes up whenever anything on the desk changes.
    #[func]
    fn revision() -> i64 {
        desk().borrow().revision
    }

    /// `{id, name, author, about, w, h, saved, can_undo, can_redo, starts, sites, herds, size, round, symmetry}`
    #[func]
    fn map_state() -> VarDictionary {
        let desk = desk();
        let d = desk.borrow();
        let Some(e) = &d.editor else {
            return VarDictionary::new();
        };
        let m = e.map();
        let symmetry = Symmetry::ALL.iter().position(|s| *s == e.symmetry).unwrap_or(0);
        dict_of! {
            "id": or_null(d.id.as_deref()), "name": m.name, "author": m.author, "about": m.about, "w": m.w, "h": m.h,
            "saved": e.is_saved(), "can_undo": e.can_undo(), "can_redo": e.can_redo(),
            "starts": m.starts.len() as i64, "sites": m.sites.len() as i64, "herds": m.herds.len() as i64,
            "size": e.size, "round": e.round, "symmetry": SYMMETRIES[symmetry],
        }
    }

    /// The starting places of the map on the desk, in tiles.
    #[func]
    fn starts() -> Array<Vector2i> {
        let desk = desk();
        let d = desk.borrow();
        d.editor
            .iter()
            .flat_map(|e| &e.map().starts)
            .map(|p| crate::dict::tile(*p))
            .collect()
    }

    /// Everything there is to say about the map on the desk: `[{fatal, text, at}]`. `at` is (-1, -1) if it is about no place.
    #[func]
    fn check_map() -> Array<VarDictionary> {
        let desk = desk();
        let d = desk.borrow();
        dicts(
            d.editor
                .iter()
                .flat_map(|e| check(e.map()))
                .collect::<Vec<_>>()
                .iter()
                .map(finding),
        )
    }

    /// Takes up a tool: `{tool, what, fresh, density}`. `tool` is one of "ground", "fill", "growth", "raise", "lower", "river", "start",
    /// "site", "herd" and "clear".
    #[func]
    fn take_tool(spec: VarDictionary) {
        match tool(&spec) {
            Some(t) => desk().borrow_mut().tool = t,
            None => godot_error!("take_tool: there is no such tool: {spec}"),
        }
    }

    #[func]
    fn set_brush(size: i64, round: bool) {
        desk()
            .borrow_mut()
            .set(|e| (e.size, e.round) = (size.clamp(1, hm_mods::edit::BRUSH.into()) as i32, round));
    }

    /// One of "none", "left_right", "top_bottom", "both", "turned" and "quarters". The last is only for square maps.
    #[func]
    fn set_symmetry(id: GString) {
        match SYMMETRIES.iter().position(|s| id == *s) {
            Some(i) => desk().borrow_mut().set(|e| e.symmetry = Symmetry::ALL[i]),
            None => godot_error!("set_symmetry: there is no \"{id}\""),
        }
    }

    /// Makes the whole map as symmetrical as the brush is.
    #[func]
    fn mirror_map() {
        desk().borrow_mut().edit(&mut mirror().borrow_mut(), Editor::mirror);
    }

    #[func]
    fn undo() -> bool {
        desk()
            .borrow_mut()
            .edit(&mut mirror().borrow_mut(), Editor::undo)
            .unwrap_or(false)
    }

    #[func]
    fn redo() -> bool {
        desk()
            .borrow_mut()
            .edit(&mut mirror().borrow_mut(), Editor::redo)
            .unwrap_or(false)
    }

    /// What is on a tile: `{terrain, feature, fresh, start, site, herd, heads}`. `start` counts from 1 and is 0 if there is none.
    #[func]
    fn look_at(tile: Vector2i) -> VarDictionary {
        let desk = desk();
        let d = desk.borrow();
        let Some((m, p)) = d
            .editor
            .as_ref()
            .and_then(|e| Some((e.map(), e.map().has(tile.x, tile.y)?)))
        else {
            return VarDictionary::new();
        };
        let i = m.idx(p);
        let herd = m.herds.iter().find(|h| h.at == p);
        dict_of! {
            "terrain": m.terrain[i].id(), "feature": m.feature[i].id(), "fresh": m.fresh[i],
            "start": m.starts.iter().position(|s| *s == p).map_or(0, |i| i as i64 + 1),
            "site": or_null(m.sites.iter().find(|s| s.1 == p).map(|s| s.0.id())),
            "herd": or_null(herd.map(|h| h.kind.id())), "heads": herd.map_or(0, |h| i64::from(h.heads)),
        }
    }
}

fn copy_name(name: &str) -> String {
    let short: String = name.chars().take(limits::NAME - 5).collect();
    told(&say!("{name} copy", name = short.trim_end()))
}

/// Without anything that cannot be written, and not too long.
fn clean(s: &GString, most: usize) -> String {
    hm_mods::read::clean(&s.to_string(), most)
}

/// Where a file for others goes: under its own name, unless something else is there already.
fn free_place(dir: &Path, id: &str, bytes: &[u8]) -> PathBuf {
    let named = |n: u32| match n {
        1 => dir.join(format!("{id}.{ENDING}")),
        n => dir.join(format!("{id}_{n}.{ENDING}")),
    };
    // One that is the same is as good as new.
    let fits = |p: &PathBuf| fs::symlink_metadata(p).is_err() || fs::read(p).is_ok_and(|old| old == bytes);
    (1..10_000).map(named).find(fits).unwrap_or_else(|| named(1))
}

fn done(made: Result<String, Problems>) -> VarDictionary {
    match made {
        Ok(id) => dict_of! { "id": id, "error": "" },
        Err(p) => dict_of! { "id": "", "error": GString::from(&words(&p)) },
    }
}

fn source(form: &VarDictionary) -> Result<Source, Problems> {
    let table = form::to_table(form).map_err(|what| vec![Problem::plain(what)])?;
    // Once around, so that it is checked just like one from a stranger.
    Source::read("", table.to_string().as_bytes()).map_err(|p| vec![p])
}
