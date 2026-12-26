//! The frame's queue (renderer/hand_in.rs) against the bare one, on a real wgpu device with no card behind
//! it: wgpu's own `noop` backend checks, orders and runs the copies exactly as it would for a card, so
//! this needs no GPU and runs on GitHub. (Its `Device::noop` makes an instance of that backend only, and
//! touches no driver: not one of the devices tests/gpu_test_gate_lint.rs holds to one helper.)

use super::*;

/// The size of each of the made-up frame's buffers, bytes.
const SIZE: u64 = 256;
/// How many of them there are.
const BUFFERS: usize = 5;

/// One thing a made-up frame does.
#[derive(Clone, Debug)]
enum Step {
    /// Write these bytes into a buffer at a place, the frame's way.
    Write(usize, u64, Vec<u8>),
    /// A pass: copy pieces between buffers (from, place, to, place, length), which is what stands here
    /// for drawing with the numbers in one buffer and leaving the picture in another.
    Pass(Vec<(usize, u64, usize, u64, u64)>),
    /// Something that needs the bare queue: a write past the frame's.
    Bare(usize, u64, Vec<u8>),
    /// A whole submit past the frame's: a pass nobody has moved over.
    BarePass(Vec<(usize, u64, usize, u64, u64)>),
    /// Rows several cores wrote, from a buffer's start (`FrameQueue::fill`).
    Fill(usize, Vec<u8>),
    /// A pass that comes finished, in two lists (`FrameQueue::hand_in_finished`).
    Finished([Vec<(usize, u64, usize, u64, u64)>; 2]),
}

/// A small number source, so a failing case can be named and comes back.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }
    /// A place and a length in a buffer, both multiples of four (wgpu asks for that).
    fn piece(&mut self) -> (u64, u64) {
        let at = self.below(SIZE / 4) * 4;
        let len = (self.below((SIZE - at) / 4) + 1) * 4;
        // Half of them short, as a poke into a camera is.
        (at, if self.below(2) == 0 { len.min(16) } else { len })
    }
    fn write(&mut self) -> (usize, u64, Vec<u8>) {
        let (at, len) = self.piece();
        (self.below(BUFFERS as u64) as usize, at, (0..len).map(|_| self.below(256) as u8).collect())
    }
    fn pass(&mut self) -> Vec<(usize, u64, usize, u64, u64)> {
        (0..1 + self.below(4))
            .map(|_| {
                let from = self.below(BUFFERS as u64) as usize;
                // Into another buffer: wgpu copies from one buffer to itself for nobody.
                let to = (from + 1 + self.below(BUFFERS as u64 - 1) as usize) % BUFFERS;
                let ((a, la), (b, lb)) = (self.piece(), self.piece());
                (from, a, to, b, la.min(lb))
            })
            .collect()
    }
    fn frame(&mut self) -> Vec<Step> {
        (0..5 + self.below(40))
            .map(|_| match self.below(20) {
                0 => {
                    let (b, at, bytes) = self.write();
                    Step::Bare(b, at, bytes)
                }
                1 => Step::BarePass(self.pass()),
                2..=6 => Step::Pass(self.pass()),
                7 => Step::Finished([self.pass(), self.pass()]),
                8 | 9 => {
                    let (b, _, bytes) = self.write();
                    Step::Fill(b, bytes)
                }
                _ => {
                    let (b, at, bytes) = self.write();
                    Step::Write(b, at, bytes)
                }
            })
            .collect()
    }
}

fn no_card() -> (wgpu::Device, wgpu::Queue) {
    wgpu::Device::noop(&wgpu::DeviceDescriptor::default())
}

fn buffers(device: &wgpu::Device) -> Vec<wgpu::Buffer> {
    (0..BUFFERS)
        .map(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("made-up"),
                size: SIZE,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            })
        })
        .collect()
}

fn recorded(device: &wgpu::Device, bufs: &[wgpu::Buffer], copies: &[(usize, u64, usize, u64, u64)]) -> wgpu::CommandEncoder {
    let mut enc = device.create_command_encoder(&Default::default());
    for &(from, a, to, b, len) in copies {
        enc.copy_buffer_to_buffer(&bufs[from], a, &bufs[to], b, len);
    }
    enc
}

/// What only the frame's queue has a way of its own for: with the bare one it is a write and a submit like any other.
trait Own: TakesWork {
    fn rows(&self, buffer: &wgpu::Buffer, bytes: &[u8]);
    fn finished(&self, lists: Vec<wgpu::CommandBuffer>);
}

