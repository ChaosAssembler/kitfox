// `#[service]` marks a trait as injectable in its own right - not just
// through a concrete struct that implements it.
//
// Every other example wires a *concrete* type (`ConsoleLogger`) into the
// host and lets `#[services(Trait)]` expose it as `dyn Trait`. But
// sometimes you already have a type-erased `Rc<dyn Trait>` - handed to
// you by a plugin loader, built up elsewhere, chosen at runtime - and
// want to store *that* directly as a host field. `#[service]` is what
// makes a bare `dyn Trait` value able to hand itself back out as a
// service.

use std::rc::Rc;

use kitfox::{GetService, service};

#[service]
trait Logger {
    fn log(&self, msg: &str);
}

struct ConsoleLogger;
impl Logger for ConsoleLogger {
    fn log(&self, msg: &str) {
        println!("[log] {msg}");
    }
}

// Something outside kitfox's derive machinery decides which logger to
// use - here, simulated by a plain function - and hands back an
// already-erased trait object.
fn choose_logger_implementation() -> Rc<dyn Logger> {
    Rc::new(ConsoleLogger)
}

#[derive(GetService)]
struct AppHost {
    // The field type is `Rc<dyn Logger>` itself, not `Rc<ConsoleLogger>`.
    // Without `#[service]` on `Logger`, there would be no impl for
    // `dyn Logger` to delegate this field to - `#[service]` supplies it.
    #[services(Logger)]
    logger: Rc<dyn Logger>,
}

fn main() {
    let host = AppHost {
        logger: choose_logger_implementation(),
    };

    // Note: fetched as `Rc<dyn Logger>`, not `&dyn Logger` - a `dyn
    // Trait` is implicitly `dyn Trait + 'static`, so a borrow (`&dyn
    // Trait`) from a stack-local host can't be handed out; cloning the
    // `Rc` has no such restriction.
    let logger: Rc<dyn Logger> = host.get_service();
    logger.log("built from an already-erased trait object");
}
