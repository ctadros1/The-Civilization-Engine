//! What lists and maps hold in memory, for a bench's account of it by structure (live-scale slice
//! L01). Worked out from the room they have taken, so a list grown and emptied still counts, and
//! what lies behind a pointer inside an item is not counted. Read by nothing that lives the world.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::mem::size_of;

/// Bytes a list has taken for its items.
pub fn list<T>(v: &Vec<T>) -> usize {
    v.capacity() * size_of::<T>()
}

/// Bytes a list of lists has taken, the inner lists included.
pub fn lists<T>(v: &Vec<Vec<T>>) -> usize {
    list(v) + v.iter().map(list).sum::<usize>()
}

/// Bytes a list taken from at both ends has taken for its items.
pub fn ring<T>(v: &VecDeque<T>) -> usize {
    v.capacity() * size_of::<T>()
}

/// Bytes a text of its own has taken.
pub fn text(v: &String) -> usize {
    v.capacity()
}

/// Bytes a hash map has taken for its entries and their control bytes, about.
pub fn map<K, V, S>(m: &HashMap<K, V, S>) -> usize {
    // One slot in eight stays empty, and each has a control byte.
    m.capacity() * 8 / 7 * (size_of::<(K, V)>() + 1)
}

/// Bytes a tree holds for its entries, about: nodes are two thirds full.
pub fn tree<K, V>(m: &BTreeMap<K, V>) -> usize {
    m.len() * (size_of::<K>() + size_of::<V>()) * 3 / 2
}

/// Bytes a tree of lists holds, about, the lists included.
pub fn tree_of_lists<K, T>(m: &BTreeMap<K, Vec<T>>) -> usize {
    tree(m) + m.values().map(list).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_taken_is_counted_whether_or_not_it_is_filled() {
        let mut v: Vec<u32> = Vec::with_capacity(100);
        assert_eq!(list(&v), v.capacity() * 4);
        v.push(1);
        assert_eq!(list(&v), v.capacity() * 4);
        let mut q: VecDeque<u64> = VecDeque::new();
        assert_eq!(ring(&q), 0);
        q.push_back(1);
        assert_eq!(ring(&q), q.capacity() * 8);
        assert_eq!(text(&String::new()), 0);
        assert!(text(&"a name".to_owned()) >= 6);
        let of = BTreeMap::from([(1u64, vec![0u8; 40]), (2, vec![0; 60])]);
        assert_eq!(tree_of_lists(&of), tree(&of) + 100);
    }
}
