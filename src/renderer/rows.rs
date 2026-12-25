//! A BUFFER WRITTEN BY SEVERAL CORES AT ONCE (2026-12-25, docs/design/concurrency-roadmap.md step 3).
//!
//! A list with a row for every far tree, or every far home, is worked out again each picture and has megabytes. Built the usual
//! way it costs three times: worked out row after row by one thread, into memory that has to be fetched for it, then copied
//! into the memory the graphics card reads. Here the row goes straight into that memory, and each core writes a piece of it.
//!
//! A piece's rows are written in their order and in small handfuls, never read back: that memory is slow to read, and made to be
//! filled from front to back.

use std::marker::PhantomData;
use std::sync::Mutex;

use humanity_core::cores;

use super::Renderer;

/// Rows put together before they are written, bytes: a few lines of the processor's own memory.
const HANDFUL: usize = 1536;

/// A piece of the buffer on its way to the core that writes it. wgpu says itself that such a slice may go to another thread as
/// `&mut` may, yet writes that down only for things of a known size (its `WriteOnly`), which a slice is not.
struct Piece<'a>(wgpu::WriteOnly<'a, [u8]>);

// SAFETY: a `WriteOnly` is the only way to the bytes it points to, like `&mut [u8]`, which may be sent; bytes belong to no thread.
// The memory behind it is the card's upload memory, mapped for the whole program, not for one thread.
unsafe impl Send for Piece<'_> {}

/// One piece of a buffer being written, row after row, from its start.
pub struct Rows<'a, T> {
    left: Option<wgpu::WriteOnly<'a, [u8]>>,
    handful: [u8; HANDFUL],
    /// Bytes of the handful in use.
    held: usize,
    row: PhantomData<T>,
}

impl<'a, T: bytemuck::Pod> Rows<'a, T> {
    fn new(piece: wgpu::WriteOnly<'a, [u8]>) -> Self {
        Rows { left: Some(piece), handful: [0; HANDFUL], held: 0, row: PhantomData }
    }

    #[inline]
    pub fn push(&mut self, row: T) {
        let bytes = bytemuck::bytes_of(&row);
        if self.held + bytes.len() > HANDFUL {
            self.put_down();
        }
        self.handful[self.held..self.held + bytes.len()].copy_from_slice(bytes);
        self.held += bytes.len();
    }

    fn put_down(&mut self) {
        let Some(left) = self.left.take() else { return };
        let (mut here, after) = left.split_at(self.held);
        here.copy_from_slice(&self.handful[..self.held]);
        self.left = Some(after);
        self.held = 0;
    }

    /// Everything is written, and it filled the piece: a row too few would leave the card whatever lay there.
    fn end(mut self) {
        self.put_down();
        assert_eq!(self.left.map_or(0, |l| l.len()), 0, "bytes of a piece nobody wrote");
    }
}

/// Fill `all`, a row of `T`s, in the pieces `cuts` marks (the first rows of each and the row's end, from 0): `work` writes piece `k`,
/// `cuts[k + 1] - cuts[k]` rows, on whichever thread takes it.
pub fn write_pieces<T: bytemuck::Pod>(all: wgpu::WriteOnly<'_, [u8]>, cuts: &[usize], hands: usize, work: &(impl Fn(usize, &mut Rows<'_, T>) + Sync)) {
    assert!(cuts.first().is_none_or(|c| *c == 0), "the first piece starts at the first row");
    let mut left = Some(all);
    let pieces: Vec<Mutex<Option<Piece<'_>>>> = cuts
        .windows(2)
        .map(|w| {
            let (piece, after) = left.take().expect("put back below").split_at((w[1] - w[0]) * std::mem::size_of::<T>());
            left = Some(after);
            Mutex::new(Some(Piece(piece)))
        })
        .collect();
    cores::share(pieces.len(), hands, &|k| {
        let piece = pieces[k].lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(Piece(piece)) = piece {
            let mut rows = Rows::new(piece);
            work(k, &mut rows);
            rows.end();
        }
    });
}

impl Renderer {
    /// Write rows into `buffer` from its start, in pieces, before the next submit (`write_pieces`).
    pub fn write_rows<T: bytemuck::Pod>(&self, buffer: &wgpu::Buffer, cuts: &[usize], work: &(impl Fn(usize, &mut Rows<'_, T>) + Sync)) {
        let bytes = cuts.last().map_or(0, |n| n * std::mem::size_of::<T>()) as u64;
        let Some(size) = wgpu::BufferSize::new(bytes) else { return };
        if let Some(mut to) = self.queue.fill(buffer, size) {
            write_pieces(to.slice(..), cuts, if cores::off(4) { 1 } else { cores::hands() }, work);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Row = [f32; 12];

    fn row(i: usize) -> Row {
        std::array::from_fn(|n| (i * 12 + n) as f32 * 0.25)
    }

    fn written(cuts: &[usize], hands: usize) -> Vec<u8> {
        let mut to = vec![0xAA_u8; cuts.last().copied().unwrap_or(0) * std::mem::size_of::<Row>()];
        write_pieces::<Row>(wgpu::WriteOnly::from_mut(&mut to[..]), cuts, hands, &|k, rows| (cuts[k]..cuts[k + 1]).for_each(|i| rows.push(row(i))));
        to
    }

    /// Wherever it is cut and however many write it, the buffer holds what one thread writes from front to back.
    #[test]
    fn any_cuts_and_any_hands_write_the_same_bytes() {
        let whole: Vec<Row> = (0..5000).map(row).collect();
        for cuts in [vec![0, 5000], vec![0, 1, 5000], vec![0, 0, 31, 32, 33, 2500, 2500, 4999, 5000], vec![0, 1250, 2500, 3750, 5000]] {
            for hands in [1, 2, 5] {
                assert!(written(&cuts, hands) == bytemuck::cast_slice::<Row, u8>(&whole), "cut at {cuts:?}, {hands} hands");
            }
        }
        assert!(written(&[0], 5).is_empty() && written(&[], 5).is_empty(), "nothing to write is nothing");
    }

    /// A piece with a row too few is a mistake said aloud, not old bytes on the card.
    #[test]
    #[should_panic(expected = "bytes of a piece nobody wrote")]
    fn a_missing_row_is_said() {
        let mut to = vec![0_u8; 3 * std::mem::size_of::<Row>()];
        write_pieces::<Row>(wgpu::WriteOnly::from_mut(&mut to[..]), &[0, 3], 1, &|_, rows| (0..2).for_each(|i| rows.push(row(i))));
    }
}
