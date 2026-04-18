use std::{cmp, rc::Rc};

use kitfox::{GetService, NewWithHost, RcGetService};

use super::{Comparer, Sorter};

#[derive(Default)]
struct AscendingComparer;
impl<'h, Host> NewWithHost<'h, Host> for AscendingComparer {
    fn new_with_host(_host: &'h Host) -> Self {
        Self
    }
}
impl Comparer for AscendingComparer {
    fn compare(&self, this: usize, other: usize) -> cmp::Ordering {
        this.cmp(&other)
    }
}
impl<'s> GetService<'s, &'s dyn Comparer> for AscendingComparer {
    fn get_service(&'s self) -> &'s dyn Comparer {
        self
    }
}
impl<'s> RcGetService<'s, Rc<dyn Comparer>> for AscendingComparer {
    fn rc_get_service(self: &'s Rc<Self>) -> Rc<dyn Comparer> {
        self.clone()
    }
}

struct BubbleSorter {
    comparer: Rc<dyn Comparer>,
}
impl<'h, Host> NewWithHost<'h, Host> for BubbleSorter
where
    Host: GetService<'h, Rc<dyn Comparer>>,
{
    fn new_with_host(host: &'h Host) -> Self {
        Self {
            comparer: host.get_service(),
        }
    }
}
impl Sorter for BubbleSorter {
    fn sort(&self, list: &mut [usize]) {
        for mut i in 0..(list.len() - 1) {
            while self.comparer.compare(list[i], list[i + 1]).is_gt() {
                list.swap(i, i + 1);
                if i == 0 {
                    break;
                }
                i -= 1;
            }
        }
    }
}
impl<'s> GetService<'s, &'s dyn Sorter> for BubbleSorter {
    fn get_service(&'s self) -> &'s dyn Sorter {
        self
    }
}

struct SortHost {
    comparer: Rc<AscendingComparer>,
    sorter: BubbleSorter,
}
impl SortHost {
    fn new() -> Self {
        let comparer = NewWithHost::new_with_host(&());
        let sorter = NewWithHost::new_with_host(&comparer);
        Self { sorter, comparer }
    }
}
impl<'s> GetService<'s, &'s dyn Comparer> for SortHost {
    fn get_service(&'s self) -> &'s dyn Comparer {
        self.comparer.get_service()
    }
}
impl<'s, S> GetService<'s, S> for SortHost
where
    BubbleSorter: GetService<'s, S>,
{
    fn get_service(&'s self) -> S {
        self.sorter.get_service()
    }
}

#[test]
fn test_sort() {
    let mut list = vec![9, 3, 1, 8, 2, 7, 6, 5, 4, 0];

    let host = SortHost::new();
    let sorter: &dyn Sorter = host.get_service();

    sorter.sort(&mut list);
    assert_eq!(list, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9])
}
