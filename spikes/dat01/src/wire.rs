//! Wire encoding for alternative B's sync messages (DAT-01 increment 4).
//!
//! Spike-only. The first byte tags the format; an unknown tag is an error, never a fallback to
//! JSON. JSON stays in the tests as the reference oracle, so the byte counts in S-08 always
//! measure one format at a time. See [`crate::alt_b`] for the message type.

use crate::{Error, alt_b::Msg};

/// First byte of a binary-framed message. JSON of increment 3 had no tag.
pub(crate) const BINARY_TAG: u8 = 1;

/// Encode a message as tag + compact `postcard` body.
pub(crate) fn encode(msg: &Msg) -> Result<Vec<u8>, Error> {
    postcard::to_extend(msg, vec![BINARY_TAG]).map_err(|e| format!("wire encode: {e}"))
}

/// Decode a tagged message. Missing, empty or unknown tags are refused; no silent format switch.
pub(crate) fn decode(bytes: &[u8]) -> Result<Msg, Error> {
    let (tag, body) = bytes
        .split_first()
        .ok_or_else(|| "wire: empty message".to_owned())?;
    if *tag != BINARY_TAG {
        return Err(format!("wire: unknown tag {tag:#04x}"));
    }
    postcard::from_bytes(body).map_err(|e| format!("wire decode: {e}"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::alt_b::WireOp;

    fn op(dev: u32, seq: u64) -> WireOp {
        WireOp {
            dev,
            seq,
            hlc: "0000000000000005.00000000.00000001".to_owned(),
            obj: "d0-o1".to_owned(),
            field: "status".to_owned(),
            value: "v0-91".to_owned(),
            vv: BTreeMap::from([(0, 12), (1, 3)]),
        }
    }

    #[test]
    fn have_roundtrips_without_json() {
        let msg = Msg::Have(BTreeMap::from([(0, 12), (3, 7)]));
        let bytes = encode(&msg).unwrap();
        assert_eq!(bytes.first(), Some(&BINARY_TAG));
        assert_eq!(decode(&bytes).unwrap(), msg);
    }

    #[test]
    fn ops_roundtrip_equals_the_json_oracle() {
        let msg = Msg::Ops(vec![op(0, 13), op(2, 4)]);
        let binary = decode(&encode(&msg).unwrap()).unwrap();
        let json_bytes = serde_json::to_vec(&msg).unwrap();
        let json: Msg = serde_json::from_slice(&json_bytes).unwrap();
        assert_eq!(binary, json);
        assert_eq!(binary, msg);
    }

    #[test]
    fn compact_encoding_is_smaller_than_json() {
        let msg = Msg::Ops(vec![op(0, 13), op(2, 4)]);
        let json = serde_json::to_vec(&msg).unwrap();
        assert!(encode(&msg).unwrap().len() < json.len());
    }

    #[test]
    fn unknown_tag_is_refused() {
        let mut bytes = encode(&Msg::Have(BTreeMap::new())).unwrap();
        bytes[0] = 255;
        assert!(decode(&bytes).is_err());
    }

    #[test]
    fn empty_message_is_refused() {
        assert!(decode(&[]).is_err());
        assert!(decode(&[BINARY_TAG]).is_err());
    }
}
