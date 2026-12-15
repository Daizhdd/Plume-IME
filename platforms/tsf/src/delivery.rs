//! Key delivery policy, independent of the COM edit-session implementation.
use std::{cell::RefCell, rc::Rc};
use suyan_core::{
    Frame,
    ipc::{Reply, ReplyError},
};

/// Only a serial-checked negative acknowledgement means the key definitely
/// wasn't processed. Never resend on transport failure or a normal pass-through.
pub(super) fn deliver(
    mut send: impl FnMut() -> Option<Reply>,
    recover_idle_session: impl FnOnce() -> bool,
) -> Option<Frame> {
    match send()? {
        Ok(frame) => Some(frame),
        Err(ReplyError::UnknownSession) if recover_idle_session() => send()?.ok(),
        Err(ReplyError::UnknownSession) => None,
    }
}

/// TSF schedules synchronous edits ahead of any outstanding async edits.
/// Force following edits onto the same FIFO until the last ticket is released.
/// Dropping a COM request without a callback also releases its ticket.
#[derive(Default)]
pub(super) struct EditOrder(RefCell<Rc<()>>);

impl EditOrder {
    pub fn pending(&self) -> bool {
        Rc::strong_count(&self.0.borrow()) > 1
    }

    pub fn ticket(&self) -> Rc<()> {
        Rc::clone(&self.0.borrow())
    }

    pub fn owns(&self, ticket: &Rc<()>) -> bool {
        Rc::ptr_eq(&self.0.borrow(), ticket)
    }

    pub fn reset(&self) {
        if self.pending() {
            // Old callbacks can no longer block or decrement the new context.
            self.0.replace(Rc::new(()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expired_idle_session_recovers_only_once() {
        let mut sends = 0;
        let mut restores = 0;
        let result = deliver(
            || {
                sends += 1;
                Some(if sends == 1 {
                    Err(ReplyError::UnknownSession)
                } else {
                    Ok(Frame {
                        eaten: true,
                        preedit: "n".into(),
                        ..Frame::default()
                    })
                })
            },
            || {
                restores += 1;
                true
            },
        )
        .unwrap();
        assert_eq!(result.preedit, "n");
        assert_eq!((sends, restores), (2, 1));
    }

    #[test]
    fn no_replay_for_ambiguous_failure_or_pass_through() {
        let fail = || panic!("must not recover");
        assert!(deliver(|| None, fail).is_none());
        assert!(!deliver(|| Some(Ok(Frame::default())), fail).unwrap().eaten);
    }

    #[test]
    fn stale_composition_and_second_rejection_do_not_loop() {
        for (may_recover, expected_attempts) in [(false, 1), (true, 2)] {
            let mut attempts = 0;
            let frame = deliver(
                || {
                    attempts += 1;
                    Some(Err(ReplyError::UnknownSession))
                },
                || may_recover,
            );
            assert!(frame.is_none());
            assert_eq!(attempts, expected_attempts);
        }
    }

    #[test]
    fn queued_keys_stay_async_until_last_callback_or_context_reset() {
        let queue = EditOrder::default();
        assert!(!queue.pending());
        let first = queue.ticket();
        assert!(queue.pending());
        let second = queue.ticket();
        drop(first);
        assert!(queue.pending());
        drop(second);
        assert!(!queue.pending());

        let old = queue.ticket();
        assert!(queue.owns(&old));
        queue.reset();
        assert!(!queue.pending());
        let new = queue.ticket();
        assert!(!queue.owns(&old));
        assert!(queue.owns(&new));
        drop(old);
        assert!(queue.pending());
        drop(new);
        assert!(!queue.pending());
    }
}
