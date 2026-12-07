//! Compile-time ownership and FFI safety contracts.
//! Run with `cargo test --doc ownership_contracts --features static`.

/// ```compile_fail,E0277
/// # use rusteron_archive::*;
/// # fn require_clone<T: Clone>(_: &T) {}
/// fn check(value: &AeronArchiveRecordingDescriptorPoller) { require_clone(value); }
/// ```
fn descriptor_poller_has_no_clone() {}

/// ```compile_fail,E0277
/// # use rusteron_archive::*;
/// # fn require_clone<T: Clone>(_: &T) {}
/// fn check(value: &AeronArchiveRecordingSubscriptionDescriptorPoller) { require_clone(value); }
/// ```
fn subscription_descriptor_poller_has_no_clone() {}

/// ```compile_fail,E0596
/// # use rusteron_archive::*;
/// fn check(archive: &AeronArchive) { archive.recording_descriptor_poller().poll(); }
/// ```
fn borrowed_descriptor_poller_cannot_be_polled() {}

/// ```compile_fail,E0596
/// # use rusteron_archive::*;
/// fn check(archive: &AeronArchive) { archive.recording_subscription_descriptor_poller().poll(); }
/// ```
fn borrowed_subscription_descriptor_poller_cannot_be_polled() {}

/// ```compile_fail,E0596
/// # use rusteron_archive::*;
/// fn check(value: &AeronArchiveRecordingDescriptorPoller) { value.poll(); }
/// ```
fn descriptor_poll_requires_exclusive_access() {}

/// ```compile_fail,E0599
/// # use rusteron_archive::*;
/// fn check(archive: &AeronArchive) { archive.get_and_own_archive_context(); }
/// ```
fn archive_context_transfer_is_not_a_borrowed_getter() {}

/// ```compile_fail,E0599
/// # use rusteron_archive::*;
/// fn check(archive: &AeronArchive) { archive.get_and_own_control_response_subscription(); }
/// ```
fn archive_subscription_transfer_is_not_a_borrowed_getter() {}

/// ```compile_fail,E0599
/// # use rusteron_archive::*;
/// fn check(value: &AeronArchivePersistentSubscription) { unsafe { value.get_and_own_persistent_subscription_context(); } }
/// ```
fn persistent_subscription_context_stays_owned_by_rust() {}

/// A replay merge takes the archive, so the archive cannot be used while the merge runs
///
/// ```compile_fail,E0382
/// # use rusteron_archive::*;
/// fn check(subscription: &AeronSubscription, archive: AeronArchive) -> Result<(), AeronCError> {
///     let _merge = AeronArchiveReplayMerge::new(subscription, archive, c"", c"", c"", 0, 0, 0, 0)?;
///     archive.get_stop_position(0)?;
///     Ok(())
/// }
/// ```
fn replay_merge_takes_the_archive() {}

/// A replay merge and its subscription polled on the same thread.
///
/// ```no_run
/// # use rusteron_archive::*;
/// fn check(subscription: &AeronSubscription, archive: AeronArchive) -> Result<(), AeronCError> {
///     let merge = AeronArchiveReplayMerge::new(subscription, archive, c"", c"", c"", 0, 0, 0, 0)?;
///     merge.poll_fn(|_, _| {}, 10)?;
///     let _ = merge.image().position();
///     subscription.poll_fn(|_, _| {}, 10)?;
///     Ok(())
/// }
/// ```
fn replay_merge_and_its_subscription_poll_on_one_thread() {}

/// A replay merge makes the subscription's image list move on when it polls, so it borrows the
/// subscription: the `Send` subscription cannot move to another thread while the merge lives.
///
/// ```compile_fail,E0505
/// # use rusteron_archive::*;
/// fn check(subscription: AeronSubscription, archive: AeronArchive) -> Result<(), AeronCError> {
///     let merge = AeronArchiveReplayMerge::new(&subscription, archive, c"", c"", c"", 0, 0, 0, 0)?;
///     std::thread::spawn(move || drop(subscription));
///     merge.poll_fn(|_, _| {}, 10)?;
///     Ok(())
/// }
/// ```
fn a_replay_merge_keeps_its_subscription_on_this_thread() {}

/// The merge is local, so it cannot be polled from another thread beside its subscription.
///
/// ```compile_fail,E0277
/// # use rusteron_archive::*;
/// # fn require_send<T: Send>(_: &T) {}
/// fn check(subscription: &AeronSubscription, archive: AeronArchive) -> Result<(), AeronCError> {
///     let merge = AeronArchiveReplayMerge::new(subscription, archive, c"", c"", c"", 0, 0, 0, 0)?;
///     require_send(&merge);
///     Ok(())
/// }
/// ```
fn a_replay_merge_is_not_send() {}

/// The borrowed subscription cannot be used from another thread either: it is not `Sync`.
///
/// ```compile_fail,E0277
/// # use rusteron_archive::*;
/// fn check(subscription: AeronSubscription, archive: AeronArchive) -> Result<(), AeronCError> {
///     let merge = AeronArchiveReplayMerge::new(&subscription, archive, c"", c"", c"", 0, 0, 0, 0)?;
///     std::thread::scope(|scope| {
///         scope.spawn(|| subscription.poll_fn(|_, _| {}, 10));
///     });
///     merge.poll_fn(|_, _| {}, 10)?;
///     Ok(())
/// }
/// ```
fn a_replay_merges_subscription_is_not_usable_on_another_thread() {}
