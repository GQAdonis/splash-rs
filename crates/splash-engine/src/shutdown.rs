//! One stop signal and one join handle for the lifetime of a supervised engine.

use std::sync::Arc;

use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;

use crate::error::EngineError;

/// A host's way to stop one managed engine, including during its first launch.
/// Create a fresh handle per engine. A stop requested before launch is sticky.
#[derive(Clone, Debug, Default)]
pub struct Shutdown {
    signal: Stop,
    task: Arc<Mutex<Task>>,
}

#[derive(Debug, Default)]
enum Task {
    #[default]
    Idle,
    Running(JoinHandle<()>),
    Joined(bool),
}

impl Shutdown {
    /// Stop accepting calls and let the child exit on stdin EOF.
    pub fn request(&self) {
        self.signal.advance(Mode::Requested);
    }

    /// Escalate immediately. Only the supervisor signals its still-owned child.
    /// Follow with [`Self::wait`] for the acknowledgement.
    pub fn force(&self) {
        self.signal.advance(Mode::Forced);
    }

    /// Wait for teardown. Cancelling this wait leaves the join handle intact.
    /// If the OS cannot reap after SIGKILL within the stop budget, the task
    /// keeps ownership and waits in the background. Before startup this returns
    /// immediately.
    pub async fn wait(&self) {
        let _ = self.wait_confirmed().await;
    }

    /// Returns true if no supervisor was started or the supervisor joined
    /// successfully after teardown. A failed join stays failed for all waiters.
    /// A delayed reap can be confirmed later by waiting again.
    pub async fn wait_confirmed(&self) -> bool {
        let mut slot = self.task.lock().await;
        let task = match &mut *slot {
            Task::Idle => return true,
            Task::Joined(confirmed) => return *confirmed,
            Task::Running(task) => task,
        };
        // Both waits are cancellation-safe. Prefer an actual join if the OS
        // confirmed exit after an earlier waiter reached its time budget.
        tokio::select! {
            biased;
            result = task => {
                if result.is_err() {
                    tracing::error!("engine supervisor task ended unexpectedly");
                }
                self.request();
                *slot = Task::Joined(result.is_ok());
                result.is_ok()
            }
            () = self.signal.wait_for(Mode::Reaping) => false,
        }
    }

    pub(crate) async fn stopping(&self) {
        self.signal.stopping().await;
    }

    pub(crate) fn start<F, T>(&self, launch: F) -> Result<(), EngineError>
    where
        F: FnOnce(Stop) -> T,
        T: Future<Output = ()> + Send + 'static,
    {
        let mut slot = self.task.try_lock().map_err(|_| EngineError::Stopped)?;
        if !matches!(*slot, Task::Idle) || self.signal.requested() {
            return Err(EngineError::Stopped);
        }
        *slot = Task::Running(tokio::spawn(launch(self.signal.clone())));
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Mode {
    #[default]
    Running,
    Requested,
    Forced,
    Reaping,
}

/// Does not retain the task handle. All launch and recovery paths share it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Stop(watch::Sender<Mode>);

impl Stop {
    fn advance(&self, next: Mode) {
        self.0.send_modify(|mode| *mode = (*mode).max(next));
    }

    pub(crate) fn requested(&self) -> bool {
        *self.0.borrow() >= Mode::Requested
    }

    async fn wait_for(&self, target: Mode) {
        let mut receiver = self.0.subscribe();
        drop(receiver.wait_for(|mode| *mode >= target).await);
    }

    pub(crate) async fn stopping(&self) {
        self.wait_for(Mode::Requested).await;
    }

    pub(crate) async fn forced(&self) {
        self.wait_for(Mode::Forced).await;
    }

    pub(crate) fn overdue(&self) {
        if self.requested() {
            self.advance(Mode::Reaping);
        }
    }
}
