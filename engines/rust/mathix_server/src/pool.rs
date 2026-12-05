//! Pool de threads borné zéro dépendance externe pour `mathix-server`.
//! Protège le serveur contre l'épuisement de threads (DoS) tout en fournissant
//! des métriques temps réel (requêtes traitées, actives, saturées).

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

#[derive(Clone, Copy, Debug)]
pub struct PoolMetrics {
    pub workers: usize,
    pub queue_capacity: usize,
    pub active: usize,
    pub total_requests: u64,
    pub rejected_requests: u64,
}

pub struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<SyncSender<Job>>,
    worker_count: usize,
    queue_capacity: usize,
    active: Arc<AtomicUsize>,
    total_requests: Arc<AtomicU64>,
    rejected_requests: Arc<AtomicU64>,
}

impl ThreadPool {
    pub fn new(worker_count: usize, queue_capacity: usize) -> Self {
        let worker_count = worker_count.clamp(1, 64);
        let queue_capacity = queue_capacity.max(worker_count * 4);
        let (sender, receiver) = mpsc::sync_channel::<Job>(queue_capacity);
        let receiver = Arc::new(Mutex::new(receiver));
        let active = Arc::new(AtomicUsize::new(0));
        let total_requests = Arc::new(AtomicU64::new(0));
        let rejected_requests = Arc::new(AtomicU64::new(0));

        let mut workers = Vec::with_capacity(worker_count);
        for id in 0..worker_count {
            let rx = Arc::clone(&receiver);
            let act = Arc::clone(&active);
            let handle = thread::Builder::new()
                .name(format!("mathix-worker-{id}"))
                .spawn(move || loop {
                    let msg = {
                        let guard = rx.lock().unwrap_or_else(|e| e.into_inner());
                        guard.recv()
                    };
                    match msg {
                        Ok(job) => {
                            act.fetch_add(1, Ordering::Relaxed);
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                            act.fetch_sub(1, Ordering::Relaxed);
                        }
                        Err(_) => break,
                    }
                })
                .expect("impossible de démarrer un worker HTTP");
            workers.push(handle);
        }

        Self {
            workers,
            sender: Some(sender),
            worker_count,
            queue_capacity,
            active,
            total_requests,
            rejected_requests,
        }
    }

    /// Soumet un travail avec valeur de contexte `T` : si la file est saturée,
    /// renvoie `Err(ctx)` pour permettre au serveur de répondre 503 immédiatement.
    pub fn try_dispatch<T, F>(&self, ctx: T, handler: F) -> Result<(), T>
    where
        T: Send + 'static,
        F: FnOnce(T) + Send + 'static,
    {
        let Some(tx) = self.sender.as_ref() else {
            self.rejected_requests.fetch_add(1, Ordering::Relaxed);
            return Err(ctx);
        };
        let slot = Arc::new(Mutex::new(Some(ctx)));
        let slot_for_job = Arc::clone(&slot);
        let job: Job = Box::new(move || {
            let item = slot_for_job
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take();
            if let Some(val) = item {
                handler(val);
            }
        });
        match tx.try_send(job) {
            Ok(()) => {
                self.total_requests.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                self.rejected_requests.fetch_add(1, Ordering::Relaxed);
                let recovered = slot
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take()
                    .expect("slot toujours présent après échec try_send");
                Err(recovered)
            }
        }
    }

    pub fn metrics(&self) -> PoolMetrics {
        PoolMetrics {
            workers: self.worker_count,
            queue_capacity: self.queue_capacity,
            active: self.active.load(Ordering::Relaxed),
            total_requests: self.total_requests.load(Ordering::Relaxed),
            rejected_requests: self.rejected_requests.load(Ordering::Relaxed),
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        self.sender.take();
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;

    #[test]
    fn executes_jobs_and_recovers_from_worker_panic() {
        let pool = ThreadPool::new(2, 8);
        let sum = Arc::new(AtomicUsize::new(0));

        // Un job qui panique ne doit pas tuer le worker
        let _ = pool.try_dispatch((), |_| panic!("test panic"));
        for i in 1..=6usize {
            let s = Arc::clone(&sum);
            pool.try_dispatch(i, move |v| {
                s.fetch_add(v, Ordering::SeqCst);
            })
            .expect("dispatch ok");
        }
        let m_before = pool.metrics();
        assert_eq!(m_before.workers, 2);
        assert_eq!(m_before.total_requests, 7);
        drop(pool);
        assert_eq!(sum.load(Ordering::SeqCst), 21);
    }

    #[test]
    fn returns_context_when_queue_is_saturated() {
        let pool = ThreadPool::new(1, 4);
        let gate = Arc::new(Barrier::new(2));
        let g1 = Arc::clone(&gate);
        pool.try_dispatch((), move |_| {
            g1.wait();
        })
        .expect("first job");

        // Remplit la file bornée (capacité 4) jusqu'à saturation
        let mut rejected = None;
        for i in 0..16usize {
            if let Err(v) = pool.try_dispatch(i, |_| {}) {
                rejected = Some(v);
                break;
            }
        }
        gate.wait();
        assert!(rejected.is_some(), "la saturation doit renvoyer le contexte");
        assert!(pool.metrics().rejected_requests >= 1);
    }
}
