// One struct can provide more than one service, and a host field can be
// precise about which pointer kinds it hands out.

use std::sync::Mutex;

use kitfox::{GetService, HostDefault, NewWithHost};

trait Logger {
    fn log(&self, msg: &str);
}
trait MetricsSink {
    fn record(&self, name: &str, value: u64);
}

// Logging and metrics share one in-memory buffer here, so it makes more
// sense to keep them on a single type than to split into two structs
// that would just have to coordinate with each other.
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
    // `ref Logger, ref MetricsSink`: only generate `&dyn Trait` accessors.
    // `telemetry` is a plain field (not `Rc<Telemetry>`/`Arc<Telemetry>`),
    // so it could never satisfy an `Rc<dyn Trait>`/`Arc<dyn Trait>`
    // request anyway - `ref` keeps the generated surface honest about
    // that instead of generating impls that would just go unused.
    #[services(ref Logger, ref MetricsSink)]
    telemetry: Telemetry,
}

fn main() {
    let host = AppHost::default();

    let logger: &dyn Logger = host.get_service();
    let metrics: &dyn MetricsSink = host.get_service();

    logger.log("startup");
    metrics.record("requests", 1);

    println!("telemetry recorded 2 lines");
}
