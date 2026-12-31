//! DEFLATE, gzip and zlib decompression (RFC 1950-1952) with a limit on the output.

use std::borrow::Cow;

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    held: u32,
    count: u32,
}

impl Bits<'_> {
    fn take(&mut self, count: u32) -> Option<u32> {
        while self.count < count {
            self.held |= u32::from(*self.data.get(self.at)?) << self.count;
            self.at += 1;
            self.count += 8;
        }
        let value = self.held & ((1u32 << count) - 1);
        self.held >>= count;
        self.count -= count;
        Some(value)
    }

    /// Drops the rest of the current byte.
    fn align(&mut self) {
        self.at -= self.count as usize / 8;
        (self.held, self.count) = (0, 0);
    }
}

/// Canonical Huffman code: how many codes have each length, and their symbols in order.
struct Code {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Code {
    fn new(lengths: &[u8]) -> Option<Code> {
        let mut counts = [0u16; 16];
        lengths.iter().for_each(|length| counts[usize::from(*length)] += 1);
        counts[0] = 0;
        let mut left = 1i32;
        for count in &counts[1..] {
            left = left * 2 - i32::from(*count);
            if left < 0 {
                return None; // more codes than fit
            }
        }
        let mut next = [0usize; 16];
        for length in 1..15 {
            next[length + 1] = next[length] + usize::from(counts[length]);
        }
        let mut symbols = vec![0; lengths.len()];
        for (symbol, length) in lengths.iter().enumerate().filter(|(_, length)| **length > 0) {
            symbols[next[usize::from(*length)]] = symbol as u16;
            next[usize::from(*length)] += 1;
        }
        Some(Code { counts, symbols })
    }

