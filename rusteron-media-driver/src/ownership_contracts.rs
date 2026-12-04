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

/// The driver's agents run on their own threads once it starts, so copying one of them, or
/// the whole driver, races those threads.
///
/// ```compile_fail,E0133
/// # use rusteron_media_driver::*;
/// fn check(driver: &AeronDriver) { driver.conductor(); }
/// ```
fn driver_agent_copy_requires_unsafe() {}

/// ```compile_fail,E0133
/// # use rusteron_media_driver::*;
/// fn check(driver: &AeronDriver) { driver.runners(); }
/// ```
fn driver_runner_copy_requires_unsafe() {}

/// The command queues live in the context, and the driver's threads use them.
///
/// ```compile_fail,E0133
/// # use rusteron_media_driver::*;
/// fn check(context: &AeronDriverContext) { context.conductor_command_queue(); }
/// ```
fn driver_context_queue_copy_requires_unsafe() {}

/// ```compile_fail,E0277
/// # use rusteron_media_driver::*;
/// fn check(driver: AeronDriver) -> bindings::aeron_driver_t { driver.into() }
/// ```
fn driver_cannot_be_copied_out() {}

/// ```no_run
/// # use rusteron_media_driver::*;
/// fn check(driver: &AeronDriver) -> String {
///     let _ = driver.context();
///     format!("{driver:?}")
/// }
/// ```
fn driver_debug_and_context_stay_safe() {}
