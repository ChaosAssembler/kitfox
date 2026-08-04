# Kitfox user guide

Kitfox wires up an application's services at compile time: you describe
what each piece needs and what it provides, and a **host** struct
assembles the whole graph automatically. Everything below is drawn from a
runnable file under [`examples/`](../examples/) - if you want to run any
of it yourself, the file name is given next to each heading.

## Contents

1. [Core concepts](#core-concepts)
2. [Quick start](#quick-start-examplesquickstartrs)
3. [`#[service]` - declaring an injectable trait](#service---declaring-an-injectable-trait-examplesservice_attributers)
4. [`#[derive(NewWithHost)]` - declaring what you need](#derivenewwithhost---declaring-what-you-need)
5. [`#[derive(GetService)]` - declaring what you provide](#derivegetservice---declaring-what-you-provide)
6. [`#[derive(HostDefault)]` - auto-wiring the graph](#derivehostdefault---auto-wiring-the-graph-examplesquickstartrs)
7. [Breaking cycles with `#[deferred]`](#breaking-cycles-with-deferred-examplescircular_eventsrs)
8. [Composing hosts](#composing-hosts-examplescomposing_hostsrs)
9. [`#[host(...)]` - abstracting over a host](#host---abstracting-over-a-host-exampleshost_traitrs)
10. [`scope!` - ad-hoc containers](#scope---ad-hoc-containers-examplestesting_with_scopers)
11. [Extracting services](#extracting-services)
12. [Manual implementation](#manual-implementation-examplesmanual_implrs)
13. [Feature flags reference](#feature-flags-reference)

## Core concepts

Three families of trait do all the work:

- **`GetService<'s, Service>`** - "give me a `Service`" - implemented by
  hosts and individual components alike. `Service` is usually `&dyn
  Trait`, `Rc<dyn Trait>`, `Arc<dyn Trait>`, or a `Weak` variant of the
  last two.
- **`NewWithHost<'h, Host>`** - "build me, given a host to pull
  dependencies from" - `fn new_with_host(host: &Host) -> Self`.
- **`HostDefault`** (and `HostDefaultRc`/`HostDefaultArc`) - "build the
  whole graph from nothing" - what `#[derive(HostDefault)]` implements as
  `Default`/`default_rc`/`default_arc`.

You'll rarely implement these by hand (see [Manual
implementation](#manual-implementation-examplesmanual_implrs)) - in normal
use, derive macros generate all of them from field types and a handful of
attributes: `#[services(Trait)]`, `#[default]`, and `#[deferred]`.

## Quick start (`examples/quickstart.rs`)

A `Greeter` depends on a `Logger`. Neither one knows how the other gets
built - the host works that out.

```rust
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
```

`AppGreeter` declares its dependency (`logger: Rc<dyn Logger>`) as a plain
field. `AppHost` declares what each field provides
(`#[services(Trait)]`). `#[derive(HostDefault)]` connects the two: it
builds `logger` first (nothing depends on anything for it), then builds
`greeter`, handing it a reference to the host it can pull `Rc<dyn
Logger>` from. Field order in the struct doesn't matter - dependencies are
resolved lazily, not top-to-bottom.

Run it: `cargo run --example quickstart`.

**A rule that applies everywhere below:** a type used as a
`#[services(Trait)]` field on some other struct must itself derive
`GetService` for that trait (as `ConsoleLogger` does above). The host's
`#[services(Trait)]` only *delegates* to the field; the field has to
actually provide the trait.

## `#[service]` - declaring an injectable trait (`examples/service_attribute.rs`)

None of the examples so far needed `#[service]` - a concrete struct
implementing a trait is enough. `#[service]` matters for one more case: a
field whose type is *already* a type-erased `Rc<dyn Trait>` /
`Arc<dyn Trait>` (handed to you by a plugin loader, chosen at runtime,
built elsewhere), rather than `Rc<SomeConcreteStruct>`. Without
`#[service]`, there's no impl for the bare `dyn Trait` to delegate to.

```rust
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

fn choose_logger_implementation() -> Rc<dyn Logger> {
    Rc::new(ConsoleLogger)
}

#[derive(GetService)]
struct AppHost {
    // The field type is `Rc<dyn Logger>` itself, not `Rc<ConsoleLogger>`.
    #[services(Logger)]
    logger: Rc<dyn Logger>,
}

fn main() {
    let host = AppHost {
        logger: choose_logger_implementation(),
    };

    // Fetched as `Rc<dyn Logger>`, not `&dyn Logger`: `dyn Trait` is
    // implicitly `dyn Trait + 'static`, so a borrow from a stack-local
    // host can't be handed out here - cloning the `Rc` can.
    let logger: Rc<dyn Logger> = host.get_service();
    logger.log("built from an already-erased trait object");
}
```

Run it: `cargo run --example service_attribute`.

## `#[derive(NewWithHost)]` - declaring what you need

Derive `NewWithHost` and each field (except ones marked `#[default]`)
becomes a dependency: the generated `new_with_host` pulls it from
whatever host it's given.

```rust
use std::{cell::Cell, rc::Rc};

#[derive(NewWithHost)]
struct MyService {
    #[default]
    counter: Cell<u32>,   // built via `Default::default()`
    logger: Rc<dyn Logger>, // pulled from the host
}
```

`#[default]` is useful for internal state that has nothing to do with
dependency injection - buffers, counters, caches - so you don't have to
route it through a host field just to satisfy the derive. See `log:
Mutex<Vec<u8>>` in `examples/circular_events.rs` for a working example.

## `#[derive(GetService)]` - declaring what you provide

Two places this attribute shows up, doing two related things:

**On a leaf struct**, `#[services(Trait)]` says "this type itself
provides `Trait`" (see `ConsoleLogger` throughout the examples above).

**On a host field**, `#[services(Trait)]` says "delegate `Trait` requests
to this field" - the host doesn't implement `Trait` itself, it forwards.

### Multiple services on one struct (`examples/multi_service.rs`)

A single type can provide more than one service - useful when several
capabilities genuinely share state:

```rust
use std::sync::Mutex;

use kitfox::{GetService, HostDefault, NewWithHost};

trait Logger {
    fn log(&self, msg: &str);
}
trait MetricsSink {
    fn record(&self, name: &str, value: u64);
}

#[derive(NewWithHost, GetService)]
#[services(Logger, MetricsSink)]
struct Telemetry {
    #[default]
    lines: Mutex<Vec<String>>,
}
impl Logger for Telemetry {
    fn log(&self, msg: &str) {
        self.lines.lock().unwrap().push(format!("LOG {msg}"));
    }
}
impl MetricsSink for Telemetry {
    fn record(&self, name: &str, value: u64) {
        self.lines
            .lock()
            .unwrap()
            .push(format!("METRIC {name}={value}"));
    }
}

#[derive(GetService, HostDefault)]
struct AppHost {
    #[services(ref Logger, ref MetricsSink)]
    telemetry: Telemetry,
}
```

### Precise pointer-kind markers

`#[services(Trait)]` normally generates accessors for all four shapes:
`&dyn Trait`, `Rc<dyn Trait>`, `Arc<dyn Trait>`, and their `Weak`
counterparts. If a field can't actually satisfy some of those - like
`telemetry: Telemetry` above, a plain (non-`Rc`/`Arc`) field that could
never hand out an owning pointer - narrow it:

- `#[services(ref Trait)]` - only `&dyn Trait`.
- `#[services(rc Trait)]` - `&dyn Trait` and `Rc<dyn Trait>` (+ its `Weak`).
- `#[services(arc Trait)]` - `&dyn Trait` and `Arc<dyn Trait>` (+ its `Weak`).

This keeps the generated surface honest about what a field can actually
provide, rather than generating accessors that would just fail to
compile if anyone tried to use them.

Run it: `cargo run --example multi_service`.

## `#[derive(HostDefault)]` - auto-wiring the graph (`examples/quickstart.rs`)

`#[derive(HostDefault)]` generates a `Default` implementation (and, via
the sibling `#[derive(HostDefaultRc)]` / `#[derive(HostDefaultArc)]`,
`default_rc() -> Rc<Self>` / `default_arc() -> Arc<Self>`) that builds
every field lazily: each field is only constructed the first time
something asks for it, so declaration order never has to match
dependency order. Use `HostDefaultRc`/`HostDefaultArc` when you want the
finished host itself wrapped in `Rc`/`Arc` from the start - most commonly
because one of its own fields needs to be [deferred](#breaking-cycles-with-deferred-examplescircular_eventsrs)
and hold a back-reference to the host.

## Breaking cycles with `#[deferred]` (`examples/circular_events.rs`)

This is the case plain Rust handles badly: two services that each need a
working handle to the other. `EventTrigger` needs to call back into
`EventRecorder`; `EventRecorder` needs to reach `EventTrigger` to fire
events in the first place. There's no order to build them in by hand.

The usual workaround, `RefCell<Option<Weak<T>>>`, means every use site
either `unwrap()`s (and can panic if the patch step was missed) or
defensively checks `if let Some`. `#[deferred]` avoids both: the field
starts as `Weak<dyn Trait>` from the moment the struct exists, fully
valid, no `Option` involved.

```rust
use std::sync::{Arc, Mutex, Weak};

use kitfox::{GetService, HostDefault, NewWithHost};

trait EventTrigger {
    fn fire(&self, event: u8);
}
trait EventRecorder {
    fn process(&self, events: &[u8]);
    fn callback(&self, event: u8);
    fn recorded(&self) -> Vec<u8>;
}

#[derive(NewWithHost, GetService)]
#[services(EventTrigger)]
struct Echoer {
    recorder: Weak<dyn EventRecorder>,
}
impl EventTrigger for Echoer {
    fn fire(&self, event: u8) {
        // No Option to unwrap defensively here: by the time any code can
        // call `fire`, the cycle is fully built and the recorder is alive.
        let recorder = self.recorder.upgrade().expect("recorder is alive");
        recorder.callback(event);
        recorder.callback(event);
    }
}

#[derive(NewWithHost, GetService)]
#[services(EventRecorder)]
struct Recorder {
    #[default]
    log: Mutex<Vec<u8>>,
    trigger: Arc<dyn EventTrigger>,
}
impl EventRecorder for Recorder {
    fn process(&self, events: &[u8]) {
        for &event in events {
            self.trigger.fire(event);
        }
    }
    fn callback(&self, event: u8) {
        self.log.lock().unwrap().push(event);
    }
    fn recorded(&self) -> Vec<u8> {
        self.log.lock().unwrap().clone()
    }
}

#[derive(GetService, HostDefault)]
struct AppHost {
    #[services(EventTrigger)]
    trigger: Arc<Echoer>,
    #[services(EventRecorder)]
    #[deferred]
    recorder: Arc<Recorder>,
}
```

`trigger` builds first, holding a not-yet-valid `Weak` back-reference.
`#[deferred]` on `recorder` means: build it last, then complete that
`Weak` handle to point at the real, finished `Recorder`. All of this
happens inside `AppHost::default()`, using a pre-allocated (but
uninitialized) allocation under the hood (`PreArc`/`PreRc`) so the `Weak`
handle is real from the start - by the time `default()` returns, the
cycle is fully live and safe to use from any thread that can see it.

Run it: `cargo run --example circular_events`.

## Composing hosts (`examples/composing_hosts.rs`)

As an application grows, one host struct listing every service becomes
its own maintenance problem. Instead, give each module its own
self-contained host and embed it:

```rust
use std::rc::Rc;

use kitfox::{GetService, HostDefault, NewWithHost};

trait Logger {
    fn log(&self, msg: &str);
}
trait Clock {
    fn now(&self) -> u64;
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

// Fully self-contained: needs nothing from the outside world.
#[derive(GetService, HostDefault)]
struct PlatformHost {
    #[services(Logger)]
    logger: Rc<ConsoleLogger>,
    #[services(Clock)]
    clock: Rc<FixedClock>,
}

// One line of glue: tell an outer host how to build a `PlatformHost`
// field. Since it doesn't depend on the outer host, that's just "build
// it on its own".
impl<'h, Host> NewWithHost<'h, Host> for PlatformHost {
    fn new_with_host(_host: &'h Host) -> Self {
        Self::default()
    }
}

#[derive(GetService, HostDefault)]
struct AppHost {
    // Re-export what `PlatformHost` provides as if declared directly on
    // `AppHost`.
    #[services(Logger, Clock)]
    platform: PlatformHost,
    // ...plus AppHost's own services, added the normal way.
}
```

`AppGreeter`-style services elsewhere in `AppHost` can depend on
`Rc<dyn Logger>` exactly as if `Logger` had been declared on `AppHost`
directly - they have no idea it's actually implemented two structs away.

kitfox also has a shorthand, `#[services(*)]`, that re-exports *every*
service a field provides in one line instead of naming each one:

```rust
#[derive(GetService, HostDefault)]
struct AppHost {
    #[services(*)]
    platform: PlatformHost,
}
```

**Known limitation:** as of this writing, `#[services(*)]` conflicts with
enabling the `negative_impls` and `with_negative_coherence` nightly
features *together* (a coherence error on the generated impls). If you
build with that feature combination, name each service explicitly (as in
the first snippet above) instead of using `*` - it has no such
restriction.

Run it: `cargo run --example composing_hosts`.

## `#[host(...)]` - abstracting over a host (`examples/host_trait.rs`)

Code written against a concrete host struct can only ever be reused with
that struct. `#[host(...)]` turns an empty trait into a bundle of
`GetService` supertrait bounds, so you can write code against "anything
that provides these services" instead:

```rust
use std::rc::Rc;

use kitfox::{GetService, HostDefault, NewWithHost, host};

trait Logger {
    fn log(&self, msg: &str);
}
trait Clock {
    fn now(&self) -> u64;
}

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

// Written once, against the abstraction - works with `ProdHost`, a test
// host, or any future host that provides `Logger` + `Clock`.
fn report(host: &impl AppHost) -> String {
    let logger: &dyn Logger = host.get_service();
    let clock: &dyn Clock = host.get_service();
    logger.log("generating report");
    format!("report generated at {}", clock.now())
}
```

By default `#[host(Trait)]` adds a `&dyn Trait` bound. Prefix an entry
with `rc` or `arc` to also require `Rc<dyn Trait>`/`Arc<dyn Trait>` (and
their `Weak` forms) be available: `#[host(Logger, arc Clock)]`.

This is what makes kitfox-based library code testable: `report` above
runs unchanged against a real `ProdHost` and against a `TestHost` built
with a silent logger and a frozen clock - see the full file for both.

Run it: `cargo run --example host_trait`.

## `scope!` - ad-hoc containers (`examples/testing_with_scope.rs`)

Declaring a whole host struct is overkill when you only need a couple of
services wired together on the spot - most commonly inside a single unit
test. `scope!` builds an anonymous container instead:

```rust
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
    let scope = scope! {
        #[services(Clock)]
        (Rc::new(FrozenClock(0))) as Rc<FrozenClock>,
    };
    let clock: Rc<dyn Clock> = scope.get_service();

    assert_eq!(AppGreeter { clock }.greet(), "Hello! The time is 0.");
}
```

Each entry is `(expression) as ConcreteType`, with `#[services(Trait)]`
attached the same way it would be on a host field. Exactly as with any
other host, whatever you plug in (`FrozenClock` here) needs its own
`#[derive(GetService)]` - `scope!` only builds the container, not the
services inside it.

Run the example (`cargo run --example testing_with_scope`) or its test
(`cargo test --example testing_with_scope`).

## Extracting services

Whatever you're holding - a host, an individual service, a scope - ask
for a service by writing the target type and calling `get_service()`:

```rust
let host = AppHost::default();

let logger: &dyn Logger = host.get_service();      // borrowed reference
let logger: Rc<dyn Logger> = host.get_service();    // owning Rc
let logger: Arc<dyn Logger> = host.get_service();   // owning Arc
let logger: Weak<dyn Logger> = host.get_service();  // non-owning, via Rc or Arc
```

Which of these compile depends on how the providing field is declared: a
bare `#[services(Trait)] field: T` only ever gives out `&dyn Trait`
(there's nothing to hand out an owning pointer to); wrap it in
`Rc<T>`/`Arc<T>` to also unlock the corresponding owning and `Weak`
forms, as `logger: Rc<ConsoleLogger>` does throughout this guide.

## Manual implementation (`examples/manual_impl.rs`)

Every derive macro just generates ordinary trait impls - nothing they
produce is otherwise unreachable. When a type doesn't fit the derive
pattern (it's from a dependency you don't control, or needs custom
construction logic), implement `NewWithHost`/`GetService` yourself and it
plugs in exactly the same way:

```rust
use std::rc::Rc;

use kitfox::{GetService, NewWithHost, RcGetService};

trait Greeter {
    fn greet(&self) -> String;
}

// A type from a dependency you don't control - you can't add
// `#[derive(...)]` to its definition.
struct ThirdPartyGreeter {
    name: String,
}
impl Greeter for ThirdPartyGreeter {
    fn greet(&self) -> String {
        format!("Hello, I'm {}!", self.name)
    }
}

// What `#[derive(NewWithHost)]` would have generated.
impl<'h, Host> NewWithHost<'h, Host> for ThirdPartyGreeter {
    fn new_with_host(_host: &'h Host) -> Self {
        Self { name: "kitfox".into() }
    }
}

// What `#[derive(GetService)] #[services(Greeter)]` would have generated.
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
```

See the full file for a hand-written host to go with it (what
`#[derive(GetService, HostDefault)]` would have generated for a
single-field host), and `tests/dependency_injection/*/manual_impl.rs` in
the repository for two more side-by-side manual-vs-derived comparisons.

Run it: `cargo run --example manual_impl`.

## Feature flags reference

kitfox works fully on stable Rust with no features enabled - everything
in this guide compiles and runs that way. The `Cargo.toml` features below
are all opt-in and all require nightly Rust; they refine the
implementation rather than add new capability, so most users can ignore
this section entirely.

| Feature | What it does |
| --- | --- |
| `negative_impls` | Uses nightly negative trait impls (`impl !Trait for T`) so the compiler can prove certain `GetService` impls don't overlap, instead of the library working around it. |
| `with_negative_coherence` | Pairs with `negative_impls` to let the compiler derive many forwarding impls automatically from a single blanket implementation, shrinking macro-generated code. See the [composing hosts](#composing-hosts-examplescomposing_hostsrs) section for a known gap when this is combined with `negative_impls`. |
| `get_mut_unchecked` | Lets the `PreRc`/`PreArc` deferred-initialization internals use `Rc::get_mut_unchecked`/`Arc::get_mut_unchecked` instead of a raw-pointer workaround. |
| `layout_for_ptr` | Lets the same internals compute layout directly from a pointer (`align_of_val_raw`) instead of a manual fallback. |
| `ptr_alignment_type` | Uses the standard library's typed `Alignment` instead of a small local reimplementation. |
| `lazy_type_alias` | Enables a nightly type-alias feature used to express one internal type more directly. |

CI builds and tests the crate both with none of these enabled and with
all of them enabled together, so either configuration is safe to depend
on.
