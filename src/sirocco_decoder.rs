use std::io::BufRead;
use std::io::Error;
use std::io::Read;

use sirocco::inflate::Reader;
use sirocco::Format;

/// Multi-member gzip decoder wrapping [`sirocco::inflate::Reader`].
pub(crate) struct MultiGzDecoder<R> {
    // Always `Some` except transiently inside `next_member`.
    inner: Option<Reader<R>>,
}

impl<R: BufRead> MultiGzDecoder<R> {
    pub(crate) fn new(reader: R) -> Self {
        Self {
            inner: Some(Reader::new(Format::Gzip, reader)),
        }
    }

    pub(crate) fn get_ref(&self) -> &R {
        match self.inner {
            Some(ref r) => r.get_ref(),
            None => unreachable!(),
        }
    }

    pub(crate) fn get_mut(&mut self) -> &mut R {
        self.reader_mut().get_mut()
    }

    pub(crate) fn into_inner(self) -> R {
        match self.inner {
            Some(r) => r.into_inner(),
            None => unreachable!(),
        }
    }

    fn reader_mut(&mut self) -> &mut Reader<R> {
        match self.inner {
            Some(ref mut r) => r,
            None => unreachable!(),
        }
    }

    /// Starts the next gzip member if more bytes remain, or returns `Ok(false)` at EOF.
    fn next_member(&mut self) -> Result<bool, Error> {
        if self.get_mut().fill_buf()?.is_empty() {
            return Ok(false);
        }
        let Some(reader) = self.inner.take() else {
            unreachable!()
        };
        self.inner = Some(Reader::new(Format::Gzip, reader.into_inner()));
        Ok(true)
    }
}

impl<R: BufRead> Read for MultiGzDecoder<R> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            let n = self.reader_mut().read(buf)?;
            if n != 0 {
                return Ok(n);
            }
            if !self.next_member()? {
                return Ok(0);
            }
        }
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, Error> {
        let mut total = 0;
        loop {
            total += self.reader_mut().read_to_end(buf)?;
            if !self.next_member()? {
                return Ok(total);
            }
        }
    }
}

pub(crate) mod read {
    use std::io::BufReader;

    use super::*;

    pub(crate) struct MultiGzDecoder<R>(super::MultiGzDecoder<BufReader<R>>);

    impl<R: Read> MultiGzDecoder<R> {
        pub(crate) fn new(reader: R) -> Self {
            Self(super::MultiGzDecoder::new(BufReader::new(reader)))
        }

        pub(crate) fn get_ref(&self) -> &R {
            self.0.get_ref().get_ref()
        }

        pub(crate) fn get_mut(&mut self) -> &mut R {
            self.0.get_mut().get_mut()
        }

        pub(crate) fn into_inner(self) -> R {
            self.0.into_inner().into_inner()
        }
    }

    impl<R: Read> Read for MultiGzDecoder<R> {
        fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
            self.0.read(buf)
        }

        fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, Error> {
            self.0.read_to_end(buf)
        }
    }

    pub(crate) struct Reader<R>(super::Reader<BufReader<R>>);

    impl<R: Read> Reader<R> {
        pub(crate) fn new(format: Format, reader: R) -> Self {
            Self(super::Reader::new(format, BufReader::new(reader)))
        }

        pub(crate) fn get_ref(&self) -> &R {
            self.0.get_ref().get_ref()
        }

        pub(crate) fn get_mut(&mut self) -> &mut R {
            self.0.get_mut().get_mut()
        }

        pub(crate) fn into_inner(self) -> R {
            self.0.into_inner().into_inner()
        }
    }

    impl<R: Read> Read for Reader<R> {
        fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
            self.0.read(buf)
        }

        fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, Error> {
            self.0.read_to_end(buf)
        }

        fn read_to_string(&mut self, buf: &mut String) -> Result<usize, Error> {
            self.0.read_to_string(buf)
        }
    }
}
