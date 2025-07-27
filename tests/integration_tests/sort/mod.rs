use std::cmp;

mod derived_impl;
mod manual_impl;

trait Comparer {
    fn compare(&self, this: usize, other: usize) -> cmp::Ordering;
}
trait Sorter {
    fn sort(&self, list: &mut [usize]);
}
