use std::{
    collections::{BTreeSet, HashSet},
    hash::{BuildHasher, Hash},
};

use crate::into_map::IntoMap;

pub trait IsSameType<T> {}

impl<T> IsSameType<T> for T {}

pub trait Functor<T, U>: IsSameType<Self::Structure<T>> {
    type Structure<X>;

    #[must_use]
    /// Convert a structure to an equivalent structure with a different type.
    fn fmap<F: FnMut(T) -> U>(self, f: F) -> Self::Structure<U>;
}

impl<T, U> Functor<T, U> for Vec<T> {
    type Structure<X> = Vec<X>;

    #[inline]
    fn fmap<F: FnMut(T) -> U>(self, f: F) -> Vec<U> {
        self.into_map(f).collect()
    }
}

impl<T: Ord, U: Ord> Functor<T, U> for BTreeSet<T> {
    type Structure<X> = BTreeSet<X>;

    #[inline]
    fn fmap<F: FnMut(T) -> U>(self, f: F) -> BTreeSet<U> {
        self.into_map(f).collect()
    }
}

impl<T: Hash + Eq, U: Hash + Eq, S: BuildHasher + Default> Functor<T, U> for HashSet<T, S> {
    type Structure<X> = HashSet<X, S>;

    #[inline]
    fn fmap<F: FnMut(T) -> U>(self, f: F) -> HashSet<U, S> {
        self.into_map(f).collect()
    }
}

impl<T, U> Functor<T, U> for Option<T> {
    type Structure<X> = Option<X>;

    #[inline]
    fn fmap<F: FnMut(T) -> U>(self, f: F) -> Option<U> {
        self.map(f)
    }
}

impl<T, U, const N: usize> Functor<T, U> for [T; N] {
    type Structure<X> = [X; N];

    #[inline]
    fn fmap<F: FnMut(T) -> U>(self, f: F) -> [U; N] {
        self.map(f)
    }
}

#[cfg(test)]
#[path = "fmap_test.rs"]
mod test;
