/// The name of a kind as a message, see `hm_words`. The context tells translators what kind of thing it is.
macro_rules! words {
    ($context:literal) => {
        pub const CONTEXT: &'static str = $context;
        /// Its name, for players to read.
        pub fn word(self) -> String {
            hm_words::known_in(Self::CONTEXT, self.name(), &[])
        }
    };
}

/// What a kind is called within a sentence, for those that are mentioned in one: "granary", but "the Grey Stag". Only these have
/// `inside()`, and whoever has it is among the texts for translators: the compiler warns if [`crate::texts::all`] leaves one out.
macro_rules! insides {
    ($($name:ident $context:literal $note:literal $english:path;)+) => {$(
        impl $name {
            const CONTEXT_INSIDE: &'static str = concat!($context, ", in a sentence");
            /// Its name within a sentence, for players to read.
            pub fn inside(self) -> String {
                hm_words::known_in(Self::CONTEXT_INSIDE, &$english(self), &[])
            }
            fn put_insides(p: &mut Pen) {
                assert_eq!(Self::CONTEXT_INSIDE, format!("{}, in a sentence", Self::CONTEXT));
                for k in Self::ALL {
                    p.put(Some(Self::CONTEXT_INSIDE), &$english(*k), $note);
                }
            }
        }
    )+};
}

/// Declares a field-less enum with a stable `snake_case` id, display name and `ALL` list.
macro_rules! kinds {
    ($(#[$m:meta])* $name:ident in $context:literal { $($(#[$vm:meta])* $var:ident = $id:literal, $disp:literal;)+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        #[repr(u8)]
        pub enum $name { $($(#[$vm])* $var),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),+];
            pub const COUNT: usize = Self::ALL.len();

            /// Stable identifier, also used to name art and audio.
            pub const fn id(self) -> &'static str { match self { $($name::$var => $id),+ } }
            /// In English. What players read is [`Self::word`].
            pub const fn name(self) -> &'static str { match self { $($name::$var => $disp),+ } }
            words!($context);
            pub const fn index(self) -> usize { self as usize }
            pub fn from_id(id: &str) -> Option<Self> { Self::ALL.iter().copied().find(|k| k.id() == id) }
            pub fn from_index(i: usize) -> Option<Self> { Self::ALL.get(i).copied() }
        }
    };
}

/// The same with room at the end for what mods add, see [`crate::book`]. `ALL` is what the game itself has. `SPARE` are places without
/// a meaning until a book gives them one. `COUNT` is both together, for arrays indexed by kind. `name()` and `def()` look into the
/// open book, so they are written out beside each table.
macro_rules! kinds_with_room {
    ($(#[$m:meta])* $name:ident in $context:literal { $($(#[$vm:meta])* $var:ident = $id:literal, $disp:literal;)+ }
     + spare { $($spare:ident = $spare_id:literal;)+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        #[repr(u8)]
        pub enum $name { $($(#[$vm])* $var,)+ $($spare),+ }

        impl $name {
            /// What the game itself has, without anything a mod may have added.
            pub const ALL: &'static [$name] = &[$($name::$var),+];
            /// Places for what mods add. Most of the time they mean nothing.
            pub const SPARE: &'static [$name] = &[$($name::$spare),+];
            /// Both together: the size of an array indexed by kind.
            pub const COUNT: usize = Self::ALL.len() + Self::SPARE.len();

            /// Stable identifier, also used to name art and audio.
            pub const fn id(self) -> &'static str {
                match self { $($name::$var => $id,)+ $($name::$spare => $spare_id),+ }
            }
            words!($context);
            /// The name in the game as it comes, whatever a mod calls it.
            pub const fn usual_name(self) -> &'static str { match self { $($name::$var => $disp,)+ _ => "Something Added" } }
            pub const fn index(self) -> usize { self as usize }
            /// Whether this place is one for mods.
            pub const fn is_spare(self) -> bool { self as usize >= Self::ALL.len() }
            /// Which of the spare places it is.
            pub const fn spare_index(self) -> Option<usize> { (self as usize).checked_sub(Self::ALL.len()) }
            /// Everything there could be, spare places included.
            pub fn every() -> impl DoubleEndedIterator<Item = Self> + Clone { Self::ALL.iter().chain(Self::SPARE).copied() }
            pub fn from_id(id: &str) -> Option<Self> { Self::every().find(|k| k.id() == id) }
            pub fn from_index(i: usize) -> Option<Self> {
                Self::ALL.get(i).or_else(|| Self::SPARE.get(i.checked_sub(Self::ALL.len())?)).copied()
            }
        }
    };
}
