//! One background sweep after the editor becomes idle at startup.
use cat_smf_editor::native_library::cleanup::{self, IDLE_DELAY};
use eframe::egui;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Sender},
    thread::{self, JoinHandle},
    time::Instant,
};

#[derive(Default)]
pub(super) struct Cleanup {
    cache: Option<PathBuf>,
    idle_since: Option<Instant>,
    input: bool,
    worker: Option<Worker>,
}

struct Worker {
    activity: Sender<bool>,
    thread: JoinHandle<()>,
    idle: bool,
}

impl Cleanup {
    pub(super) fn enable(&mut self, cache: PathBuf) {
        self.cache = Some(cache);
    }

    pub(super) fn observe_input(&mut self, ctx: &egui::Context) {
        if self.cache.is_none() && self.worker.is_none() {
            return;
        }
        self.input = ctx.input(|input| {
            !input.events.is_empty()
                || input.pointer.any_down()
                || input.viewport().close_requested()
        });
        if self.input {
            self.pause();
        }
    }

    pub(super) fn poll(&mut self, ctx: &egui::Context, ready: bool) {
        if self
            .worker
            .as_ref()
            .is_some_and(|worker| worker.thread.is_finished())
        {
            self.stop();
        }
        if self.cache.is_none() && self.worker.is_none() {
            return;
        }
        if self.input || !ready {
            self.pause();
            return;
        }
        let since = self.idle_since.get_or_insert_with(Instant::now);
        if let Some(wait) = IDLE_DELAY.checked_sub(since.elapsed()) {
            ctx.request_repaint_after(wait);
            return;
        }
        if let Some(worker) = &mut self.worker {
            worker.set_idle(true);
        } else if let Some(cache) = self.cache.take() {
            match Worker::start(cache) {
                Ok(worker) => self.worker = Some(worker),
                Err(error) => eprintln!("Could not start native cache cleanup: {error}"),
            }
        }
    }

    pub(super) fn pause(&mut self) {
        self.idle_since = None;
        if let Some(worker) = &mut self.worker {
            worker.set_idle(false);
        }
    }

    pub(super) fn stop(&mut self) {
        self.cache = None;
        if let Some(Worker {
            activity, thread, ..
        }) = self.worker.take()
        {
            drop(activity);
            let _ = thread.join();
        }
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Worker {
    fn start(cache: PathBuf) -> std::io::Result<Self> {
        let (activity, receiver) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("native-cache-cleanup".into())
            .spawn(move || {
                if let Err(error) = cleanup::background_priority() {
                    eprintln!("Could not set native cache cleanup priority: {error}");
                    return;
                }
                let mut idle = true;
                if let Err(error) =
                    cleanup::run(&cache, || cleanup::wait_for_idle(&receiver, &mut idle))
                {
                    eprintln!("Could not scan native cache: {error}");
                }
            })?;
        Ok(Self {
            activity,
            thread,
            idle: true,
        })
    }

    fn set_idle(&mut self, idle: bool) {
        if self.idle != idle {
            self.idle = idle;
            let _ = self.activity.send(idle);
        }
    }
}

#[cfg(test)]
mod tests;
