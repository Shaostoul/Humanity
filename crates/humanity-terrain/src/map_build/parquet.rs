//! A PARQUET COLUMN READER, as small as Overture's buildings need (`overture`, 2026-12-27): one column
//! chunk of flat, optional values (a row has one or none), in zstd pages of the first version, plain or
//! through a dictionary. Written from the Parquet format's own description (github.com/apache/parquet-format).
//! Anything else is an error that names it, never a guess: a later release that writes its files another
//! way is refused here, not read wrong. The bytes came from the network: every length is checked.

use std::collections::HashMap;
use std::io::Read;
use std::rc::Rc;

/// The largest page taken, unpacked (Overture's are about 1 MB).
const MAX_PAGE: u64 = 256 << 20;

/// How a column's values are stored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Bool,
    Int32,
    Double,
    Bytes,
}

/// One value: a number (a boolean as 0 or 1), or bytes.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Num(f64),
    Bytes(Rc<[u8]>),
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn varint(&mut self) -> Option<u64> {
        let mut v = 0;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            v |= ((b & 127) as u64) << shift;
            if b & 128 == 0 {
                return Some(v);
            }
        }
        None
    }

    /// A struct of Thrift's compact protocol: its whole numbers and those of the structs in it, by
    /// (the struct's field, the number's own field); the outer struct is 0.
    fn numbers(&mut self, parent: i64, depth: u8, out: &mut HashMap<(i64, i64), i64>) -> Option<()> {
        let signed = |v: u64| (v >> 1) as i64 ^ -((v & 1) as i64);
        let mut id = 0i64;
        loop {
            let head = self.byte()?;
            if head == 0 {
                return Some(());
            }
            id = if head >> 4 == 0 { signed(self.varint()?) } else { id.wrapping_add((head >> 4) as i64) };
            match head & 15 {
                1 | 2 => {}
                3 => {
                    self.byte()?;
                }
                4..=6 => {
                    let v = signed(self.varint()?);
                    if depth <= 1 {
                        out.insert((parent, id), v);
                    }
                }
                7 => {
                    self.take(8)?;
                }
                8 => {
                    let n = usize::try_from(self.varint()?).ok()?;
                    self.take(n)?;
                }
                12 if depth < 8 => self.numbers(id, depth + 1, out)?,
                _ => return None,
            }
        }
    }
}

/// `n` numbers of `width` bits, as runs of one value and packed groups of eight.
fn hybrid(b: &[u8], width: usize, n: usize) -> Option<Vec<u32>> {
    let mut r = Reader { b, at: 0 };
    let mut out = Vec::new();
    while out.len() < n {
        let head = r.varint()?;
        let count = usize::try_from(head >> 1).ok()?;
        let left = n - out.len();
        if head & 1 == 1 {
            let bits = r.take(count.checked_mul(width)?)?;
            for i in 0..count.checked_mul(8)?.min(left) {
                out.push((0..width).map(|k| i * width + k).enumerate().map(|(k, bit)| ((bits[bit / 8] >> (bit % 8) & 1) as u32) << k).sum());
            }
        } else {
            let v = r.take(width.div_ceil(8))?.iter().rev().fold(0u32, |v, b| v << 8 | *b as u32);
            out.extend(std::iter::repeat_n(v, count.min(left)));
        }
    }
    Some(out)
}

/// `n` values one after the other.
fn plain(b: &[u8], kind: Kind, n: usize) -> Option<Vec<Value>> {
    let mut r = Reader { b, at: 0 };
    if kind == Kind::Bool {
        let bits = r.take(n.div_ceil(8))?;
        return Some((0..n).map(|i| Value::Num((bits[i / 8] >> (i % 8) & 1) as f64)).collect());
    }
    let mut out = Vec::new();
    for _ in 0..n {
        out.push(match kind {
            Kind::Bool | Kind::Int32 => Value::Num(r.u32()? as i32 as f64),
            Kind::Double => Value::Num(f64::from_le_bytes(r.take(8)?.try_into().ok()?)),
            Kind::Bytes => {
                let n = r.u32()?;
                Value::Bytes(r.take(n as usize)?.into())
            }
        });
    }
    Some(out)
}

