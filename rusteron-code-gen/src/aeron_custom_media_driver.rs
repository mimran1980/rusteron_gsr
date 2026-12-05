// Hand-written so the main loop calls check how the driver was started: Aeron C checks neither
// the start mode nor which thread runs the conductor.
impl<S: ResourceStorage<aeron_driver_t>> AeronDriver<S> {
    /// Whether `start(true)` succeeded on this owning handle, so the caller runs the main loop.
    /// The driver is neither `Send` nor `Sync`, so the owner's thread makes every call.
    #[inline]
    fn owns_main_loop(&self) -> bool {
        self.inner
            .as_owned()
            .is_some_and(|owner| owner.manual_main_loop.load(std::sync::atomic::Ordering::Acquire))
    }

    /// Call the conductor (or shared) duty cycle once. Do not call it from an extension or
    /// callback that the duty cycle itself runs: nothing checks that re-entry.
    ///
    /// # Errors
    /// Returns an error unless `start(true)` succeeded on this owning handle: after
    /// `start(false)`, Aeron C's conductor thread runs the duty cycle.
    #[inline]
    pub fn main_do_work(&self) -> Result<i32, AeronCError> {
        if !self.owns_main_loop() {
            return Err(AeronCError::with_message(
                -1,
                "main_do_work requires start(true) on the owning driver handle",
            ));
        }
        #[cfg(feature = "log-c-bindings")]
        log::info!("{}(driver)", stringify!(aeron_driver_main_do_work));
        // SAFETY: the handle keeps the driver alive
        let result = unsafe { aeron_driver_main_do_work(self.get_inner()) };
        #[cfg(feature = "log-c-bindings")]
        log::info!("  -> {:?}", result);
        if result < 0 {
            Err(AeronCError::from_code(result))
        } else {
            Ok(result)
        }
    }

    /// Run the conductor (or shared) idle strategy for `work_count`. It does nothing unless
    /// `start(true)` succeeded on this owning handle, as for [`Self::main_do_work`].
    #[inline]
    pub fn main_idle_strategy(&self, work_count: ::std::os::raw::c_int) {
        if !self.owns_main_loop() {
            return;
        }
        #[cfg(feature = "log-c-bindings")]
        log::info!("{}(driver, work_count = {})", stringify!(aeron_driver_main_idle_strategy), work_count);
        // SAFETY: the handle keeps the driver alive
        unsafe { aeron_driver_main_idle_strategy(self.get_inner(), work_count) }
    }
}