impl Own for wgpu::Queue {
    fn rows(&self, buffer: &wgpu::Buffer, bytes: &[u8]) {
        wgpu::Queue::write_buffer(self, buffer, 0, bytes);
    }
    fn finished(&self, lists: Vec<wgpu::CommandBuffer>) {
        self.submit(lists);
    }
}

impl Own for FrameQueue {
    fn rows(&self, buffer: &wgpu::Buffer, bytes: &[u8]) {
        let size = wgpu::BufferSize::new(bytes.len() as u64).expect("some bytes");
        self.fill(buffer, size).expect("room for them").slice(..).copy_from_slice(bytes);
    }
    fn finished(&self, lists: Vec<wgpu::CommandBuffer>) {
        self.hand_in_finished(lists);
    }
}

/// Play a frame into `queue`, whichever kind it is; `bare` reaches its bare queue, as a pass not moved over does.
fn play<'q, Q: Own>(device: &wgpu::Device, queue: &'q Q, bare: impl Fn(&'q Q) -> &'q wgpu::Queue, bufs: &[wgpu::Buffer], frame: &[Step]) {
    for step in frame {
        match step {
            Step::Write(b, at, bytes) => queue.write_buffer(&bufs[*b], *at, bytes),
            Step::Pass(copies) => queue.hand_in(recorded(device, bufs, copies)),
            Step::Bare(b, at, bytes) => bare(queue).write_buffer(&bufs[*b], *at, bytes),
            Step::BarePass(copies) => {
                let q = bare(queue);
                q.submit(Some(recorded(device, bufs, copies).finish()));
            }
            Step::Fill(b, bytes) => queue.rows(&bufs[*b], bytes),
            Step::Finished(lists) => queue.finished(lists.iter().map(|copies| recorded(device, bufs, copies).finish()).collect()),
        }
    }
}

fn copy(now: &mut [Vec<u8>], copies: &[(usize, u64, usize, u64, u64)]) {
    for &(from, a, to, b, len) in copies {
        let piece = now[from][a as usize..(a + len) as usize].to_vec();
        now[to][b as usize..(b + len) as usize].copy_from_slice(&piece);
    }
}

/// What a frame leaves in the buffers, by the plain meaning of its steps: one after another.
fn meant(before: &[Vec<u8>], frame: &[Step]) -> Vec<Vec<u8>> {
    let mut now = before.to_vec();
    for step in frame {
        match step {
            Step::Fill(b, bytes) => now[*b][..bytes.len()].copy_from_slice(bytes),
            Step::Write(b, at, bytes) | Step::Bare(b, at, bytes) => now[*b][*at as usize..][..bytes.len()].copy_from_slice(bytes),
            Step::Pass(copies) | Step::BarePass(copies) => copy(&mut now, copies),
            Step::Finished(lists) => lists.iter().for_each(|copies| copy(&mut now, copies)),
        }
    }
    now
}

/// The buffers' bytes, read back from the device.
fn read(device: &wgpu::Device, queue: &wgpu::Queue, bufs: &[wgpu::Buffer]) -> Vec<Vec<u8>> {
    bufs.iter()
        .map(|b| {
            let out = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("read back"),
                size: SIZE,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = device.create_command_encoder(&Default::default());
            enc.copy_buffer_to_buffer(b, 0, &out, 0, SIZE);
            queue.submit(Some(enc.finish()));
            out.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
            let bytes = out.slice(..).get_mapped_range().expect("mapped").to_vec();
            bytes
        })
        .collect()
}

/// THE SAME FRAME, THE SAME BYTES. Hundreds of made-up frames of writes, pokes, rows, passes and things done past
/// the frame's queue, one after another through the bare queue (the old way) and through the frame's, on
/// the same kind of device: after each, every buffer holds what the steps mean, one after another.
#[test]
fn a_frame_handed_in_together_leaves_the_same_bytes_as_one_pass_at_a_time() {
    let mut d = Dice(0x1234_5678_9ABC_DEF1);
    let (old_dev, old) = no_card();
    let (new_dev, bare) = no_card();
    let new = FrameQueue::new(&new_dev, bare);
    let (old_bufs, new_bufs) = (buffers(&old_dev), buffers(&new_dev));
    let mut now = vec![vec![0u8; SIZE as usize]; BUFFERS];
    let mut most_waiting = 0;
    for case in 0..300 {
        let frame = d.frame();
        let want = meant(&now, &frame);
        play(&old_dev, &old, |q| q, &old_bufs, &frame);
        assert_eq!(read(&old_dev, &old, &old_bufs), want, "frame {case}, the old way: {frame:?}");
        play(&new_dev, &new, |q| &**q, &new_bufs, &frame);
        most_waiting = most_waiting.max(new.waiting());
        assert_eq!(read(&new_dev, &new, &new_bufs), want, "frame {case}, handed in together: {frame:?}");
        now = want;
    }
    assert!(most_waiting >= 5, "never more than {most_waiting} passes went in together: the test looked at too little");
}

