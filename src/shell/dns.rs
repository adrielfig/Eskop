//! Reads the answers of DNS servers, for the systems that give them as they arrive.

/// The preferred of the mail servers in the answer.
pub fn first_mail_server(answer: &[u8]) -> Option<String> {
    const MX: u16 = 15;
    let number = |at: usize| Some(u16::from_be_bytes([*answer.get(at)?, *answer.get(at + 1)?]));
    let (_, end) = name(answer, 12)?;
    let mut at = end + 4;
    let mut servers = Vec::new();
    for _ in 0..number(6)? {
        let (_, end) = name(answer, at)?;
        let (kind, size) = (number(end)?, number(end + 8)?);
        if kind == MX {
            servers.push((number(end + 10)?, name(answer, end + 12)?.0));
        }
        at = end + 10 + size as usize;
    }
    servers.into_iter().min().map(|(_, server)| server)
}

/// The name written at a place, and where it ends. A part may be a jump to an earlier place.
fn name(answer: &[u8], mut at: usize) -> Option<(String, usize)> {
    let mut parts = Vec::new();
    let mut end = None;
    for _ in 0..64 {
        let size = *answer.get(at)? as usize;
        if size == 0 {
            return Some((parts.join("."), end.unwrap_or(at + 1)));
        } else if size >= 0xc0 {
            end = end.or(Some(at + 2));
            at = (size & 0x3f) << 8 | *answer.get(at + 1)? as usize;
        } else {
            parts.push(String::from_utf8_lossy(answer.get(at + 1..at + 1 + size)?).into_owned());
            at += 1 + size;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preferred_mail_server_is_found() {
        let mut answer = vec![0, 1, 0x81, 0x80, 0, 1, 0, 2, 0, 0, 0, 0];
        answer.extend(b"\x07example\x03com\0\0\x0f\0\x01");
        for (preference, server) in [(20, b"\x02b2"), (10, b"\x02a1")] {
            answer.extend([0xc0, 12, 0, 15, 0, 1, 0, 0, 1, 0, 0, 7, 0, preference]);
            answer.extend(server);
            answer.extend([0xc0, 12]);
        }
        assert_eq!(first_mail_server(&answer).unwrap(), "a1.example.com");
        assert_eq!(first_mail_server(&answer[..40]), None);
    }
}
