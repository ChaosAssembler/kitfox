// Splitting one big host into smaller, independently-testable hosts.
//
// `PlatformHost` bundles infrastructure services (logging, a clock) and
// can be built entirely on its own. `AppHost` embeds it and re-exposes
// what it provides - `Logger` and `Clock` - alongside its own services.
// This is how you avoid a single god-struct as an application grows:
// each module owns its own host, and the top-level host just composes
// them.
//
// (kitfox also has an `#[services(*)]` shorthand that re-exports *every*
// service a field provides in one line, instead of naming each one as
// below - see docs/GUIDE.md. It's skipped here because it currently
// doesn't combine with the `negative_impls` + `with_negative_coherence`
// nightly feature pair; naming each service explicitly, as below, has
// no such restriction.)

use std::rc::Rc;

use kitfox::{GetService, HostDefault, NewWithHost};

trait Logger {
    fn log(&self, msg: &str);
}
trait Clock {
    fn now(&self) -> u64;
}
trait Greeter {
    fn greet(&self) -> String;
}

#[derive(NewWithHost, GetService)]
#[services(Logger)]
struct ConsoleLogger;
impl Logger for ConsoleLogger {
    fn log(&self, msg: &str) {
        println!("[log] {msg}");
    }
}

#[derive(NewWithHost, GetService)]
#[services(Clock)]
struct FixedClock;
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        1_700_000_000
    }
}

// A fully self-contained host: it needs nothing from the outside world
// to build itself, so `PlatformHost::default()` works on its own.
#[derive(GetService, HostDefault)]
struct PlatformHost {
    #[services(Logger)]
    logger: Rc<ConsoleLogger>,
    #[services(Clock)]
    clock: Rc<FixedClock>,
}

// One manual line of glue: tell the outer host how to build a
// `PlatformHost` field. Since `PlatformHost` doesn't depend on the
// outer host at all, that's just "build it on its own".
impl<'h, Host> NewWithHost<'h, Host> for PlatformHost {
    fn new_with_host(_host: &'h Host) -> Self {
        Self::default()
    }
}

// Application-level service that only cares about `Logger` - it has no
// idea `Logger` actually comes from a nested `PlatformHost`.
#[derive(NewWithHost, GetService)]
#[services(Greeter)]
struct AppGreeter {
    logger: Rc<dyn Logger>,
}
impl Greeter for AppGreeter {
    fn greet(&self) -> String {
        self.logger.log("generating greeting");
        "Hello!".into()
    }
}

#[derive(GetService, HostDefault)]
struct AppHost {
    // Re-export what `PlatformHost` provides as if it were declared
    // directly on `AppHost` - `platform` is the single field that owns
    // the nested host, but `Logger` and `Clock` become top-level
    // services of `AppHost` too.
    #[services(Logger, Clock)]
    platform: PlatformHost,
    #[services(Greeter)]
    greeter: AppGreeter,
}

fn main() {
    let host = AppHost::default();

    let clock: &dyn Clock = host.get_service();
    let greeter: &dyn Greeter = host.get_service();

    println!("time={} greeting={}", clock.now(), greeter.greet());
}
