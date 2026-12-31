use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write, Seek, SeekFrom};

pub const PAGE_SIZE: usize = 4096;

pub struct Pager {
    file: File,
    page_count: u64,
}

impl Pager {
    pub fn open(path: &str) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;

        let file_size = file.metadata()?.len();

        if file_size % PAGE_SIZE as u64 != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid database file size",
            ));
        }

        let page_count = file_size / PAGE_SIZE as u64;

        return Ok(Self {
            file,
            page_count,
        });
    }

    pub fn allocate_page(&mut self) -> io::Result<u64> {
        let page_id = self.page_count;
        self.file.seek(SeekFrom::End(0))?;

        let empty_page = [0u8; PAGE_SIZE];
        self.file.write_all(&empty_page)?;
        self.page_count += 1;

        return Ok(page_id);
    }

    pub fn read_page(&mut self, page_id: u64) -> io::Result<[u8; PAGE_SIZE]> {
        if page_id >= self.page_count {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid page ID",
            ));
        }

        let offset = page_id * PAGE_SIZE as u64;
        self.file.seek(SeekFrom::Start(offset))?;

        let mut buffer = [0u8; PAGE_SIZE];
        self.file.read_exact(&mut buffer)?;

        return Ok(buffer);
    }

    pub fn write_page(&mut self, page_id: u64, data: &[u8; PAGE_SIZE]) -> io::Result<()> {
        if page_id >= self.page_count {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid page ID",
            ));
        }

        let offset = page_id * PAGE_SIZE as u64;
        self.file.seek(SeekFrom::Start(offset))?;

        self.file.write_all(data)?;

        return Ok(());
    }
}