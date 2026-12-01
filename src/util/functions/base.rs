use crate::errors::{ParseErrorKind, MAX_ALLOCATION_SIZE_WRATH};
use std::io::Read;

/// Reads a C string up to its terminator, which it consumes. A string without one is refused.
pub fn read_c_string_to_vec<R: Read>(r: &mut R) -> Result<Vec<u8>, std::io::Error> {
    let mut v = Vec::new();
    loop {
        match read_u8_le(r)? {
            0 => return Ok(v),
            byte => v.push(byte),
        }
    }
}

/// Reads a C string of `size` bytes including its terminator. A size of 0 or a last byte that is
/// not 0 is refused.
pub fn read_sized_c_string_to_vec<R: Read>(
    r: &mut R,
    size: u32,
) -> Result<Vec<u8>, ParseErrorKind> {
    if u64::from(size) > MAX_ALLOCATION_SIZE_WRATH {
        return Err(ParseErrorKind::AllocationTooLargeError(size.into()));
    }
    let Some(length) = size.checked_sub(1) else {
        return Err(ParseErrorKind::InvalidSize);
    };

    let mut v = vec![0_u8; length as usize];
    r.read_exact(&mut v)?;

    if read_u8_le(r)? != 0 {
        return Err(ParseErrorKind::InvalidSize);
    }

    Ok(v)
}

pub fn read_bool_u8<R: Read>(r: &mut R) -> Result<bool, std::io::Error> {
    let v = read_u8_le(r)?;

    Ok(match v {
        0 => false,
        1 => true,
        v => panic!("invalid integer for bool: {v}"),
    })
}

#[allow(unused)]
pub fn read_bool_u16<R: Read>(r: &mut R) -> Result<bool, std::io::Error> {
    let v = read_u16_le(r)?;

    Ok(match v {
        0 => false,
        1 => true,
        v => panic!("invalid integer for bool: {v}"),
    })
}

pub fn read_bool_u32<R: Read>(r: &mut R) -> Result<bool, std::io::Error> {
    let v = read_u32_le(r)?;

    Ok(match v {
        0 => false,
        1 => true,
        v => panic!("invalid integer for bool: {v}"),
    })
}

pub fn read_u8_le<R: Read>(r: &mut R) -> Result<u8, std::io::Error> {
    let mut v = [0_u8; 1];
    r.read_exact(&mut v)?;
    Ok(u8::from_le_bytes(v))
}

pub fn read_u16_le<R: Read>(r: &mut R) -> Result<u16, std::io::Error> {
    let mut v = [0_u8; 2];
    r.read_exact(&mut v)?;
    Ok(u16::from_le_bytes(v))
}

#[cfg(feature = "sync")]
pub fn read_u16_be<R: Read>(r: &mut R) -> Result<u16, std::io::Error> {
    let mut v = [0_u8; 2];
    r.read_exact(&mut v)?;
    Ok(u16::from_be_bytes(v))
}

pub fn read_u32_le<R: Read>(r: &mut R) -> Result<u32, std::io::Error> {
    let mut v = [0_u8; 4];
    r.read_exact(&mut v)?;
    Ok(u32::from_le_bytes(v))
}

pub fn read_u64_le<R: Read>(r: &mut R) -> Result<u64, std::io::Error> {
    let mut v = [0_u8; 8];
    r.read_exact(&mut v)?;
    Ok(u64::from_le_bytes(v))
}

pub fn read_i32_le<R: Read>(r: &mut R) -> Result<i32, std::io::Error> {
    let mut v = [0_u8; 4];
    r.read_exact(&mut v)?;
    Ok(i32::from_le_bytes(v))
}

pub fn read_f32_le<R: Read>(r: &mut R) -> Result<f32, std::io::Error> {
    let mut v = [0_u8; 4];
    r.read_exact(&mut v)?;
    Ok(f32::from_le_bytes(v))
}

pub const fn u16s_to_u32(high: u16, low: u16) -> u32 {
    (high as u32) << 16 | low as u32
}

pub const fn u32_to_u16s(a: u32) -> (u16, u16) {
    let low = a as u16;
    let high = ((a & (u16::MAX as u32) << 16) >> 16) as u16;

    (high, low)
}

#[cfg(test)]
mod c_string_tests {
    use super::{read_c_string_to_vec, read_sized_c_string_to_vec, read_u32_le};

    #[test]
    fn a_c_string_longer_than_256_bytes_is_read_whole_and_the_next_field_after_it() {
        let mut body = vec![b'b'; 500];
        body.push(0);
        body.extend(100_000u32.to_le_bytes());
        let mut r = body.as_slice();
        assert_eq!(read_c_string_to_vec(&mut r).unwrap(), vec![b'b'; 500]);
        assert_eq!(read_u32_le(&mut r).unwrap(), 100_000);
        assert!(r.is_empty());
    }

    #[test]
    fn a_c_string_without_a_terminator_is_refused() {
        let mut r = &b"no end"[..];
        assert!(read_c_string_to_vec(&mut r).is_err());
    }

    #[test]
    fn a_sized_c_string_needs_a_size_and_a_zero_terminator() {
        assert_eq!(read_sized_c_string_to_vec(&mut &b"ab\0"[..], 3).unwrap(), b"ab");
        assert!(read_sized_c_string_to_vec(&mut &b"ab\0"[..], 0).is_err());
        assert!(read_sized_c_string_to_vec(&mut &b"abc"[..], 3).is_err());
        assert!(read_sized_c_string_to_vec(&mut &b"ab\x01"[..], 3).is_err());
    }
}
