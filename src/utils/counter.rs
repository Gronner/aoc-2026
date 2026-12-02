use std::{collections::HashMap, hash::Hash};

use itertools::Itertools;

#[derive(Debug, Clone)]
pub struct Counter<K> {
    map: HashMap<K, usize>,
}

impl<K> Default for Counter<K> {
    fn default() -> Self {
        Self {
            map: Default::default(),
        }
    }
}

impl<K> Counter<K> {
    pub fn total(&self) -> usize {
        self.map.values().sum()
    }

    pub fn max(&self) -> Option<(&K, &usize)> {
        self.map.iter().max_by(|(_, a), (_, b)| a.cmp(b))
    }

    pub fn max_n(&self, amount: usize) -> impl Iterator<Item = (&K, &usize)> {
        self.map
            .iter()
            .sorted_by(|(_, a), (_, b)| a.cmp(b))
            .rev()
            .take(amount)
    }

    pub fn min(&self) -> Option<(&K, &usize)> {
        self.map.iter().min_by(|(_, a), (_, b)| a.cmp(b))
    }

    pub fn min_n(&self, amount: usize) -> impl Iterator<Item = (&K, &usize)> {
        self.map
            .iter()
            .sorted_by(|(_, a), (_, b)| a.cmp(b))
            .take(amount)
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.map.keys()
    }

    pub fn counts(&self) -> impl Iterator<Item = &usize> {
        self.map.values()
    }
}

impl<K> Counter<K>
where
    K: Eq + Hash,
{
    pub fn update<I>(&mut self, iterable: I)
    where
        I: IntoIterator<Item = K>,
    {
        for item in iterable {
            self.map
                .entry(item)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
    }
}

impl<K> FromIterator<K> for Counter<K>
where
    K: Eq + Hash,
{
    fn from_iter<T: IntoIterator<Item = K>>(iter: T) -> Self {
        let mut counter = Counter::default();
        counter.update(iter);
        counter
    }
}

impl<K> IntoIterator for Counter<K> {
    type Item = (K, usize);

    type IntoIter = std::collections::hash_map::IntoIter<K, usize>;

    fn into_iter(self) -> Self::IntoIter {
        self.map.into_iter()
    }
}