    fn read(&self, bits: &mut Bits) -> Option<u16> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for count in &self.counts[1..] {
            code |= bits.take(1)? as i32;
            let count = i32::from(*count);
            if code - count < first {
                return self.symbols.get((index + code - first) as usize).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

fn fixed() -> Option<(Code, Code)> {
    let mut lengths = [8u8; 288];
    lengths[144..256].fill(9);
    lengths[256..280].fill(7);
    Some((Code::new(&lengths)?, Code::new(&[5; 30])?))
}

fn dynamic(bits: &mut Bits) -> Option<(Code, Code)> {
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let literals = bits.take(5)? as usize + 257;
    let distances = bits.take(5)? as usize + 1;
    let used = bits.take(4)? as usize + 4;
    let mut lengths = [0u8; 19];
    for at in &ORDER[..used] {
        lengths[*at] = bits.take(3)? as u8;
    }
    let code = Code::new(&lengths)?;
    let mut lengths = Vec::with_capacity(320);
    while lengths.len() < literals + distances {
        let (value, times) = match code.read(bits)? {
            16 => (*lengths.last()?, bits.take(2)? + 3),
            17 => (0, bits.take(3)? + 3),
            18 => (0, bits.take(7)? + 11),
            length => (length as u8, 1),
        };
        lengths.extend(std::iter::repeat_n(value, times as usize));
    }
    if lengths.len() > literals + distances {
        return None;
    }
    Some((Code::new(&lengths[..literals])?, Code::new(&lengths[literals..])?))
}

/// Decompressed bytes, input bytes used, and whether the stream reached its last block.
pub struct Output {
    pub data: Vec<u8>,
    pub used: usize,
    pub finished: bool,
}

/// Decompresses the blocks in `data`. `history` is the output that came before, for streams sent in parts.
/// `None` if it is invalid or would produce more than `limit` bytes.
pub fn deflate(data: &[u8], history: &[u8], limit: usize) -> Option<Output> {
    const LENGTHS: [u16; 29] =
        [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    const DISTANCES: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289,
        16385, 24577,
    ];
    let mut bits = Bits { data, at: 0, held: 0, count: 0 };
    let mut out = history[history.len().saturating_sub(32768)..].to_vec();
    let start = out.len();
    let limit = start + limit;
    let mut finished = false;
    while !finished && (bits.count > 0 || bits.at < data.len()) {
        finished = bits.take(1)? == 1;
        let (literals, distances) = match bits.take(2)? {
            0 => {
                bits.align();
                let header = data.get(bits.at..bits.at + 4)?;
                let size = u16::from_le_bytes([header[0], header[1]]);
                if size != !u16::from_le_bytes([header[2], header[3]]) || out.len() + usize::from(size) > limit {
                    return None;
                }
                bits.at += 4 + usize::from(size);
                out.extend_from_slice(data.get(bits.at - usize::from(size)..bits.at)?);
                continue;
            }
            1 => fixed()?,
            2 => dynamic(&mut bits)?,
            _ => return None,
        };
        loop {
            match usize::from(literals.read(&mut bits)?) {
                byte @ 0..=255 => out.push(byte as u8),
                256 => break,
                symbol => {
                    let at = symbol - 257;
                    let extra = if (8..28).contains(&at) { at as u32 / 4 - 1 } else { 0 };
                    let length = usize::from(*LENGTHS.get(at)?) + bits.take(extra)? as usize;
                    let at = usize::from(distances.read(&mut bits)?);
                    let distance = usize::from(*DISTANCES.get(at)?) + bits.take((at as u32 / 2).saturating_sub(1))? as usize;
                    let from = out.len().checked_sub(distance)?;
                    (from..from + length).for_each(|at| out.push(out[at]));
                }
            }
            if out.len() > limit {
                return None;
            }
        }
    }
    bits.align();
    out.drain(..start);
    Some(Output { data: out, used: bits.at, finished })
}

fn gzip(data: &[u8], limit: usize) -> Option<Vec<u8>> {
    let flags = *data.get(3).filter(|_| data.starts_with(&[31, 139, 8]))?;
    let mut at = 10;
    if flags & 4 != 0 {
        at += 2 + usize::from(u16::from_le_bytes([*data.get(at)?, *data.get(at + 1)?]));
    }
    for flag in [8, 16] {
        if flags & flag != 0 {
            at += data.get(at..)?.iter().position(|byte| *byte == 0)? + 1;
        }
    }
    let output = deflate(data.get(at + usize::from(flags & 2)..)?, &[], limit)?;
    output.finished.then_some(output.data)
}

/// A complete body with the given `Content-Encoding`, or `None` if it cannot be decoded here.
pub fn body<'a>(data: &'a [u8], encoding: &str, limit: usize) -> Option<Cow<'a, [u8]>> {
    match encoding.trim().to_ascii_lowercase().as_str() {
        "gzip" | "x-gzip" => gzip(data, limit).map(Cow::Owned),
        "deflate" => {
            // Meant to be zlib, but some servers send the bare stream.
            let wrapped = data.len() > 2 && data[0] & 15 == 8 && u16::from_be_bytes([data[0], data[1]]).is_multiple_of(31);
            let output = deflate(&data[if wrapped { 2 } else { 0 }..], &[], limit)?;
            output.finished.then_some(Cow::Owned(output.data))
        }
        _ => None,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use wsbuilder::crypto::base64_decode;

    // Made with Python's zlib. 
    const GZIP: &str = "H4sIAAAAAAAC/8tIzcnJV8hAJ7kAAIhZCxgAAAA=";
    const ZLIB: &str = "eJzLSM3JyVfIQCe5AHC+CLs=";

    #[test]
    fn known_streams() {
        let text = b"hello hello hello hello\n";
        for (encoded, encoding) in [(GZIP, "gzip"), (ZLIB, "deflate")] {
            let data = base64_decode(encoded).unwrap();
            assert_eq!(body(&data, encoding, 100).as_deref(), Some(&text[..]), "{encoding}");
            assert!(body(&data, encoding, 20).is_none(), "limit");
            for cut in 0..data.len() - 8 {
                assert!(body(&data[..cut], encoding, 100).is_none(), "cut at {cut}");
            }
        }
        assert!(body(b"x", "br", 10).is_none());
    }

    #[test]
    fn dynamic_codes() {
        // zlib.compress of b"".join(b"%d squared is %d; " % (i, i * i) for i in range(200))
        let data = base64_decode(include_str!("squares.zlib.b64").trim()).unwrap();
        let expected: String = (0..200).map(|i| format!("{i} squared is {}; ", i * i)).collect();
        assert_eq!(body(&data, "deflate", 10_000).as_deref(), Some(expected.as_bytes()));
        // Damage gives an error or other text, never a panic or an endless loop.
        for at in 0..data.len() {
            for value in [0, 0x55, 0xff] {
                let mut bad = data.clone();
                bad[at] = value;
                let _ = body(&bad, "deflate", 10_000);
            }
        }
    }

    #[test]
    fn a_stream_in_parts_keeps_its_history() {
        // RFC 7692 7.2.3.2: "Hello" twice with shared context.
        let tail = [0, 0, 0xff, 0xff];
        let first = deflate(&[&[0xf2, 0x48, 0xcd, 0xc9, 0xc9, 0x07, 0x00], &tail[..]].concat(), &[], 10).unwrap();
        assert_eq!((first.data.as_slice(), first.finished), (&b"Hello"[..], false));
        let second = deflate(&[&[0xf2, 0x00, 0x11, 0x00, 0x00], &tail[..]].concat(), &first.data, 10).unwrap();
        assert_eq!(second.data, b"Hello");
        assert!(deflate(&[0xf2, 0x00, 0x11, 0x00, 0x00, 0, 0, 0xff, 0xff], &[], 10).is_none());
    }
}
