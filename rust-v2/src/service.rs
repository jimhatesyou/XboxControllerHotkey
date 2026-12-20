//! Background controller polling and Record That hotkey dispatch.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
        Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use crate::{controller::XInput, input::ShortcutDetector};

#[derive(Debug)]
pub enum ServiceEvent {
    Connected(u32),
    Disconnected,
    CaptureTriggered,
    Error(String),
}

pub struct ControllerService {
    events: Receiver<ServiceEvent>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl ControllerService {
    pub fn start(shortcut_controls: Vec<String>) -> Self {
        let (sender, events) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);

        let worker = thread::Builder::new()
            .name("xbox-controller-poll".into())
            .spawn(move || {
                let xinput = match XInput::load() {
                    Ok(xinput) => xinput,
                    Err(error) => {
                        let _ = sender.send(ServiceEvent::Error(error.to_string()));
                        return;
                    }
                };

                let mut shortcut = match ShortcutDetector::new(shortcut_controls) {
                    Ok(shortcut) => shortcut,
                    Err(error) => {
                        let _ = sender.send(ServiceEvent::Error(error.to_string()));
                        return;
                    }
                };

                let mut last_slot = None;
                while !worker_stop.load(Ordering::Relaxed) {
                    match xinput.first_connected() {
                        Some(state) => {
                            if last_slot != Some(state.user_index) {
                                let _ = sender.send(ServiceEvent::Connected(state.user_index));
                                last_slot = Some(state.user_index);
                            }

                            let controls = state.pressed_controls();
                            if shortcut.update(controls) {
                                crate::hotkey::trigger_record_that();
                                let _ = sender.send(ServiceEvent::CaptureTriggered);
                            }
                        }
                        None => {
                            if last_slot.take().is_some() {
                                let _ = sender.send(ServiceEvent::Disconnected);
                            }
                            shortcut.reset();
                        }
                    }

                    thread::sleep(Duration::from_millis(8));
                }
            })
            .expect("failed to start controller polling thread");

        Self {
            events,
            stop,
            worker: Some(worker),
        }
    }

    pub fn try_event(&self) -> Option<ServiceEvent> {
        self.events.try_recv().ok()
    }
}

impl Drop for ControllerService {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
