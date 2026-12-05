#![expect(clippy::needless_pass_by_value)]
use std::convert;
use std::fmt::Debug;

use super::*;
use pretty_assertions::assert_eq;
use test_case::test_case;

#[test_case(Vec::<usize>::new(), Vec::new(), |x| x + 1)]
#[test_case(vec![()], vec![()], convert::identity)]
#[test_case(vec![1, 2, 3], vec![1.0, 2.0, 3.0], Into::into)]
#[test_case(None::<u32>, None, |x| x - 1)]
#[test_case(Some(1), Some(0), |x| x - 1)]
#[test_case([], [], |x: i32| x * 2)]
#[test_case([Some(3), None], [Some(4), None], |x| x.fmap(|x| x + 1))]
#[test_case([None, None, Some(3)], [(); 3], |_| ())]
#[test_case(BTreeSet::from_iter([1, 2, 3]), BTreeSet::from_iter([2, 4, 6]), |x| x * 2)]
#[test_case(BTreeSet::from_iter([1, 2, 3]), BTreeSet::from_iter([0, 1]), |x| x / 2)]
#[test_case(HashSet::<_>::from_iter([1, 2, 3]), HashSet::from_iter([2, 4, 6]), |x| x * 2)]
#[test_case(HashSet::<_>::from_iter([1, 2, 3]), HashSet::from_iter([0, 1]), |x| x / 2)]
#[test_case(fxhash::FxHashSet:: <_> ::from_iter([1, 2, 3]), HashSet::from_iter([0, 1]), |x| x / 2)]
fn test_fmap_pure_fn<T, U, A: Functor<T, U, Structure<U>: Debug + PartialEq>>(
    original: A,
    expected: A::Structure<U>,
    f: fn(T) -> U,
) {
    assert_eq!(original.fmap(f), expected);
}

#[test]
fn test_mutable_fmap_fn() {
    let mut c = 0;
    let v = vec![0, 10, 11];
    let f = move |x| {
        c += 1;
        x + c
    };
    assert_eq!(v.fmap(f), vec![1, 12, 14]);
}
