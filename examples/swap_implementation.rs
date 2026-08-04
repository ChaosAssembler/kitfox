// A classic DI win: swap which implementation backs a trait without
// touching any of the code that consumes it.
//
// `Sorter` only ever talks to `dyn Comparer`. Switching the whole
// application from ascending to descending order is a one-line change
// in `AppHost` - `Sorter`'s code, and everything that calls it, is
// untouched.

use std::{cmp::Ordering, rc::Rc};

use kitfox::{GetService, HostDefault, NewWithHost};

trait Comparer {
    fn compare(&self, a: usize, b: usize) -> Ordering;
}
trait Sorter {
    fn sort(&self, values: &mut [usize]);
}

#[derive(NewWithHost, GetService)]
#[services(Comparer)]
struct Ascending;
impl Comparer for Ascending {
    fn compare(&self, a: usize, b: usize) -> Ordering {
        a.cmp(&b)
    }
}

#[derive(NewWithHost, GetService)]
#[services(Comparer)]
struct Descending;
impl Comparer for Descending {
    fn compare(&self, a: usize, b: usize) -> Ordering {
        b.cmp(&a)
    }
}

// `StdSorter` depends on "whatever the host says `Comparer` is" - it
// never names `Ascending` or `Descending` directly.
#[derive(NewWithHost, GetService)]
#[services(Sorter)]
struct StdSorter {
    comparer: Rc<dyn Comparer>,
}
impl Sorter for StdSorter {
    fn sort(&self, values: &mut [usize]) {
        values.sort_by(|&a, &b| self.comparer.compare(a, b));
    }
}

#[derive(GetService, HostDefault)]
struct AppHost {
    // Change this one line to `Rc<Ascending>` and every consumer of
    // `dyn Comparer` - including `StdSorter` - sorts the other way,
    // with no other edits anywhere.
    #[services(Comparer)]
    comparer: Rc<Descending>,
    #[services(Sorter)]
    sorter: StdSorter,
}

fn main() {
    let host = AppHost::default();
    let sorter: &dyn Sorter = host.get_service();

    let mut values = vec![5, 3, 1, 4, 2];
    sorter.sort(&mut values);

    // For comparison: the `Ascending` implementation swapped out of
    // `AppHost` above still works the same way, standalone.
    let mut ascending = values.clone();
    ascending.sort_by(|&a, &b| Ascending.compare(a, b));
    println!("ascending would give: {ascending:?}");

    assert_eq!(values, vec![5, 4, 3, 2, 1]);
    println!("sorted: {values:?}");
}
