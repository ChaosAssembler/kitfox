// Writing code against "anything that provides these services" instead
// of a concrete host struct - the same trick as `dyn Any` DI containers
// give you in other languages, but checked entirely at compile time.
//
// This is what makes library code reusable and testable: a function
// that only requires `impl AppHost` works unchanged against the real
// production host, a test host, or a host from a completely different
// application that happens to provide the same services.

use std::rc::Rc;

use kitfox::{GetService, HostDefault, NewWithHost, host};

trait Logger {
    fn log(&self, msg: &str);
}
trait Clock {
    fn now(&self) -> u64;
}

// `#[host(...)]` turns an empty trait into a bundle of `GetService`
// supertrait bounds - one per listed service. Any host that provides
// `Logger` and `Clock` automatically satisfies those bounds.
#[host(Logger, Clock)]
trait AppHost {}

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
        42
    }
}

#[derive(GetService, HostDefault)]
struct ProdHost {
    #[services(Logger)]
    logger: Rc<ConsoleLogger>,
    #[services(Clock)]
    clock: Rc<FixedClock>,
}
// The bounds are already satisfied by the fields above; this impl is
// just the explicit opt-in Rust requires.
impl AppHost for ProdHost {}

// A silent logger, useful for tests that don't want console noise, and
// a clock that always reports the same instant so assertions are
// deterministic.
#[derive(NewWithHost, GetService)]
#[services(Logger)]
struct SilentLogger;
impl Logger for SilentLogger {
    fn log(&self, _msg: &str) {}
}

#[derive(GetService, HostDefault)]
struct TestHost {
    #[services(Logger)]
    logger: Rc<SilentLogger>,
    #[services(Clock)]
    clock: Rc<FixedClock>,
}
impl AppHost for TestHost {}

// Written once, against the abstraction - works with either host above,
// or any future one that provides `Logger` + `Clock`.
fn report(host: &impl AppHost) -> String {
    let logger: &dyn Logger = host.get_service();
    let clock: &dyn Clock = host.get_service();
    logger.log("generating report");
    format!("report generated at {}", clock.now())
}

fn main() {
    println!("{}", report(&ProdHost::default()));
    println!("{}", report(&TestHost::default()));
}
