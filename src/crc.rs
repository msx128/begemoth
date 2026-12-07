// crc32fast crate exists
const POLY: u32 = 0xEDB88320;
const CRC32_MASK: u32 = 0xFFFFFFFF;

pub fn calculate_crc32(bs: &[u8]) -> u32 {
    let mut crc = CRC32_MASK;
    for b in bs {
        crc ^= *b as u32;
        for _ in 0..8 {
            if crc & 1 == 1 {
                crc = (crc >> 1) ^ POLY;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ CRC32_MASK
}

pub fn checksum(bs: &[u8], r: u32) -> bool {
    calculate_crc32(bs) == r
}