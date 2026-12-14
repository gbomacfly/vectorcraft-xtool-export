//! A minimal ZIP writer (stored entries, no compression), enough for an xTool Studio `.xs` project.

pub struct Zip {
    out: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    let mut c = !0u32;
    for &b in data {
        c = table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    !c
}

impl Default for Zip {
    fn default() -> Self {
        Self::new()
    }
}

impl Zip {
    pub fn new() -> Zip {
        Zip { out: Vec::new(), central: Vec::new(), count: 0 }
    }

    /// Adds a file (or, for a name ending in `/`, a folder).
    pub fn add(&mut self, name: &str, data: &[u8]) {
        let crc = crc32(data);
        let offset = self.out.len() as u32;
        let len = data.len() as u32;
        // DOS time 1980-01-01 00:00 keeps the file the same for the same input.
        let (time, date) = (0u16, (1 << 5) | 1u16);
        let flags = 0x0800u16; // names are UTF-8
        let name_b = name.as_bytes();
        let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
        let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());

        let o = &mut self.out;
        le32(o, 0x0403_4b50);
        le16(o, 20);
        le16(o, flags);
        le16(o, 0);
        le16(o, time);
        le16(o, date);
        le32(o, crc);
        le32(o, len);
        le32(o, len);
        le16(o, name_b.len() as u16);
        le16(o, 0);
        o.extend_from_slice(name_b);
        o.extend_from_slice(data);

        let c = &mut self.central;
        le32(c, 0x0201_4b50);
        le16(c, 20);
        le16(c, 20);
        le16(c, flags);
        le16(c, 0);
        le16(c, time);
        le16(c, date);
        le32(c, crc);
        le32(c, len);
        le32(c, len);
        le16(c, name_b.len() as u16);
        le16(c, 0);
        le16(c, 0);
        le16(c, 0);
        le16(c, 0);
        le32(c, if name.ends_with('/') { 0x10 } else { 0 });
        le32(c, offset);
        c.extend_from_slice(name_b);
        self.count += 1;
    }

    pub fn finish(mut self) -> Vec<u8> {
        let cd_offset = self.out.len() as u32;
        let cd_len = self.central.len() as u32;
        self.out.extend_from_slice(&self.central);
        let o = &mut self.out;
        o.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        o.extend_from_slice(&[0, 0, 0, 0]);
        o.extend_from_slice(&self.count.to_le_bytes());
        o.extend_from_slice(&self.count.to_le_bytes());
        o.extend_from_slice(&cd_len.to_le_bytes());
        o.extend_from_slice(&cd_offset.to_le_bytes());
        o.extend_from_slice(&[0, 0]);
        self.out
    }
}

/// Reads the entries of a stored ZIP back (for tests and the converter's check).
pub fn entries(data: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    let eocd = (0..data.len().saturating_sub(21)).rev().find(|&i| data[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])?;
    let rd16 = |i: usize| u16::from_le_bytes([data[i], data[i + 1]]) as usize;
    let rd32 = |i: usize| u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]) as usize;
    let n = rd16(eocd + 10);
    let mut p = rd32(eocd + 16);
    let mut out = Vec::new();
    for _ in 0..n {
        if rd32(p) != 0x0201_4b50 {
            return None;
        }
        let crc = rd32(p + 16) as u32;
        let size = rd32(p + 24);
        let name_len = rd16(p + 28);
        let extra = rd16(p + 30) + rd16(p + 32);
        let local = rd32(p + 42);
        let name = String::from_utf8(data[p + 46..p + 46 + name_len].to_vec()).ok()?;
        let start = local + 30 + rd16(local + 26) + rd16(local + 28);
        let body = data.get(start..start + size)?.to_vec();
        if crc32(&body) != crc {
            return None;
        }
        out.push((name, body));
        p += 46 + name_len + extra;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn crc_matches_the_known_value() {
        assert_eq!(super::crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn round_trip() {
        let mut z = super::Zip::new();
        z.add("a/", b"");
        z.add("a/b.json", b"{}");
        let e = super::entries(&z.finish()).unwrap();
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].0, "a/b.json");
        assert_eq!(e[1].1, b"{}");
    }
}
