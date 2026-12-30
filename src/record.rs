use std::io::{self, Write, Read};

const OP_SET: u8 = 1;
const OP_DELETE: u8 = 2;

const MAX_KEY_SIZE: usize = 1024; //1 KB
const MAX_VALUE_SIZE: usize = 10 * 1024 * 1024; // 10 MB

pub enum Record {
    Set {
        key: String,
        value: String,
    },
    Delete {
        key: String,
    },
}

pub fn write_set(writer: &mut impl Write, key: &str, value: &str) -> io::Result<()> { // Use writer so that file system operations are not needed
    if key.len() > MAX_KEY_SIZE || value.len() > MAX_VALUE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Record (key or value) exceeds maximum size",
        ));
    }

    let key_len = key.len() as u32;
    let value_len = value.len() as u32;

    // Operation - 1 byte, Key length - 4 bytes, Value length - 4 bytes, Key/Value - var bytes, little endian
    writer.write_all(&[OP_SET])?; // Write_all expects byte slice, so represent as array slice
    writer.write_all(&key_len.to_le_bytes())?;
    writer.write_all(&value_len.to_le_bytes())?;
    writer.write_all(key.as_bytes())?;
    writer.write_all(value.as_bytes())?;

    return Ok(()); // indicate success because of result return type
}

pub fn write_delete(writer: &mut impl Write, key: &str) -> io::Result<()> {
    if key.len() > MAX_KEY_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Record (key) exceeds maximum size",
        ));
    }

    let key_len = key.len() as u32;

    // Operation - 1 byte, Key length - 4 bytes, Key - var bytes, little endian
    writer.write_all(&[OP_DELETE])?; // Write_all expects byte slice, so represent as array slice
    writer.write_all(&key_len.to_le_bytes())?;
    writer.write_all(key.as_bytes())?;

    return Ok(());
}

// --------- Deserialization --------- //

fn read_u32(reader: &mut impl Read) -> io::Result<u32> { // Helper to read key/value 32 bit lengths
    let mut buffer: [u8; 4] = [0, 0, 0, 0];
    let result = reader.read_exact(&mut buffer);

    match result {
        Ok(()) => {}
        Err(error) => {
            return Err(error);
        }
    }

    let number: u32 = u32::from_le_bytes(buffer);
    return Ok(number);
}

fn read_string(reader: &mut impl Read, length: usize, max_length: usize) -> io::Result<String> { // Read a string of specified length
    if length > max_length {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "String exceeds maximum size",
        ));
    }

    let mut buffer = vec![0u8; length]; // 0 but specificall u8 type
    reader.read_exact(&mut buffer)?;

    let result = String::from_utf8(buffer);
    match result {
        Ok(string) => return Ok(string),
        Err(error) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                error,
            ));
        }
    }
}

pub fn read_record(reader: &mut impl Read) -> io::Result<Option<Record>> { // Public func to read full record
    let mut operation: [u8; 1] = [0];
    let result = reader.read_exact(&mut operation);

    match result {
        Ok(()) => {}
        Err(error) => {
            if error.kind() == io::ErrorKind::UnexpectedEof { // Fix for end of file while recovering log
                return Ok(None);
            }

            return Err(error);
        }
    }

    match operation[0] {
        OP_SET => {
            let key_len = read_u32(reader)? as usize; // as usize because read_string dynamically allocates vector of specific len
            let value_len = read_u32(reader)? as usize;

            let key = read_string(reader, key_len, MAX_KEY_SIZE)?;
            let value = read_string(reader, value_len, MAX_VALUE_SIZE)?;
            return Ok(Some(Record::Set { key, value }));
        }

        OP_DELETE => {
            let key_len = read_u32(reader)? as usize;

            let key = read_string(reader, key_len, MAX_KEY_SIZE)?;
            return Ok(Some(Record::Delete { key }));
        }

        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unknown operation",
            ));
        }
    }
}
