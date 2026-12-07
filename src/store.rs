use super::crc;
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::path::Path;

const HEADER_LEN: usize = 9;

#[derive(Debug)]
pub enum MyError {
    CrazyHamburger,
    Corruption(u64),
    NotFound,
    InvalidInput,
    Io(io::Error),
}

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for MyError {}

impl From<io::Error> for MyError {
    fn from(value: io::Error) -> Self {
        MyError::Io(value)
    }
}

pub struct Store {
    file: File,
    map: HashMap<Vec<u8>, Position>,
}

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub offset: u64,
    pub len: u64,
}
/*
file structure:
crc,grave,klen,vlen,k,v
in bytes 4 1 2 2 klen vlen
*/

impl Store {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, MyError> {
        let map = HashMap::<Vec<u8>, Position>::new();
        let file = File::options()
            .read(true)
            .append(true)
            .create(true)
            .open(path)?;
        let mut store = Store { file, map };
        store.read()?;
        Ok(store)
    }

    fn read(&mut self) -> Result<(), MyError> {
        let len = self.file.metadata()?.len();
        let mut reader = BufReader::new(&mut self.file);
        let mut start_buf: [u8; HEADER_LEN] = [0; 9];
        let mut offset = 0u64;

        while offset < len {
            reader.read_exact(&mut start_buf)?;
            let crc = u32::from_le_bytes(start_buf[0..4].try_into().unwrap());
            let grave = start_buf[4];
            let klen = u16::from_le_bytes(start_buf[5..7].try_into().unwrap());
            let vlen = u16::from_le_bytes(start_buf[7..9].try_into().unwrap());

            if grave > 1 {
                return Err(MyError::Corruption(offset));
            }

            if offset + klen as u64 + vlen as u64 > len {
                return Err(MyError::Corruption(offset));
            }

            let mut kval = vec![0u8; klen as usize];
            let mut vval = vec![0u8; vlen as usize];
            reader.read_exact(&mut kval)?;
            reader.read_exact(&mut vval)?;

            let check: Vec<u8> = [&start_buf[4..9], &kval, &vval].concat();
            if !crc::checksum(&check, crc) {
                return Err(MyError::Corruption(offset));
            }

            if grave == 0 {
                self.map.insert(
                    kval,
                    Position {
                        offset,
                        len: 9u64 + klen as u64 + vlen as u64,
                    },
                );
            } else {
                self.map.remove(&kval);
            }
            offset += HEADER_LEN as u64 + klen as u64 + vlen as u64;
        }
        if offset > len {
            return Err(MyError::CrazyHamburger);
        }
        Ok(())
    }

    pub fn put(&mut self, key: &[u8], value: &[u8]) -> Result<(), MyError> {
        let n = key.len();
        let m = key.len();
        if n > 0xFFFF || m > 0xFFFF {
            return Err(MyError::InvalidInput);
        }
        let n = n as u16;
        let m = m as u16;

        let mut bs = Vec::<u8>::with_capacity((5 + n + m) as usize);
        bs.push(0u8);
        bs.extend_from_slice(&n.to_le_bytes());
        bs.extend_from_slice(&m.to_le_bytes());
        bs.extend_from_slice(key);
        bs.extend_from_slice(value);

        let crcm = crc::calculate_crc32(&bs);
        let bts = {
            let mut bts = Vec::<u8>::with_capacity((9 + n + m) as usize);
            bts.extend_from_slice(&crcm.to_le_bytes());
            bts.append(&mut bs);
            bts
        };

        let offset = self.file.metadata()?.len();

        self.file.write_all(&bts)?;
        /* maybe if error trunckate file to saved offset
        idk if this call on metadata would give offset when i first time opened it or it changing dynamicaly
        if second then there should be static value in store */
        self.map.insert(
            key.to_vec(),
            Position {
                offset,
                len: (9 + n + m) as u64,
            },
        );
        Ok(())
    }

    pub fn get(&self, key: &[u8]) -> Option<Position> {
        self.map.get(key).copied()
    }
    /*seek moves inner file cursor
    there is specific OS oriented function for desired behavior
    considering append flag on file, every write would be on the end
    so cursor placement doesn't matter */
    pub fn remove(&mut self, key: &[u8]) -> Result<(), MyError> {
        if !self.map.contains_key(key) {
            return Err(MyError::NotFound)
        }

        let klen = u16::try_from(key.len()).map_err(|_| MyError::InvalidInput)?;

        let mut buf = vec![0u8, 0, 0, 0, 1,];
        buf.extend_from_slice(&klen.to_le_bytes());
        buf.extend_from_slice(&0u8.to_le_bytes());
        buf.extend_from_slice(key);
        
        let crcm = crc::calculate_crc32(&buf[4..]).to_le_bytes();
        buf[..4].copy_from_slice(&crcm);

        self.file.write_all(&buf)?;
        self.map.remove(key);
        Ok(())
    }
}
