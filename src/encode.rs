//! Raw DEFLATE with PlantUML's six-bit alphabet. Short groups end in zeros.
use miniz_oxide::deflate::compress_to_vec;

const PLANTUML: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_";

pub(super) fn plantuml(source: &str) -> String {
    let bytes = compress_to_vec(source.as_bytes(), 9);
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let at = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let bits = at(0) << 16 | at(1) << 8 | at(2);
        for i in 0..4 {
            out.push(PLANTUML[(bits >> (18 - 6 * i) & 63) as usize].into());
        }
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use miniz_oxide::inflate::decompress_to_vec;
    use rstest::rstest;

    fn unsix(text: &str, alphabet: &[u8; 64]) -> Vec<u8> {
        let digits: Vec<u32> = text
            .bytes()
            .map(|b| alphabet.iter().position(|a| *a == b).expect("alphabet") as u32)
            .collect();
        digits
            .chunks(4)
            .flat_map(|c| {
                let bits = (0..4).fold(0, |n, i| n << 6 | c.get(i).copied().unwrap_or(0));
                [(bits >> 16) as u8, (bits >> 8) as u8, bits as u8]
                    .into_iter()
                    .take(c.len() * 6 / 8)
            })
            .collect()
    }

    pub fn decode_plantuml(payload: &str) -> String {
        // The zero padding follows the end of the deflate stream.
        let bytes = decompress_to_vec(&unsix(payload, PLANTUML)).expect("deflate");
        String::from_utf8(bytes).expect("UTF-8")
    }

    #[test]
    fn published_vector() {
        assert_eq!(
            decode_plantuml("SyfFKj2rKt3CoKnELR1Io4ZDoSa70000"),
            "Bob -> Alice : hello"
        );
    }
    /// This is also the privacy fact: anyone holding the URL can do it.
    #[rstest]
    #[case("a")]
    #[case("ab")]
    #[case("abc")]
    #[case("Bob -> Alice : olá 😀\r\n")]
    #[case("{\"a\": [1, 2, 3]}")]
    fn every_payload_is_url_safe_and_reversible(#[case] source: &str) {
        let payload = plantuml(source);
        assert!(
            payload
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        );
        assert_eq!(payload.len() % 4, 0);
        assert_eq!(decode_plantuml(&payload), source);
    }
}
