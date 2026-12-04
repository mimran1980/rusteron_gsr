//! Compile-time ownership and FFI safety contracts.
//! Run with `cargo test --doc ownership_contracts --features static`.

/// Aeron C does not check that the conductor was left to the calling thread by `start(true)`.
///
/// ```compile_fail,E0133
/// # use rusteron_media_driver::*;
/// fn check(driver: &AeronDriver) { driver.main_do_work().unwrap(); }
/// ```
fn driver_main_do_work_requires_unsafe() {}

/// ```compile_fail,E0133
/// # use rusteron_media_driver::*;
/// fn check(driver: &AeronDriver) { driver.main_idle_strategy(0); }
/// ```
fn driver_idle_strategy_requires_unsafe() {}

/// ```no_run
/// # use rusteron_media_driver::*;
/// fn check(driver: &AeronDriver) -> Result<(), AeronCError> {
///     driver.start(true)?;
///     // SAFETY: `start(true)` succeeded, and only this thread runs the main loop
///     unsafe {
///         let work = driver.main_do_work()?;
///         driver.main_idle_strategy(work);
///     }
///     Ok(())
/// }
/// ```
fn driver_main_loop_compiles_inside_unsafe() {}
