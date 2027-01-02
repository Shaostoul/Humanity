//! Finished pictures are tidied up beside the game, not in the middle of it (2027-01-02).
//!
//! WHY. Each pass keeps a list of every buffer and picture it uses until the card has drawn it, and wgpu takes those lists apart at the
//! next `poll` or submit: on the main thread, as long as the list of ALL buffers and pictures there are, once for each of a frame's
//! twenty to thirty passes. In a fresh game that was 6 % of the main thread's time in home 1, and more the more there is ("can be _very_
//! expensive", wgpu-core 30, device/life.rs).
//!
//! HOW. A thread of its own asks wgpu a few hundred times a second whether anything has finished, so that the lists are taken apart
//! there and the main thread finds none left. It only asks: what is drawn, and in what order, is not its business. What is called when
//! a buffer can be read (`map_async`) may now be called there too; wgpu asks for that to be allowed of every such function.
//!
//! With one core only, or measuring (`cores::off(16)`), it asks nothing and all is as it was.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// How long it waits between two questions. A picture takes 30 ms and more, so the lists of one are gone well before the next submit.
const EVERY: Duration = Duration::from_millis(3);

/// The thread that tidies up; it ends with this.
pub struct Tidy {
    end: Arc<AtomicBool>,
}

impl Tidy {
    pub fn new(device: &wgpu::Device) -> Self {
        let end = Arc::new(AtomicBool::new(false));
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (end, device) = (end.clone(), device.clone());
            let run = move || {
                while !end.load(Ordering::Relaxed) {
                    std::thread::sleep(EVERY);
                    if !humanity_core::cores::one_core() && !humanity_core::cores::off(16) {
                        // A lost card is told to whoever draws next.
                        let _ = device.poll(wgpu::PollType::Poll);
                    }
                }
            };
            if let Err(e) = std::thread::Builder::new().name("card tidy".into()).spawn(run) {
                log::warn!("[Renderer] no thread to tidy up after finished pictures, the main one does it: {e}");
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = device;
        Self { end }
    }
}

impl Drop for Tidy {
    fn drop(&mut self) {
        self.end.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WHAT THE CARD HAS FINISHED IS TOLD WITH NOBODY ASKING: a buffer asked for is ready without a poll or a submit of ours, and no
    /// longer once the thread has ended.
    #[test]
    fn a_finished_copy_is_noticed_beside_the_game() {
        let (device, queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
        let asked = |device: &wgpu::Device| {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: 16,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&buffer, 0, &[7; 16]);
            queue.submit([]);
            let told = Arc::new(AtomicBool::new(false));
            let t = told.clone();
            buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| t.store(r.is_ok(), Ordering::SeqCst));
            let waited = std::time::Instant::now();
            while !told.load(Ordering::SeqCst) && waited.elapsed() < Duration::from_millis(600) {
                std::thread::sleep(Duration::from_millis(5));
            }
            told.load(Ordering::SeqCst)
        };
        let tidy = Tidy::new(&device);
        assert!(asked(&device), "the thread asks for us");
        drop(tidy);
        std::thread::sleep(Duration::from_millis(100));
        assert!(!asked(&device), "with the thread gone nobody does: else this test would pass without it");
    }
}
