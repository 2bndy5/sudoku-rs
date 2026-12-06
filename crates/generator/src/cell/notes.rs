use std::fmt::Debug;

/// The candidates (AKA "notes") for an empty cell.
///
/// This is a set of values stored as a bit mask, where bit `n` represents
/// the value `n`. Thus, only values in range [`0`, `16`) can be stored,
/// which is enough for the largest supported board ([`BoardSize::X16`](crate::BoardSize::X16)).
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Notes(u16);

impl Notes {
    /// The maximum number of values that can be stored.
    pub const CAPACITY: u8 = u16::BITS as u8;

    /// Create an empty set of notes.
    pub const fn new() -> Self {
        Self(0)
    }

    /// Create a set of notes with all values in range [`0`, `max_cells`).
    pub const fn all(max_cells: u8) -> Self {
        if max_cells >= Self::CAPACITY {
            Self(u16::MAX)
        } else {
            Self((1 << max_cells) - 1)
        }
    }

    /// Create a set of notes from a bit mask, where bit `n` represents the value `n`.
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// Get the bit mask, where bit `n` represents the value `n`.
    pub const fn bits(&self) -> u16 {
        self.0
    }

    /// Does the set contain the given `value`?
    pub const fn contains(&self, value: u8) -> bool {
        value < Self::CAPACITY && self.0 & (1 << value) != 0
    }

    /// Add a `value` to the set.
    ///
    /// Returns `true` if the `value` was not already in the set.
    ///
    /// # Panics
    /// If the `value` is not less than [`Notes::CAPACITY`].
    pub fn insert(&mut self, value: u8) -> bool {
        assert!(
            value < Self::CAPACITY,
            "note {value} exceeds the capacity of Notes"
        );
        let absent = !self.contains(value);
        self.0 |= 1 << value;
        absent
    }

    /// Remove a `value` from the set.
    ///
    /// Returns `true` if the `value` was in the set.
    pub fn remove(&mut self, value: u8) -> bool {
        let present = self.contains(value);
        if present {
            self.0 &= !(1 << value);
        }
        present
    }

    /// The number of values in the set.
    pub const fn len(&self) -> usize {
        self.0.count_ones() as usize
    }

    /// Is the set empty?
    pub const fn is_empty(&self) -> bool {
        self.0 == 0
    }

    /// Iterate over the values in the set (in ascending order).
    pub fn iter(&self) -> NotesIter {
        NotesIter(self.0)
    }

    /// Only keep the values for which `f` returns `true`.
    pub fn retain(&mut self, mut f: impl FnMut(u8) -> bool) {
        for value in self.iter() {
            if !f(value) {
                self.remove(value);
            }
        }
    }
}

/// An iterator over the values in [`Notes`] (in ascending order).
#[derive(Debug, Clone)]
pub struct NotesIter(u16);

impl ExactSizeIterator for NotesIter {}

impl Iterator for NotesIter {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let value = self.0.trailing_zeros() as u8;
        self.0 &= self.0 - 1; // clear the lowest set bit
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.0.count_ones() as usize;
        (len, Some(len))
    }
}

impl IntoIterator for Notes {
    type Item = u8;
    type IntoIter = NotesIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl IntoIterator for &Notes {
    type Item = u8;
    type IntoIter = NotesIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl FromIterator<u8> for Notes {
    fn from_iter<T: IntoIterator<Item = u8>>(iter: T) -> Self {
        let mut notes = Self::new();
        for value in iter {
            notes.insert(value);
        }
        notes
    }
}

impl Debug for Notes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod test {
    use super::Notes;

    #[test]
    fn empty() {
        let notes = Notes::new();
        assert!(notes.is_empty());
        assert_eq!(notes.len(), 0);
        assert_eq!(notes.iter().next(), None);
        assert_eq!(notes, Notes::default());
    }

    #[test]
    fn all() {
        for max_cells in [4, 6, 9, 12, 16] {
            let notes = Notes::all(max_cells);
            assert_eq!(notes.len(), max_cells as usize);
            assert_eq!(
                notes.iter().collect::<Vec<_>>(),
                (0..max_cells).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn insert_remove() {
        let mut notes = Notes::new();
        assert!(notes.insert(3));
        assert!(!notes.insert(3)); // already present
        assert!(notes.insert(15));
        assert!(notes.contains(3) && notes.contains(15));
        assert!(!notes.contains(4));
        assert_eq!(notes.len(), 2);
        assert!(notes.remove(3));
        assert!(!notes.remove(3)); // already removed
        assert!(!notes.contains(3));
        assert_eq!(notes.len(), 1);
    }

    #[test]
    #[should_panic]
    fn insert_out_of_range() {
        Notes::new().insert(Notes::CAPACITY);
    }

    #[test]
    fn remove_out_of_range() {
        let mut notes = Notes::all(16);
        assert!(!notes.remove(Notes::CAPACITY));
        assert!(!notes.contains(Notes::CAPACITY));
    }

    #[test]
    fn iter_ascending() {
        let notes = Notes::from_iter([8, 0, 5, 12]);
        assert_eq!(notes.iter().collect::<Vec<_>>(), vec![0, 5, 8, 12]);
        assert_eq!(notes.into_iter().count(), 4);
    }

    #[test]
    fn retain() {
        let mut notes = Notes::all(9);
        notes.retain(|v| v % 2 == 0);
        assert_eq!(notes.iter().collect::<Vec<_>>(), vec![0, 2, 4, 6, 8]);
    }

    #[test]
    fn bits() {
        let notes = Notes::from_bits(0b1010_0001);
        assert_eq!(notes.iter().collect::<Vec<_>>(), vec![0, 5, 7]);
        assert_eq!(notes.bits(), 0b1010_0001);
    }

    #[test]
    fn debug() {
        assert_eq!(format!("{:?}", Notes::from_iter([2, 1])), "{1, 2}");
    }
}
