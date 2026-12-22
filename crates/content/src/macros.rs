/// Declares a field-less enum with a stable `snake_case` id, display name and `ALL` list.
macro_rules! kinds {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $var:ident = $id:literal, $disp:literal;)+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        #[repr(u8)]
        pub enum $name { $($(#[$vm])* $var),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),+];
            pub const COUNT: usize = Self::ALL.len();

            /// Stable identifier, also used to name art and audio.
            pub const fn id(self) -> &'static str { match self { $($name::$var => $id),+ } }
            pub const fn name(self) -> &'static str { match self { $($name::$var => $disp),+ } }
            pub const fn index(self) -> usize { self as usize }
            pub fn from_id(id: &str) -> Option<Self> { Self::ALL.iter().copied().find(|k| k.id() == id) }
            pub fn from_index(i: usize) -> Option<Self> { Self::ALL.get(i).copied() }
        }
    };
}
