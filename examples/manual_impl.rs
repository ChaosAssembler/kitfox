// The escape hatch: everything the derive macros generate is just
// ordinary trait impls. When a type doesn't fit the derive pattern -
// it comes from another crate, or needs custom construction logic -
// you can implement `NewWithHost`/`GetService` by hand and it plugs
// into the rest of kitfox exactly the same way a derived type would.

use std::rc::Rc;

use kitfox::{GetService, NewWithHost, RcGetService};

trait Greeter {
    fn greet(&self) -> String;
}

// Imagine this type is from a dependency you don't control, so you
// can't add `#[derive(...)]` to its definition.
struct ThirdPartyGreeter {
    name: String,
}
impl ThirdPartyGreeter {
    fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}
impl Greeter for ThirdPartyGreeter {
    fn greet(&self) -> String {
        format!("Hello, I'm {}!", self.name)
    }
}

// What `#[derive(NewWithHost)]` would have generated: build this value
// without asking the host for anything.
impl<'h, Host> NewWithHost<'h, Host> for ThirdPartyGreeter {
    fn new_with_host(_host: &'h Host) -> Self {
        Self::new("kitfox")
    }
}

// What `#[derive(GetService)] #[services(Greeter)]` would have
// generated: expose `&dyn Greeter` and `Rc<dyn Greeter>` from this type.
impl<'s> GetService<'s, &'s dyn Greeter> for ThirdPartyGreeter {
    fn get_service(&'s self) -> &'s dyn Greeter {
        self
    }
}
impl<'s> RcGetService<'s, Rc<dyn Greeter>> for ThirdPartyGreeter {
    fn rc_get_service(self: &'s Rc<Self>) -> Rc<dyn Greeter> {
        self.clone()
    }
}

// A hand-written host: what `#[derive(GetService, HostDefault)]` would
// have generated for a struct with one `#[services(Greeter)]` field.
struct AppHost {
    greeter: Rc<ThirdPartyGreeter>,
}
impl Default for AppHost {
    fn default() -> Self {
        Self {
            greeter: Rc::new(NewWithHost::new_with_host(&())),
        }
    }
}
impl<'s> GetService<'s, &'s dyn Greeter> for AppHost {
    fn get_service(&'s self) -> &'s dyn Greeter {
        self.greeter.get_service()
    }
}

fn main() {
    let host = AppHost::default();
    let greeter: &dyn Greeter = host.get_service();
    println!("{}", greeter.greet());
}
