//! Wire encodings: base58 32-byte values, base58 64-byte signatures, base64
//! byte strings.

use {
    base64::{engine::general_purpose::STANDARD, Engine},
    serde::{de::Error as _, Deserialize, Deserializer, Serialize, Serializer},
    std::{fmt, str::FromStr},
};

/// Error decoding a wire value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct DecodeError(pub String);

macro_rules! b58_fixed {
    ($name:ident, $len:expr, $what:expr) => {
        #[doc = concat!("Base58-encoded ", stringify!($len), "-byte ", $what, ".")]
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub [u8; $len]);

        impl FromStr for $name {
            type Err = DecodeError;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let v = bs58::decode(s)
                    .into_vec()
                    .map_err(|e| DecodeError(format!("invalid base58: {e}")))?;
                let arr: [u8; $len] = v.try_into().map_err(|v: Vec<u8>| {
                    DecodeError(format!("expected {} bytes, got {}", $len, v.len()))
                })?;
                Ok(Self(arr))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&bs58::encode(&self.0).into_string())
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({self})", stringify!($name))
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(&self.to_string())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let s = String::deserialize(d)?;
                s.parse().map_err(D::Error::custom)
            }
        }
    };
}

b58_fixed!(
    Hash32,
    32,
    "value (public key, hash, commitment, view tag, nullifier)"
);
b58_fixed!(Sig64, 64, "transaction signature");

/// Base64 (standard alphabet, padded) byte string.
#[derive(Clone, PartialEq, Eq, Hash, Default)]
pub struct Base64Bytes(pub Vec<u8>);

impl fmt::Debug for Base64Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Base64Bytes({} bytes)", self.0.len())
    }
}

impl fmt::Display for Base64Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&STANDARD.encode(&self.0))
    }
}

impl FromStr for Base64Bytes {
    type Err = DecodeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        STANDARD
            .decode(s)
            .map(Self)
            .map_err(|e| DecodeError(format!("invalid base64: {e}")))
    }
}

impl Serialize for Base64Bytes {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Base64Bytes {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let tag: Hash32 = "5Vt1Mnq2b9ynV1EMXS564i5ZDuNudxm8ZG7yCXfH55M"
            .parse()
            .unwrap();
        assert_eq!(
            tag.to_string(),
            "5Vt1Mnq2b9ynV1EMXS564i5ZDuNudxm8ZG7yCXfH55M"
        );
        let sig: Sig64 = "5QVkeFTWxaAiwo1MBrDVvsLuLHoAfsvzXWz9pYDTUyFUkWipfVQ73XaUT74qfLau3HLyxsaoMRKWZGSmF6pdsfJf"
            .parse()
            .unwrap();
        assert_eq!(sig.0.len(), 64);
        assert!("5Vt1Mnq2b9ynV1EMXS564i5ZDuNudxm8ZG7yCXfH55M"
            .parse::<Sig64>()
            .is_err());
        assert!("0OIl".parse::<Hash32>().is_err());
        let b: Base64Bytes = "w1HG4IspgkY2JxMc4I94JA==".parse().unwrap();
        assert_eq!(b.0.len(), 16);
        assert_eq!(b.to_string(), "w1HG4IspgkY2JxMc4I94JA==");
    }
}
