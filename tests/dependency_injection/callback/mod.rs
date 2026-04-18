mod derived_impl;
mod manual_impl;

trait EventHandler {
    fn main(&self, input_events: &[u8]);
    fn event_callback(&self, event: u8);
    fn get_recorded_events(&self) -> Vec<u8>;
}

trait EventTrigger {
    fn trigger_event(&self, event: u8);
}
