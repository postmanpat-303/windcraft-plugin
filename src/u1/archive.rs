//! Small, deterministic, in-memory ZIP writer for the fixed 3MF part names.
//! ZIP32 only. Each OPC part is complete before its local header is written.
use miniz_oxide::deflate::compress_to_vec;

#[derive(Default)]
pub(super) struct Zip {
    data: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}
fn short(out: &mut Vec<u8>, n: u16) {
    out.extend(n.to_le_bytes());
}
fn long(out: &mut Vec<u8>, n: u32) {
    out.extend(n.to_le_bytes());
}

impl Zip {
    pub(super) fn put(&mut self, path: &str, data: &[u8]) {
        let start = self.data.len() as u32;
        let crc = crc32fast::hash(data);
        let packed;
        let (mode, body) = if path.ends_with(".png") || path.ends_with(".3mf") {
            (0, data)
        } else {
            packed = compress_to_vec(data, 5);
            (8, packed.as_slice())
        };
        let mut header = Vec::with_capacity(26);
        for n in [20, 0x0800, mode, 0, 0x5c21] {
            short(&mut header, n);
        }
        for n in [crc, body.len() as u32, data.len() as u32] {
            long(&mut header, n);
        }
        short(&mut header, path.len() as u16);
        short(&mut header, 0);
        long(&mut self.data, 0x04034b50);
        self.data.extend(&header);
        self.data.extend(path.as_bytes());
        self.data.extend(body);
        long(&mut self.central, 0x02014b50);
        short(&mut self.central, 20);
        self.central.extend(header);
        self.central.extend([0u8; 10]);
        long(&mut self.central, start);
        self.central.extend(path.as_bytes());
        self.count += 1;
    }
    pub(super) fn finish(mut self) -> Vec<u8> {
        let offset = self.data.len() as u32;
        let size = self.central.len() as u32;
        self.data.extend(self.central);
        long(&mut self.data, 0x06054b50);
        for n in [0, 0, self.count, self.count] {
            short(&mut self.data, n);
        }
        long(&mut self.data, size);
        long(&mut self.data, offset);
        short(&mut self.data, 0);
        self.data
    }
}
