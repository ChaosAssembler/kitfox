// Minimal end-to-end example: two services, wired together automatically.
//
// `Greeter` depends on `Logger`. Neither knows how the other is
// constructed - the host figures out the order and passes each service
// what it needs.

use std::rc::Rc;

use kitfox::{GetService, HostDefault, NewWithHost};

trait Logger {
    fn log(&self, msg: &str);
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
#[services(Greeter)]
struct AppGreeter {
    logger: Rc<dyn Logger>,
}
impl Greeter for AppGreeter {
    fn greet(&self) -> String {
        self.logger.log("generating greeting");
        "Hello, kitfox!".into()
    }
}

// The host owns every service and wires them together. Field order
// doesn't matter for correctness - `HostDefault` resolves dependencies
// lazily, not top-to-bottom.
#[derive(GetService, HostDefault)]
struct AppHost {
    #[services(Logger)]
    logger: Rc<ConsoleLogger>,
    #[services(Greeter)]
    greeter: AppGreeter,
}

fn main() {
    let host = AppHost::default();

    let greeter: &dyn Greeter = host.get_service();
    println!("{}", greeter.greet());
}
