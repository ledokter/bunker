//! Deflate on every core, for one stream (a big file in a ZIP, a .tar.gz).
//!
//! WHY: a Deflate stream is compressed by one thread in zlib, so a big file or a whole tar went at one core's speed while
//! the others waited (a 300 MB ZIP of big files: 11.6 s, 7-Zip 13.8 s). As pigz does, the data is cut into blocks compressed
//! at the same time, each primed with the last 32 KB of the one before (the window Deflate may refer back to, so the ratio
//! hardly changes) and ended with a sync flush (an empty stored block that byte-aligns it) except the last, which ends
//! the stream. The blocks put end to end are ONE standard Deflate stream: any reader reads it.

use std::io::{self, Write};

use flate2::{Compress, Compression, FlushCompress, Status};

/// Bytes per block.
const BLOCK: usize = 1 << 20;
/// What Deflate may refer back to.
const WINDOW: usize = 32 << 10;

fn deflate_block(data: &[u8], dict: &[u8], level: u32, last: bool) -> io::Result<Vec<u8>> {
    let mut c = Compress::new(Compression::new(level.min(9)), false);
    if !dict.is_empty() {
        c.set_dictionary(dict).map_err(io::Error::other)?;
    }
    let flush = if last { FlushCompress::Finish } else { FlushCompress::Sync };
    let mut out = Vec::with_capacity(data.len() / 2 + 1024);
    loop {
        if out.capacity() - out.len() < 64 << 10 {
            out.reserve(256 << 10);
        }
        let consumed = c.total_in() as usize;
        let st = c.compress_vec(&data[consumed..], &mut out, flush).map_err(io::Error::other)?;
        let all_in = c.total_in() as usize == data.len();
        if last {
            if st == Status::StreamEnd {
                break;
            }
        } else if all_in && out.len() < out.capacity() {
            break;
        }
    }
    Ok(out)
}

/// A `Write` that Deflate-compresses what it is given on several threads into `out` (raw Deflate, no header). Call
/// [`ParDeflate::finish`] at the end.
pub(crate) struct ParDeflate<W: Write> {
    out: W,
    level: u32,
    threads: usize,
    buf: Vec<u8>,
    batch: Vec<Vec<u8>>,
    dict: Vec<u8>,
    crc: crc32fast::Hasher,
    total_in: u64,
    total_out: u64,
}

impl<W: Write> ParDeflate<W> {
    pub(crate) fn new(out: W, level: u32) -> Self {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 32);
        ParDeflate { out, level, threads, buf: Vec::with_capacity(BLOCK), batch: Vec::new(), dict: Vec::new(), crc: crc32fast::Hasher::new(), total_in: 0, total_out: 0 }
    }

    /// Compresses the blocks gathered (the last one ends the stream when `last`), on as many threads.
    fn flush_batch(&mut self, last: bool) -> io::Result<()> {
        let blocks = std::mem::take(&mut self.batch);
        let n = blocks.len();
        let level = self.level;
        let outs: Vec<io::Result<Vec<u8>>> = {
            let dict0 = &self.dict;
            let blocks = &blocks;
            std::thread::scope(|s| {
                let handles: Vec<_> = (0..n)
                    .map(|i| {
                        s.spawn(move || {
                            let dict: &[u8] = if i == 0 {
                                dict0
                            } else {
                                let prev = &blocks[i - 1];
                                &prev[prev.len().saturating_sub(WINDOW)..]
                            };
                            deflate_block(&blocks[i], dict, level, last && i + 1 == n)
                        })
                    })
                    .collect();
                handles.into_iter().map(|h| h.join().unwrap_or_else(|_| Err(io::Error::other("deflate thread panicked")))).collect()
            })
        };
        for (b, o) in blocks.iter().zip(outs) {
            let o = o?;
            self.crc.update(b);
            self.total_in += b.len() as u64;
            self.out.write_all(&o)?;
            self.total_out += o.len() as u64;
        }
        if let Some(prev) = blocks.last() {
            // the window the next batch's first block refers back to (a block can be shorter than the window: keep what was before)
            let mut d = std::mem::take(&mut self.dict);
            d.extend_from_slice(prev);
            let keep = d.len().saturating_sub(WINDOW);
            self.dict = d.split_off(keep);
        }
        Ok(())
    }

    /// Ends the stream: (the inner writer, CRC-32 of the data, bytes in, bytes out).
    pub(crate) fn finish(mut self) -> io::Result<(W, u32, u64, u64)> {
        let rest = std::mem::take(&mut self.buf);
        // (an empty stream still needs its final block)
        if !rest.is_empty() || self.batch.is_empty() {
            self.batch.push(rest);
        }
        self.flush_batch(true)?;
        Ok((self.out, self.crc.clone().finalize(), self.total_in, self.total_out))
    }
}

