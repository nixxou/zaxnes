//! JRA-PAT's information centre line format (bank 3: `$AF40` sends, `$AFA2` checks): the
//! message as it is, `$03`, the 16-bit checksum as four hex digits, `$0D`; the message starts
//! after a `$02`. The checksum is the negated sum of the message and the `$03` taken as
//! big-endian 16-bit words (an odd last byte is the high byte of a word).

/// Start of a frame.
pub const STX: u8 = 0x02;
/// End of the message.
pub const ETX: u8 = 0x03;
/// End of a frame.
pub const CR: u8 = 0x0D;

/// The checksum of a message.
#[must_use]
pub fn checksum(message: &[u8]) -> u16 {
    let mut bytes = message.to_vec();
    bytes.push(ETX);
    let sum = bytes.chunks(2).fold(0u16, |sum, word| {
        let high = u16::from(word[0]) << 8;
        let low = word.get(1).copied().map_or(0, u16::from);
        sum.wrapping_add(high | low)
    });
    sum.wrapping_neg()
}

/// A whole frame for a message.
#[must_use]
pub fn frame(message: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(message.len() + 7);
    bytes.push(STX);
    bytes.extend_from_slice(message);
    bytes.push(ETX);
    bytes.extend_from_slice(format!("{:04X}", checksum(message)).as_bytes());
    bytes.push(CR);
    bytes
}

/// A frame's message, `None` when the checksum is wrong. `frame` runs from `$02` to `$0D`.
#[must_use]
pub fn message(frame: &[u8]) -> Option<&[u8]> {
    let body = frame.strip_prefix(&[STX])?.strip_suffix(&[CR])?;
    let (message, rest) = body.split_at(body.iter().rposition(|&b| b == ETX)?);
    let sent = u16::from_str_radix(std::str::from_utf8(rest.get(1..)?).ok()?, 16).ok()?;
    (sent == checksum(message)).then_some(message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cartridges_request_checks() {
        // "Meetings" from the information menu, as JRA-PAT sent it.
        let mut message = vec![0x30, 0x31];
        message.extend_from_slice(&[0; 10]);
        message.extend_from_slice(&[0x00, 0x30]);
        message.extend_from_slice(&[0; 16]);
        message.extend_from_slice(&[0x00, 0x21, 0x23, 0x18, 0x13, 0x32, 0x36, 0x2F]);
        assert_eq!(checksum(&message), 0x6005);
        let framed = frame(&message);
        assert!(framed.ends_with(b"\x036005\r"));
        assert_eq!(super::message(&framed), Some(&message[..]));
    }
}