/// One column chunk's `rows` values, `None` where a row has none.
pub fn column(chunk: &[u8], kind: Kind, rows: usize) -> Result<Vec<Option<Value>>, String> {
    let short = || "a page cut short".to_string();
    let (mut out, mut dictionary) = (Vec::new(), Vec::new());
    let mut r = Reader { b: chunk, at: 0 };
    while r.at < chunk.len() {
        let mut head = HashMap::new();
        r.numbers(0, 0, &mut head).ok_or("a page with no readable header")?;
        let get = |a: i64, b: i64| head.get(&(a, b)).copied().unwrap_or(-1);
        let size = |v: i64| usize::try_from(v).map_err(|_| "a page of no size".to_string());
        let packed = r.take(size(get(0, 3))?).ok_or_else(short)?;
        let mut page = Vec::new();
        let unpack = ruzstd::decoding::StreamingDecoder::new(packed).map_err(|e| format!("a page that is not zstd: {e}"))?;
        unpack.take(MAX_PAGE).read_to_end(&mut page).map_err(|e| format!("a page that does not unpack: {e}"))?;
        if page.len() != size(get(0, 2))? {
            return Err(format!("a page of {} bytes that says {}", page.len(), get(0, 2)));
        }
        match get(0, 1) {
            // The dictionary.
            2 => dictionary = plain(&page, kind, size(get(7, 1))?).ok_or_else(short)?,
            // A page of values: which rows have one, then those values.
            0 if get(5, 3) == 3 => {
                let n = size(get(5, 1))?;
                if n > rows - out.len() {
                    return Err(format!("{n} more values than {rows} rows have room for"));
                }
                let mut p = Reader { b: &page, at: 0 };
                let len = p.u32().ok_or_else(short)?;
                let there = p.take(len as usize).and_then(|b| hybrid(b, 1, n)).ok_or_else(short)?;
                let (count, rest) = (there.iter().filter(|v| **v == 1).count(), &page[p.at..]);
                let values = match get(5, 2) {
                    0 => plain(rest, kind, count).ok_or_else(short)?,
                    2 | 8 => {
                        let width = *rest.first().ok_or_else(short)? as usize;
                        if width > 32 {
                            return Err(format!("a page with {width}-bit dictionary numbers"));
                        }
                        let at = hybrid(&rest[1..], width, count).ok_or_else(short)?;
                        at.into_iter().map(|i| dictionary.get(i as usize).cloned()).collect::<Option<_>>().ok_or("a value that is not in its dictionary")?
                    }
                    other => return Err(format!("a page in encoding {other}")),
                };
                let mut values = values.into_iter();
                out.extend(there.iter().map(|v| if *v == 1 { values.next() } else { None }));
            }
            other => return Err(format!("a page of type {other}")),
        }
    }
    if out.len() != rows {
        return Err(format!("{} values for {rows} rows", out.len()));
    }
    Ok(out)
}

/// Writing the same form, for the tests: one dictionary page and one page of its numbers, or one plain page.
#[cfg(test)]
pub(super) mod write {
    use super::{Kind, Value};

    fn varint(mut v: u64) -> Vec<u8> {
        let mut out = Vec::new();
        while v > 127 {
            out.push(v as u8 | 128);
            v >>= 7;
        }
        out.push(v as u8);
        out
    }

    /// A struct of whole numbers and structs, from (field, its bytes with the type in front).
    fn structure(fields: &[(u8, u8, Vec<u8>)]) -> Vec<u8> {
        let (mut out, mut last) = (Vec::new(), 0);
        for (id, kind, body) in fields {
            out.push((id - last) << 4 | kind);
            out.extend(body);
            last = *id;
        }
        out.push(0);
        out
    }

    fn int(v: usize) -> Vec<u8> {
        varint(v as u64 * 2)
    }

    fn page(kind: usize, raw: &[u8], about: (u8, Vec<u8>)) -> Vec<u8> {
        let packed = ruzstd::encoding::compress_to_vec(raw, ruzstd::encoding::CompressionLevel::Fastest);
        let mut out = structure(&[(1, 5, int(kind)), (2, 5, int(raw.len())), (3, 5, int(packed.len())), (about.0, 12, about.1)]);
        out.extend(packed);
        out
    }

    fn plain(values: &[&Value], kind: Kind) -> Vec<u8> {
        if kind == Kind::Bool {
            return values.chunks(8).map(|c| c.iter().enumerate().map(|(i, v)| ((**v == Value::Num(1.0)) as u8) << i).sum()).collect();
        }
        let mut out = Vec::new();
        for v in values {
            match (v, kind) {
                (Value::Bytes(b), _) => {
                    out.extend((b.len() as u32).to_le_bytes());
                    out.extend(b.iter());
                }
                (Value::Num(n), Kind::Double) => out.extend(n.to_le_bytes()),
                (Value::Num(n), _) => out.extend((*n as i32).to_le_bytes()),
            }
        }
        out
    }

