include!("memory_observer_parts/types.rs");
include!("memory_observer_parts/lifecycle.rs");
include!("memory_observer_parts/process.rs");
#[cfg(test)]
#[path = "memory_observer_tests.rs"]
mod tests;
