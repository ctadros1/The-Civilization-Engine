//! What lists and maps hold in memory, for a bench's account of it by structure (live-scale slice
//! L01). Worked out from the room they have taken, so a list grown and emptied still counts, and
//! what lies behind a pointer inside an item is not counted. Read by nothing that lives the world.

use std::collections::{BTreeMap, HashMap};
use std::mem::size_of;

/// Bytes a list has taken for its items.
pub fn list<T>(v: &Vec<T>) -> usize {
    v.capacity() * size_of::<T>()
}

/// Bytes a list of lists has taken, the inner lists included.
pub fn lists<T>(v: &Vec<Vec<T>>) -> usize {
    list(v) + v.iter().map(list).sum::<usize>()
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
