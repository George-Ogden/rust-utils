use crate::into_map::IntoMap;

pub trait IsSameType<T> {}

impl<T> IsSameType<T> for T {}

pub trait Functor: IsSameType<Self::Structure<Self::Item>> {
    type Item;
    type Structure<X>;

    #[must_use]
    fn fmap<U, F: FnMut(Self::Item) -> U>(self, f: F) -> Self::Structure<U>;
}

impl<T> Functor for Vec<T> {
    type Item = T;
    type Structure<X> = Vec<X>;

    #[inline]
    fn fmap<U, F: FnMut(T) -> U>(self, f: F) -> Self::Structure<U> {
        self.into_map(f).collect()
    }
}

impl<T> Functor for Option<T> {
    type Item = T;
    type Structure<X> = Option<X>;

    #[inline]
    fn fmap<U, F: FnMut(T) -> U>(self, f: F) -> Self::Structure<U> {
        self.map(f)
    }
}

impl<T, const N: usize> Functor for [T; N] {
    type Item = T;
    type Structure<X> = [X; N];

    #[inline]
    fn fmap<U, F: FnMut(T) -> U>(self, f: F) -> Self::Structure<U> {
        self.map(f)
    }
}

#[cfg(test)]
#[path = "fmap_test.rs"]
mod test;
