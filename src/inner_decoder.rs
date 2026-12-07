macro_rules! import_decoders {
    (Read) => {
        #[cfg(feature = "sirocco")]
        use crate::sirocco_decoder::read::{MultiGzDecoder, Reader as ZlibDecoder};
        #[cfg(feature = "bzip2")]
        use bzip2::read::BzDecoder;
        #[cfg(all(feature = "flate2", not(feature = "sirocco")))]
        use flate2::read::{MultiGzDecoder, ZlibDecoder};
        #[cfg(feature = "xz")]
        use xz::read::XzDecoder;
        // TODO ???
        #[cfg(feature = "zstd")]
        use zstd::stream::read::Decoder as ZstdDecoder;
    };
    (BufRead) => {
        #[cfg(feature = "sirocco")]
        use crate::sirocco_decoder::MultiGzDecoder;
        #[cfg(feature = "bzip2")]
        use bzip2::bufread::BzDecoder;
        #[cfg(all(feature = "flate2", not(feature = "sirocco")))]
        use flate2::bufread::{MultiGzDecoder, ZlibDecoder};
        #[cfg(feature = "sirocco")]
        use sirocco::inflate::Reader as ZlibDecoder;
        #[cfg(feature = "xz")]
        use xz::bufread::XzDecoder;
        #[cfg(feature = "zstd")]
        use zstd::stream::read::Decoder as ZstdDecoder;
    };
}

pub(crate) use import_decoders;

macro_rules! define_inner_decoder {
    ($trait: ident) => {
        crate::import_decoders!($trait);

        enum InnerDecoder<R: $trait> {
            Empty(Empty),
            Reader(R),
            #[cfg(any(feature = "flate2", feature = "sirocco"))]
            Gz(MultiGzDecoder<R>),
            #[cfg(feature = "bzip2")]
            Bz(BzDecoder<R>),
            #[cfg(any(feature = "flate2", feature = "sirocco"))]
            Zlib(ZlibDecoder<R>),
            #[cfg(feature = "xz")]
            Xz(XzDecoder<R>),
            #[cfg(feature = "zstd")]
            Zstd(crate::zstd_decoder!($trait, R)),
        }

        impl<R: $trait> InnerDecoder<MagicReader<R>> {
            fn new(
                mut reader: MagicReader<R>,
                fail_on_unknown_format: bool,
            ) -> Result<Self, Error> {
                let magic = reader.read_magic()?;
                let magic = if crate::needs_more_magic(magic) {
                    reader.read_magic_slow()?
                } else {
                    magic
                };
                match magic {
                    #[cfg(feature = "xz")]
                    magic if magic.starts_with(crate::XZ_MAGIC) => {
                        Ok(InnerDecoder::Xz(XzDecoder::new_multi_decoder(reader)))
                    }
                    #[cfg(feature = "zstd")]
                    magic if magic.starts_with(crate::ZSTD_MAGIC) => Ok(InnerDecoder::Zstd(
                        crate::zstd_decoder_new!($trait, reader)?,
                    )),
                    #[cfg(any(feature = "flate2", feature = "sirocco"))]
                    magic if magic.starts_with(crate::GZ_MAGIC) => {
                        Ok(InnerDecoder::Gz(MultiGzDecoder::new(reader)))
                    }
                    #[cfg(feature = "bzip2")]
                    magic if magic.starts_with(crate::BZ_MAGIC) => {
                        Ok(InnerDecoder::Bz(BzDecoder::new(reader)))
                    }
                    #[cfg(all(feature = "flate2", not(feature = "sirocco")))]
                    [cmf, flg, ..] if crate::is_zlib_header(*cmf, *flg) => {
                        Ok(InnerDecoder::Zlib(ZlibDecoder::new(reader)))
                    }
                    #[cfg(feature = "sirocco")]
                    [cmf, flg, ..] if crate::is_zlib_header(*cmf, *flg) => Ok(InnerDecoder::Zlib(
                        ZlibDecoder::new(sirocco::Format::Zlib, reader),
                    )),
                    // TODO pbzx
                    _ if fail_on_unknown_format => Err(Error::new(
                        ErrorKind::InvalidData,
                        "unknown compression format",
                    )),
                    _ => Ok(InnerDecoder::Reader(reader)),
                }
            }
        }
    };
}

pub(crate) use define_inner_decoder;

macro_rules! zstd_decoder_new {
    (BufRead, $reader: ident) => {
        ZstdDecoder::with_buffer($reader)
    };
    (Read, $reader: ident) => {
        ZstdDecoder::new($reader)
    };
}

pub(crate) use zstd_decoder_new;

macro_rules! zstd_decoder {
    (BufRead, $r: ident) => {
        ZstdDecoder<'static, $r>
    };
    (Read, $r: ident) => {
        ZstdDecoder<'static, std::io::BufReader<$r>>
    };
}

pub(crate) use zstd_decoder;

macro_rules! zstd_get_ref {
    (BufRead, $r: ident) => {
        $r.get_ref().get_ref()
    };
    (Read, $r: ident) => {
        $r.get_ref().get_ref().get_ref()
    };
}

pub(crate) use zstd_get_ref;

macro_rules! zstd_get_mut {
    (BufRead, $r: ident) => {
        $r.get_mut().get_mut()
    };
    (Read, $r: ident) => {
        $r.get_mut().get_mut().get_mut()
    };
}

pub(crate) use zstd_get_mut;

macro_rules! zstd_into_inner {
    (BufRead, $r: ident) => {
        $r.finish().into_inner()
    };
    (Read, $r: ident) => {
        $r.finish().into_inner().into_inner()
    };
}

pub(crate) use zstd_into_inner;
