use std::{cmp, rc::Rc};

use kitfox::{GetService, HostDefault, NewWithHost};

use super::{Comparer, Sorter};

#[derive(NewWithHost, GetService)]
#[services(Comparer)]
struct DescendingComparer;
impl Comparer for DescendingComparer {
    fn compare(&self, this: usize, other: usize) -> cmp::Ordering {
        other.cmp(&this)
    }
}

#[derive(GetService, NewWithHost)]
#[services(Sorter)]
struct StdSorter {
    comparer: Rc<dyn Comparer>,
}
impl Sorter for StdSorter {
    fn sort(&self, list: &mut [usize]) {
        list.sort_by(|&this, &other| self.comparer.compare(this, other));
    }
}

#[derive(GetService, HostDefault)]
struct SortHost {
    #[services(Comparer)]
    comparer: Rc<DescendingComparer>,
    #[services(Sorter)]
    sorter: StdSorter,
}

#[test]
fn test_sort() {
    let mut list = vec![9, 3, 1, 8, 2, 7, 6, 5, 4, 0];

    let host = SortHost::default();
    let sorter: &dyn Sorter = host.get_service();

    sorter.sort(&mut list);
    assert_eq!(list, vec![9, 8, 7, 6, 5, 4, 3, 2, 1, 0])
}
