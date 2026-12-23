//! What the interface says, in the language of the player: [`hm_words`] for GDScript. Scripts use it through `Say`, in
//! `game/ui/core/say.gd`.

use crate::dict::shown;
use godot::prelude::*;
use hm_words::{Catalog, Value, known, known_in, po};
use std::sync::{Mutex, PoisonError};

/// The languages that have been read, in the order in which they came.
static LANGUAGES: Mutex<Vec<Catalog>> = Mutex::new(Vec::new());
/// What the mods of this world bring for the language in use, see [`bring`].
static BROUGHT: Mutex<Vec<po::File>> = Mutex::new(Vec::new());

#[derive(GodotClass)]
#[class(no_init, base = Object)]
struct Words;

/// Whole numbers and fractions become numbers of the language, everything else is text.
fn given(with: &VarDictionary) -> Vec<(String, String)> {
    with.iter_shared()
        .map(|(k, v)| {
            let mut text = String::new();
            match v.get_type() {
                VariantType::INT => v.to::<i64>().put(&mut text),
                VariantType::FLOAT => (v.to::<f64>() as f32).put(&mut text),
                _ => text = v.to_string(),
            }
            (k.to_string(), text)
        })
        .collect()
}

fn filled(text: &str, context: &str, with: &VarDictionary) -> GString {
    let given = given(with);
    let with: Vec<(&str, &dyn Value)> = given.iter().map(|(k, v)| (k.as_str(), v as &dyn Value)).collect();
    shown(&if context.is_empty() {
        known(text, &with)
    } else {
        known_in(context, text, &with)
    })
}

fn counted(context: &str, n: i64, one: &GString, many: &GString, with: &VarDictionary) -> GString {
    let (one, many) = (one.to_string(), many.to_string());
    let mut say = if context.is_empty() {
        hm_words::Say::count(&one, &many, n)
    } else {
        hm_words::Say::count_within(context, &one, &many, n)
    };
    for (k, v) in given(with) {
        say = say.with(&k, &v);
    }
    shown(&say.done())
}

fn texts(all: &PackedStringArray) -> Vec<String> {
    all.as_slice().iter().map(ToString::to_string).collect()
}

#[godot_api]
impl Words {
    /// A text. Places that nothing is given for stay, for `Ui.keyed`.
    #[func]
    fn t(text: GString, with: VarDictionary) -> GString {
        filled(&text.to_string(), "", &with)
    }

    /// The same for a text that would be translated differently elsewhere.
    #[func]
    fn c(context: GString, text: GString, with: VarDictionary) -> GString {
        filled(&text.to_string(), &context.to_string(), &with)
    }

    /// One or many.
    #[func]
    fn n(n: i64, one: GString, many: GString, with: VarDictionary) -> GString {
        counted("", n, &one, &many, &with)
    }

    /// Both.
    #[func]
    fn cn(context: GString, n: i64, one: GString, many: GString, with: VarDictionary) -> GString {
        counted(&context.to_string(), n, &one, &many, &with)
    }

    /// Says a text that was marked elsewhere.
    #[func]
    fn known(text: GString, with: VarDictionary, context: GString) -> GString {
        filled(&text.to_string(), &context.to_string(), &with)
    }

    /// "wood, stone and clay"
    #[func]
    fn words(all: PackedStringArray) -> GString {
        shown(&hm_words::words(&texts(&all)))
    }

    /// "wood, stone, clay"
    #[func]
    fn many(all: PackedStringArray) -> GString {
        shown(&hm_words::many(&texts(&all)))
    }

    /// One sentence after another.
    #[func]
    fn sentences(all: PackedStringArray) -> GString {
        shown(&hm_words::sentences(&texts(&all)))
    }

    /// A number with this many decimals.
    #[func]
    fn num(value: f64, decimals: i64) -> GString {
        shown(&written(hm_words::num(value, decimals.clamp(0, 6) as usize)))
    }

    /// The same with its sign, plus included.
    #[func]
    fn signed(value: f64, decimals: i64) -> GString {
        shown(&written(hm_words::signed(value, decimals.clamp(0, 6) as usize)))
    }

    /// Reads a language from the text of its `.po` file. Returns what is wrong with it, or "".
    #[func]
    fn learn(file: GString) -> GString {
        let read = po::File::read(&file.to_string()).map_err(|e| e.to_string());
        match read.and_then(|f| Catalog::from_po(&f).map_err(String::from)) {
            Ok(c) => {
                let mut all = LANGUAGES.lock().unwrap_or_else(PoisonError::into_inner);
                all.retain(|l| l.code != c.code);
                all.push(c);
                GString::new()
            }
            Err(e) => GString::from(&e),
        }
    }

    /// Everything that `speak` knows, as `{code: its own name}`. English comes first.
    #[func]
    fn languages() -> VarDictionary {
        let mut out = VarDictionary::new();
        let source = Catalog::source();
        out.set(&GString::from(&source.code), &GString::from(&source.name));
        let all = LANGUAGES.lock().unwrap_or_else(PoisonError::into_inner);
        for l in all.iter() {
            out.set(&GString::from(&l.code), &GString::from(&l.name));
        }
        out
    }

    /// Speaks this language from now on, or English if it is unknown. Texts that have been shown before stay as they are.
    #[func]
    fn speak(code: GString) {
        let code = code.to_string();
        let all = LANGUAGES.lock().unwrap_or_else(PoisonError::into_inner);
        let mut c = match all.iter().find(|l| l.code == code) {
            Some(l) => l.clone(),
            None if code == hm_words::PSEUDO => Catalog::pseudo(),
            None => Catalog::source(),
        };
        for f in BROUGHT.lock().unwrap_or_else(PoisonError::into_inner).iter() {
            if f.header("Language")
                .is_some_and(|l| l.trim().replace('_', "-").eq_ignore_ascii_case(&c.code))
            {
                c.add(f);
            }
        }
        hm_words::use_catalog(c);
    }

    /// The code of the language in use.
    #[func]
    fn language() -> GString {
        GString::from(&hm_words::in_use().code)
    }

    /// Whether a native speaker has checked the language in use.
    #[func]
    fn checked() -> bool {
        hm_words::in_use().checked
    }

    /// For tests: from now on, texts that are not in this template are noted down for `strangers`.
    #[func]
    fn watch(template: GString) -> bool {
        let file = po::File::read(&template.to_string());
        file.map(|f| hm_words::watch(&f)).is_ok()
    }

    /// For tests: what was shown although no translator has ever seen it.
    #[func]
    fn strangers() -> PackedStringArray {
        hm_words::strangers().iter().map(GString::from).collect()
    }
}

fn written(n: hm_words::Num) -> String {
    let mut out = String::new();
    n.put(&mut out);
    out
}

/// Takes in what the mods of a world call their things in other languages. Returns whether that changes anything.
pub fn bring(files: Vec<po::File>) -> bool {
    let mut brought = BROUGHT.lock().unwrap_or_else(PoisonError::into_inner);
    if brought.is_empty() && files.is_empty() {
        return false;
    }
    *brought = files;
    drop(brought);
    Words::speak(Words::language());
    true
}
