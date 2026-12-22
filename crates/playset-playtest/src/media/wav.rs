pub fn encode_wav(interleaved_stereo: &[f32], sample_rate: u32) -> Vec<u8> {
    let n = interleaved_stereo.len() + (interleaved_stereo.len() & 1);
    let data_len = (n * 2) as u32;
    let mut o = Vec::with_capacity(44 + n * 2);
    o.extend_from_slice(b"RIFF");
    o.extend_from_slice(&(36 + data_len).to_le_bytes());
    o.extend_from_slice(b"WAVEfmt ");
    o.extend_from_slice(&16u32.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&2u16.to_le_bytes());
    o.extend_from_slice(&sample_rate.to_le_bytes());
    o.extend_from_slice(&(sample_rate * 4).to_le_bytes());
    o.extend_from_slice(&4u16.to_le_bytes());
    o.extend_from_slice(&16u16.to_le_bytes());
    o.extend_from_slice(b"data");
    o.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..n {
        let v = interleaved_stereo.get(i).copied().unwrap_or(0.0);
        let v = if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
        o.extend_from_slice(&((v * 32767.0).round() as i16).to_le_bytes());
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_and_clamping() {
        let w = encode_wav(&[0.0, 1.0, -2.0, 0.5, f32::NAN], 48000);
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes([w[40], w[41], w[42], w[43]]), 12);
        assert_eq!(w.len(), 56);
        let s = |i: usize| i16::from_le_bytes([w[44 + i * 2], w[45 + i * 2]]);
        assert_eq!((s(0), s(1), s(2), s(3), s(4), s(5)), (0, 32767, -32767, 16384, 0, 0));
    }
}
