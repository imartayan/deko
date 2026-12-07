/// Compression format.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(test, derive(arbitrary::Arbitrary))]
pub enum Format {
    /// No encoding.
    Verbatim,
    /// Gzip encoding.
    #[cfg(any(feature = "flate2", feature = "sirocco"))]
    Gz,
    /// Bzip2 encoding.
    #[cfg(feature = "bzip2")]
    Bz,
    /// Zlib encoding.
    #[cfg(any(feature = "flate2", feature = "sirocco"))]
    Zlib,
    /// XZ encoding.
    #[cfg(feature = "xz")]
    Xz,
    /// Zstd encoding.
    #[cfg(feature = "zstd")]
    Zstd,
}