impl<W: Write> Write for ParDeflate<W> {
    fn write(&mut self, mut data: &[u8]) -> io::Result<usize> {
        let n = data.len();
        while !data.is_empty() {
            let take = (BLOCK - self.buf.len()).min(data.len());
            self.buf.extend_from_slice(&data[..take]);
            data = &data[take..];
            if self.buf.len() == BLOCK {
                self.batch.push(std::mem::replace(&mut self.buf, Vec::with_capacity(BLOCK)));
                if self.batch.len() >= self.threads * 2 {
                    self.flush_batch(false)?;
                }
            }
        }
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

/// [`ParDeflate`] in a gzip member (a .tar.gz): header, Deflate, CRC-32 and size.
pub(crate) struct ParGz<W: Write>(ParDeflate<W>);

impl<W: Write> ParGz<W> {
    pub(crate) fn new(mut out: W, level: u32) -> io::Result<Self> {
        // magic, Deflate, no flags, no time, no extra flags, OS unknown
        out.write_all(&[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255])?;
        Ok(ParGz(ParDeflate::new(out, level)))
    }
    pub(crate) fn finish(self) -> io::Result<W> {
        let (mut out, crc, size, _) = self.0.finish()?;
        out.write_all(&crc.to_le_bytes())?;
        out.write_all(&(size as u32).to_le_bytes())?;
        Ok(out)
    }
}

impl<W: Write> Write for ParGz<W> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.write(data)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn sample(n: usize) -> Vec<u8> {
        // text-like and repetitive across blocks (references back over block edges), with some noise
        let mut v = Vec::with_capacity(n);
        let mut x = 12345u32;
        while v.len() < n {
            x = x.wrapping_mul(1103515245).wrapping_add(12345);
            if x % 7 == 0 {
                v.extend_from_slice(&x.to_le_bytes());
            } else {
                v.extend_from_slice(format!("line {} of the sample text\n", x % 1000).as_bytes());
            }
        }
        v.truncate(n);
        v
    }

    #[test]
    fn one_standard_stream_whatever_the_size() {
        for n in [0, 1, 1000, BLOCK - 1, BLOCK, BLOCK + 1, 5 * BLOCK + 777, 70 * BLOCK + 3] {
            let data = sample(n);
            let mut pd = ParDeflate::new(Vec::new(), 6);
            // in uneven pieces, as a tar writer sends
            for chunk in data.chunks(300_001) {
                pd.write_all(chunk).unwrap();
            }
            let (raw, crc, size, out) = pd.finish().unwrap();
            assert_eq!(size, n as u64);
            assert_eq!(out, raw.len() as u64);
            assert_eq!(crc, crc32fast::hash(&data));
            let mut back = Vec::new();
            flate2::read::DeflateDecoder::new(&raw[..]).read_to_end(&mut back).unwrap();
            assert!(back == data, "{n} bytes came back different");
        }
    }

    #[test]
    fn gzip_member_reads_back() {
        let data = sample(3 * BLOCK + 5);
        let mut gz = ParGz::new(Vec::new(), 6).unwrap();
        gz.write_all(&data).unwrap();
        let bytes = gz.finish().unwrap();
        let mut back = Vec::new();
        flate2::read::GzDecoder::new(&bytes[..]).read_to_end(&mut back).unwrap();
        assert!(back == data);
        // the ratio stays close to one thread's
        let mut one = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(6));
        one.write_all(&data).unwrap();
        let one = one.finish().unwrap();
        assert!(bytes.len() as f64 <= one.len() as f64 * 1.03, "{} vs {}", bytes.len(), one.len());
    }
}
