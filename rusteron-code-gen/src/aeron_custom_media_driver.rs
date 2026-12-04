// Hand-written so the main loop calls are `unsafe`: Aeron C checks neither how the driver was
// started nor which thread runs the conductor, and nothing in the signatures shows it.
impl<S: ResourceStorage<aeron_driver_t>> AeronDriver<S> {
    /// Call the conductor (or shared) duty cycle once.
    ///
    /// # Safety
    /// `start(true)` must have succeeded on this driver, which is still open, and no other
    /// main loop call may be running. After `start(false)` this races the conductor thread
    /// that Aeron started; `start` refuses a second call, so that thread cannot appear later.
    #[inline]
    pub unsafe fn main_do_work(&self) -> Result<i32, AeronCError> {
        #[cfg(feature = "log-c-bindings")]
        log::info!("{}(driver)", stringify!(aeron_driver_main_do_work));
        // SAFETY: the handle keeps the driver alive, and the caller owns the main loop
        let result = unsafe { aeron_driver_main_do_work(self.get_inner()) };
        #[cfg(feature = "log-c-bindings")]
        log::info!("  -> {:?}", result);
        if result < 0 {
            Err(AeronCError::from_code(result))
        } else {
            Ok(result)
        }
    }

    /// Run the conductor (or shared) idle strategy for `work_count`.
    ///
    /// # Safety
    /// The same rule as [`Self::main_do_work`]: the idle strategy state belongs to the thread
    /// that runs the main loop.
    #[inline]
    pub unsafe fn main_idle_strategy(&self, work_count: ::std::os::raw::c_int) {
        #[cfg(feature = "log-c-bindings")]
        log::info!("{}(driver, work_count = {})", stringify!(aeron_driver_main_idle_strategy), work_count);
        // SAFETY: the handle keeps the driver alive, and the caller owns the main loop
        unsafe { aeron_driver_main_idle_strategy(self.get_inner(), work_count) }
    }
}