/// A pass reads the numbers written for it, not the ones written for the next: three passes that share one
/// buffer of numbers, sent in one submit. (Three plain writes and one submit would give all three the last.)
#[test]
fn each_pass_reads_its_own_numbers_out_of_the_shared_buffer() {
    let (dev, bare) = no_card();
    let q = FrameQueue::new(&dev, bare);
    let bufs = buffers(&dev);
    for (i, to) in [1usize, 2, 3].into_iter().enumerate() {
        q.write_buffer(&bufs[0], 0, &[10 * (i as u8 + 1); 64]);
        q.write_buffer(&bufs[0], 16, &[i as u8 + 1; 4]); // a poke into what was just written
        q.hand_in(recorded(&dev, &bufs, &[(0, 0, to, 0, 64)]));
    }
    assert_eq!(q.waiting(), 3, "nothing has gone to the card yet");
    let got = read(&dev, &q, &bufs);
    for (i, to) in [1usize, 2, 3].into_iter().enumerate() {
        let mut want = [10 * (i as u8 + 1); 64];
        want[16..20].fill(i as u8 + 1);
        assert_eq!(got[to][..64], want, "pass {i}");
    }
}

/// Pokes go into the write they fall in: the camera written whole and twenty numbers poked into it are one
/// copy, and a poke that sticks out, or falls in a write another has gone over since, is one of its own.
#[test]
fn a_poke_joins_the_write_it_falls_in_and_no_other() {
    let (dev, bare) = no_card();
    let q = FrameQueue::new(&dev, bare);
    let bufs = buffers(&dev);
    q.write_buffer(&bufs[0], 0, &[1; 128]);
    for i in 0..20 {
        q.write_buffer(&bufs[0], i * 4, &[2; 4]);
    }
    assert_eq!(q.lock().writes.len(), 1, "twenty pokes, one write");
    q.write_buffer(&bufs[1], 0, &[3; 4]);
    q.write_buffer(&bufs[0], 120, &[4; 16]);
    assert_eq!(q.lock().writes.len(), 3, "another buffer, and one that sticks out by eight bytes");
    // Inside the first, but the third has gone over those bytes since: joining the first would lose it.
    q.write_buffer(&bufs[0], 116, &[5; 8]);
    assert_eq!(q.lock().writes.len(), 4);
    let got = read(&dev, &q, &bufs);
    assert_eq!(got[0][112..140], [[1u8; 4], [5; 4], [5; 4], [4; 4], [4; 4], [4; 4], [0; 4]].concat());
}

/// More numbers than there is room for: the frame goes in two submits, in order, and the next one has room.
/// A write too large to hold goes straight through, after what came before it.
#[test]
fn a_frame_too_large_for_the_buffer_still_comes_out_in_order() {
    let (dev, bare) = no_card();
    let q = FrameQueue::new(&dev, bare);
    let make = |size: u64, usage| dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
    let both = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    let (numbers, out) = (make(FIRST_ROOM, both), make(3 * SIZE, both));
    for i in 0..3u8 {
        q.write_buffer(&numbers, 0, &vec![i + 1; FIRST_ROOM as usize]);
        let mut enc = dev.create_command_encoder(&Default::default());
        enc.copy_buffer_to_buffer(&numbers, 0, &out, i as u64 * SIZE, SIZE);
        q.hand_in(enc);
    }
    assert!(q.lock().room() > FIRST_ROOM, "it grew");
    let got = read_one(&dev, &q, &out, 3 * SIZE);
    for i in 0..3u8 {
        assert!(got[i as usize * SIZE as usize..][..SIZE as usize].iter().all(|&b| b == i + 1), "pass {i} read its own numbers");
    }
    let (huge, small) = (make(LARGE as u64 + 4, both), make(SIZE, both));
    q.write_buffer(&huge, 0, &[1; 4]);
    q.write_buffer(&huge, 0, &vec![2; LARGE + 4]);
    q.write_buffer(&huge, 4, &[3; 4]);
    let mut enc = dev.create_command_encoder(&Default::default());
    enc.copy_buffer_to_buffer(&huge, 0, &small, 0, SIZE);
    q.hand_in(enc);
    assert_eq!(read_one(&dev, &q, &small, SIZE)[..12], [2, 2, 2, 2, 3, 3, 3, 3, 2, 2, 2, 2]);
}

