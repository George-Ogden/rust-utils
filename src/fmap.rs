use std::{
    collections::{BTreeSet, HashSet},
    hash::{BuildHasher, Hash},
};

use crate::into_map::IntoMap;

#[doc(hidden)]
pub trait IsSameType<T> {}

impl<T> IsSameType<T> for T {}

pub trait Functor<T, U>: IsSameType<Self::Structure<T>> {
    type Structure<X>;

    #[must_use]
    /// Convert a structure to an equivalent structure with a different type.
    fn fmap<F: FnMut(T) -> U>(self, f: F) -> Self::Structure<U>;
}

#[doc(hidden)]
pub trait GenericStructure: IsSameType<Self::GenericStructure<Self::GenericItem>> {
    type GenericItem;
    type GenericStructure<X>;
}

impl<T> GenericStructure for Vec<T> {
    type GenericItem = T;
    type GenericStructure<X> = Vec<X>;
}

impl<T: Ord> GenericStructure for BTreeSet<T> {
    type GenericItem = T;
    type GenericStructure<X> = BTreeSet<X>;
}

impl<T: Hash + Eq, S: BuildHasher> GenericStructure for HashSet<T, S> {
    type GenericItem = T;
    type GenericStructure<X> = HashSet<X, S>;
}

impl<S: GenericStructure + IntoIterator<Item = S::GenericItem>, U> Functor<S::GenericItem, U> for S
where
    S::GenericStructure<U>: FromIterator<U>,
{
    type Structure<X> = S::GenericStructure<X>;

    #[inline]
    fn fmap<F: FnMut(S::Item) -> U>(self, f: F) -> Self::Structure<U> {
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