    pub fn column(values: &[Option<Value>], kind: Kind, through_dictionary: bool) -> Vec<u8> {
        // Which rows have a value: packed bits, in groups of eight.
        let groups = values.len().div_ceil(8);
        let mut there = varint((groups as u64) << 1 | 1);
        there.extend((0..groups).map(|g| (0..8).map(|i| (values.get(g * 8 + i).is_some_and(|v| v.is_some()) as u8) << i).sum::<u8>()));
        let mut raw = (there.len() as u32).to_le_bytes().to_vec();
        raw.extend(there);
        let some: Vec<&Value> = values.iter().flatten().collect();
        let mut out = Vec::new();
        if through_dictionary {
            let mut dictionary: Vec<&Value> = Vec::new();
            raw.push(9); // nine bits a number: a run of one each, over two bytes
            for v in &some {
                let at = dictionary.iter().position(|d| d == v).unwrap_or_else(|| {
                    dictionary.push(v);
                    dictionary.len() - 1
                });
                raw.extend([2, at as u8, (at >> 8) as u8]);
            }
            out.extend(page(2, &plain(&dictionary, kind), (7, structure(&[(1, 5, int(dictionary.len())), (2, 5, int(0))]))));
        } else {
            raw.extend(plain(&some, kind));
        }
        out.extend(page(0, &raw, (5, structure(&[(1, 5, int(values.len())), (2, 5, int(if through_dictionary { 8 } else { 0 })), (3, 5, int(3)), (4, 5, int(3))]))));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Option<Value> {
        Some(Value::Bytes(s.as_bytes().into()))
    }

    /// Every kind of value, with rows that have none, plain and through a dictionary.
    #[test]
    fn columns_come_back_as_they_were_written() {
        let num = |v: f64| Some(Value::Num(v));
        let all = [
            (Kind::Bytes, vec![text("a"), None, text("house"), text("a"), None, text(""), text("b"), text("c"), text("a")]),
            (Kind::Double, vec![num(3.5), num(-0.25), None, num(3.5)]),
            (Kind::Int32, vec![None, num(-7.0), num(40_000.0), num(2.0)]),
            (Kind::Bool, vec![num(1.0), num(0.0), None, num(1.0), num(1.0), num(0.0), num(0.0), num(0.0), num(0.0), num(1.0), num(1.0)]),
        ];
        for (kind, values) in &all {
            for through_dictionary in [false, true] {
                if through_dictionary && *kind == Kind::Bool {
                    continue; // never written so
                }
                let bytes = write::column(values, *kind, through_dictionary);
                assert_eq!(&column(&bytes, *kind, values.len()).unwrap(), values, "{kind:?}, dictionary {through_dictionary}");
            }
        }
    }

    /// The packed form: 3-bit numbers in groups of eight, then a run. The bytes are the format
    /// description's own example (0 to 7), then four times 5.
    #[test]
    fn packed_numbers_and_runs() {
        assert_eq!(hybrid(&[0b11, 0b10001000, 0b11000110, 0b11111010, 4 << 1, 5], 3, 12).unwrap(), vec![0, 1, 2, 3, 4, 5, 6, 7, 5, 5, 5, 5]);
        assert_eq!(hybrid(&[0b11, 0b10001000, 0b11000110], 3, 8), None, "a group cut short");
        assert_eq!(hybrid(&[], 1, 0), Some(vec![]));
    }

    /// Bytes from the network that are cut, spoiled or of another form are refused, never read past.
    #[test]
    fn a_spoiled_column_is_refused() {
        let values = vec![text("one"), None, text("two")];
        let good = write::column(&values, Kind::Bytes, true);
        assert!(column(&good, Kind::Bytes, 4).unwrap_err().contains("3 values for 4 rows"));
        for cut in 1..good.len() {
            assert!(column(&good[..cut], Kind::Bytes, 3).is_err(), "cut at {cut}");
        }
        for at in 0..good.len() {
            for bit in 0..8 {
                let mut bad = good.clone();
                bad[at] ^= 1 << bit;
                let _ = column(&bad, Kind::Bytes, 3); // whatever it says, it does not panic
            }
        }
    }
}