fn read_one(device: &wgpu::Device, queue: &wgpu::Queue, from: &wgpu::Buffer, size: u64) -> Vec<u8> {
    let out = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("read back"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_buffer_to_buffer(from, 0, &out, 0, size);
    queue.submit(Some(enc.finish()));
    out.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let bytes = out.slice(..).get_mapped_range().expect("mapped").to_vec();
    bytes
}

/// A PASS THAT ASKS FOR ITS OWN ANSWER (the eye's reading of the light) gets it whenever it is sent: the
/// question rides in the encoder (`map_buffer_on_submit`), so the buffer is not mapped while the pass still
/// waits. A `map_async` on the buffer there would come before the submit, which wgpu then refuses.
#[test]
fn a_pass_that_asks_for_its_own_answer_gets_it_once_it_is_sent() {
    use std::sync::atomic::{AtomicU8, Ordering};
    fn asked(dev: &wgpu::Device, q: &impl TakesWork) -> (wgpu::Buffer, Arc<AtomicU8>) {
        let bufs = buffers(dev);
        let out = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("an answer"),
            size: SIZE,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        q.write_buffer(&bufs[0], 0, &[9; SIZE as usize]);
        let mut enc = dev.create_command_encoder(&Default::default());
        enc.copy_buffer_to_buffer(&bufs[0], 0, &out, 0, SIZE);
        let come = Arc::new(AtomicU8::new(0));
        let tell = come.clone();
        enc.map_buffer_on_submit(&out, wgpu::MapMode::Read, .., move |r| tell.store(if r.is_ok() { 1 } else { 2 }, Ordering::Release));
        q.hand_in(enc);
        // Another pass after it, with other numbers in the same buffer.
        q.write_buffer(&bufs[0], 0, &[4; SIZE as usize]);
        q.hand_in(recorded(dev, &bufs, &[(0, 0, 1, 0, SIZE)]));
        (out, come)
    }
    let answer = |dev: &wgpu::Device, out: &wgpu::Buffer, come: &AtomicU8| {
        let _ = dev.poll(wgpu::PollType::wait_indefinitely());
        assert_eq!(come.load(Ordering::Acquire), 1, "the answer came");
        let bytes = out.slice(..).get_mapped_range().expect("mapped").to_vec();
        assert!(bytes.iter().all(|&b| b == 9), "with the numbers its own pass read");
    };
    // The old way, one submit a pass.
    let (dev, bare) = no_card();
    let (out, come) = asked(&dev, &bare);
    answer(&dev, &out, &come);
    // Handed in together.
    let (dev, bare) = no_card();
    let q = FrameQueue::new(&dev, bare);
    let (out, come) = asked(&dev, &q);
    let _ = dev.poll(wgpu::PollType::wait_indefinitely());
    assert_eq!((q.waiting(), come.load(Ordering::Acquire)), (2, 0), "both passes wait, and nothing has been answered");
    q.flush();
    answer(&dev, &out, &come);
}

/// Two handles to one queue (the app's slot and the renderer it holds) keep one order.
#[test]
fn what_is_given_to_one_handle_is_in_order_with_the_other() {
    let (dev, bare) = no_card();
    let a = FrameQueue::new(&dev, bare.clone());
    let mut b = FrameQueue::new(&dev, bare);
    let bufs = buffers(&dev);
    b.write_buffer(&bufs[2], 0, &[7; 16]);
    b.join(&a);
    a.write_buffer(&bufs[0], 0, &[1; 16]);
    b.hand_in(recorded(&dev, &bufs, &[(0, 0, 1, 0, 16)]));
    b.write_buffer(&bufs[0], 0, &[2; 16]);
    let got = read(&dev, &a, &bufs);
    assert_eq!((got[1][0], got[0][0]), (1, 2));
    assert_eq!(got[2][0], 7, "what it was given before it joined");
}
