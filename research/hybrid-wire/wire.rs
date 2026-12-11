//! Offline draft wire codec only. No authorization or signing.
const MAGIC: &[u8; 16] = b"CLAWD-PQ-AUTH-V1";
pub const SIZE: usize = 371;

#[derive(Debug, PartialEq, Eq)]
pub struct Message {
    pub ids: [[u8; 32]; 10],
    pub amount: u64,
    pub epoch: u64,
    pub nonce: u64,
    pub expiry: u64,
}

impl Message {
    pub fn encode(&self) -> Option<[u8; SIZE]> {
        if self.amount == 0 || self.nonce == u64::MAX { return None; }
        let mut b = [0; SIZE];
        b[..16].copy_from_slice(MAGIC);
        b[16..19].copy_from_slice(&[1, 0, 1]);
        for (i, id) in self.ids.iter().enumerate() {
            b[19+i*32..51+i*32].copy_from_slice(id);
        }
        for (i, v) in [self.amount, self.epoch, self.nonce, self.expiry].iter().enumerate() {
            b[339+i*8..347+i*8].copy_from_slice(&v.to_le_bytes());
        }
        Some(b)
    }

    pub fn decode(b: &[u8]) -> Option<Self> {
        if b.len() != SIZE || &b[..16] != MAGIC || b[16..19] != [1, 0, 1] { return None; }
        let mut ids = [[0; 32]; 10];
        for (i, id) in ids.iter_mut().enumerate() {
            id.copy_from_slice(&b[19+i*32..51+i*32]);
        }
        let read = |i: usize| u64::from_le_bytes(b[i..i+8].try_into().expect("fixed bounds"));
        let m = Self { ids, amount: read(339), epoch: read(347), nonce: read(355), expiry: read(363) };
        if m.encode()?.as_slice() != b { return None; }
        Some(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn golden() -> Vec<u8> {
        let s = include_str!("v1.hex").trim();
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2], 16).unwrap()).collect()
    }
    fn expected() -> Message {
        Message { ids: std::array::from_fn(|i| [i as u8+1; 32]), amount: 0x0102030405060708, epoch: 2, nonce: 3, expiry: 4 }
    }
    #[test]
    fn cross_language_golden() {
        let b = golden();
        assert_eq!(expected().encode().unwrap().as_slice(), b.as_slice());
        assert_eq!(Message::decode(&b), Some(expected()));
    }
    #[test]
    fn reject_invalid() {
        let b = golden();
        assert!(Message::decode(&b[..SIZE-1]).is_none());
        let mut extra = b.clone(); extra.push(0); assert!(Message::decode(&extra).is_none());
        for i in [0, 16, 17, 18] {
            let mut x = b.clone(); x[i] ^= 255; assert!(Message::decode(&x).is_none());
        }
        let mut x = b.clone(); x[339..347].fill(0); assert!(Message::decode(&x).is_none());
        let mut x = b.clone(); x[355..363].fill(255); assert!(Message::decode(&x).is_none());
    }
    #[test]
    fn fields_are_encoded() {
        let b = golden();
        for i in 19..SIZE {
            let mut x = b.clone(); x[i] ^= 1;
            if let Some(m) = Message::decode(&x) {
                assert_ne!(m, expected());
                assert_eq!(m.encode().unwrap().as_slice(), x.as_slice());
            } else { panic!("unexpected rejection at {i}"); }
        }
    }
}
