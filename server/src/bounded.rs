//! A map that forgets its oldest keys.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

pub struct Bounded<K, V> {
    entries: HashMap<K, V>,
    order: VecDeque<K>,
    limit: usize,
}

impl<K: Hash + Eq + Clone, V> Bounded<K, V> {
    pub fn new(limit: usize) -> Bounded<K, V> {
        Bounded { entries: HashMap::new(), order: VecDeque::new(), limit }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.get(key)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.entries.get_mut(key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries.iter()
    }

    /// Forgets the keys that `keep` refuses; returns how many.
    pub fn retain(&mut self, keep: impl Fn(&K) -> bool) -> usize {
        let before = self.entries.len();
        self.entries.retain(|key, _| keep(key));
        self.order.retain(|key| keep(key));
        before - self.entries.len()
    }

    /// Replacing a value keeps the age of its key.
    pub fn insert(&mut self, key: K, value: V) {
        if self.entries.insert(key.clone(), value).is_none() {
            self.order.push_back(key);
            if self.order.len() > self.limit {
                self.order.pop_front().and_then(|oldest| self.entries.remove(&oldest));
            }
        }
    }

    pub fn entry(&mut self, key: K) -> &mut V
    where
        V: Default,
    {
        if !self.entries.contains_key(&key) {
            self.insert(key.clone(), V::default());
        }
        self.entries.get_mut(&key).expect("just inserted")
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_key_goes_first() {
        let mut map = Bounded::new(2);
        map.insert(1, "a");
        map.insert(2, "b");
        map.insert(1, "c");
        map.insert(3, "d");
        assert_eq!((map.get(&1), map.get(&2), map.get(&3)), (None, Some(&"b"), Some(&"d")));
        *map.entry(4) = "e";
        assert_eq!((map.get(&2), map.get(&4)), (None, Some(&"e")));
        assert_eq!((map.retain(|key| *key != 3), map.len()), (1, 1));
        map.insert(5, "f");
        map.insert(6, "g");
        assert_eq!((map.get(&4), map.get(&5)), (None, Some(&"f")), "a forgotten key leaves no place behind");
    }
}
