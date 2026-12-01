//! The smallest valid DNS A query, and the check that a reply answers it.
//! Only the header is read back; the answer itself is never needed.

const FLAG_RECURSION_DESIRED: u16 = 0x0100;
const FLAG_RESPONSE: u8 = 0x80;

pub fn build_query(id: u16, name: &str) -> Vec<u8> {
    let mut p = Vec::with_capacity(17 + name.len());
    p.extend_from_slice(&id.to_be_bytes());
    p.extend_from_slice(&FLAG_RECURSION_DESIRED.to_be_bytes());
    p.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 0]); // one question, no other records
    for label in name.trim_end_matches('.').split('.').filter(|l| !l.is_empty()) {
        let bytes = &label.as_bytes()[..label.len().min(63)];
        p.push(bytes.len() as u8);
        p.extend_from_slice(bytes);
    }
    p.push(0);
    p.extend_from_slice(&[0, 1, 0, 1]); // type A, class IN
    p
}

/// Any reply with our id and the response bit counts, including NXDOMAIN or SERVFAIL:
/// the network delivered it, which is what is being measured.
pub fn is_reply_to(id: u16, reply: &[u8]) -> bool {
    reply.len() >= 12 && reply[..2] == id.to_be_bytes() && reply[2] & FLAG_RESPONSE != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_matches_the_wire_format() {
        let q = build_query(0xBEEF, "example.com.");
        let expected: Vec<u8> = [
            &[0xBE, 0xEF, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0][..],
            &[7],
            b"example",
            &[3],
            b"com",
            &[0, 0, 1, 0, 1],
        ]
        .concat();
        assert_eq!(q, expected);
    }

    #[test]
    fn reply_needs_matching_id_and_response_bit() {
        let mut r = build_query(7, "a.b");
        assert!(!is_reply_to(7, &r), "a query is not a reply");
        r[2] |= FLAG_RESPONSE;
        assert!(is_reply_to(7, &r));
        assert!(!is_reply_to(8, &r));
        assert!(!is_reply_to(7, &r[..11]));
    }
}
