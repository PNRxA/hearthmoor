use serde::{Deserialize, Serialize};

pub(crate) trait Keyed {
    fn key(&self) -> u32;
}

/// Entities ordered by ascending id. Iteration order is therefore the same on every machine and after every load.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Table<T>(Vec<T>);

impl<T> Default for Table<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Keyed> Table<T> {
    /// Ids only ever grow, so new entries belong at the end.
    pub fn push(&mut self, v: T) {
        debug_assert!(self.0.last().is_none_or(|l| l.key() < v.key()));
        self.0.push(v);
    }
    /// Puts back an entry that was taken out before, at its old place.
    pub fn restore(&mut self, v: T) {
        let i = self.0.partition_point(|o| o.key() < v.key());
        self.0.insert(i, v);
    }
    pub fn index(&self, id: u32) -> Option<usize> {
        self.0.binary_search_by_key(&id, T::key).ok()
    }
    pub fn get(&self, id: u32) -> Option<&T> {
        self.index(id).map(|i| &self.0[i])
    }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut T> {
        self.index(id).map(|i| &mut self.0[i])
    }
    pub fn remove(&mut self, id: u32) -> Option<T> {
        self.index(id).map(|i| self.0.remove(i))
    }
    pub fn is_sorted(&self) -> bool {
        self.0.windows(2).all(|w| w[0].key() < w[1].key())
    }
}

impl<T> std::ops::Deref for Table<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}
impl<T> std::ops::DerefMut for Table<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}
