// Swapping in a test double without declaring a whole host struct.
//
// `scope!` builds a one-off, anonymous container on the spot - useful
// when you only need a couple of services wired together, most
// commonly inside a unit test where a full application host would be
// overkill.

use std::rc::Rc;

use kitfox::{GetService, scope};

trait Clock {
    fn now(&self) -> u64;
}
trait Greeter {
    fn greet(&self) -> String;
}

#[derive(GetService)]
#[services(Greeter)]
struct AppGreeter {
    clock: Rc<dyn Clock>,
}
impl Greeter for AppGreeter {
    fn greet(&self) -> String {
        format!("Hello! The time is {}.", self.clock.now())
    }
}

// Anything plugged into a `scope!` needs its own `#[derive(GetService)]`,
// exactly like any field embedded in a host - that's what lets the
// scope delegate `Clock` requests to it.
#[derive(GetService)]
#[services(Clock)]
struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> u64 {
        // Stand-in for e.g. `SystemTime::now()` - the real thing would
        // be non-deterministic, which is exactly why tests replace it.
        1_700_000_000
    }
}

fn main() {
    // Production wiring: real clock.
    let scope = scope! {
        #[services(Clock)]
        (Rc::new(SystemClock)) as Rc<SystemClock>,
    };
    let clock: Rc<dyn Clock> = scope.get_service();
    println!("{}", AppGreeter { clock }.greet());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(GetService)]
    #[services(Clock)]
    struct FrozenClock(u64);
    impl Clock for FrozenClock {
        fn now(&self) -> u64 {
            self.0
        }
    }

    #[test]
    fn greet_uses_the_injected_clock() {
        // Test wiring: a frozen clock, so the assertion is
        // deterministic - no host struct, no `Default` impl, just the
        // one service this test actually needs.
        let scope = scope! {
            #[services(Clock)]
            (Rc::new(FrozenClock(0))) as Rc<FrozenClock>,
        };
        let clock: Rc<dyn Clock> = scope.get_service();

        assert_eq!(AppGreeter { clock }.greet(), "Hello! The time is 0.");
    }
}
