pub(crate) mod cache;
mod finalize;
mod is_signs;
mod lazy_fields;

pub use cache::{
    MediaInfoCache, MediaInfoCacheOfFile, MediaInfoCacheOfGroup,
    durations::VideoAndAudioDurations,
    streams_order::{StreamsOrder, StreamsOrderItem},
};
pub use lazy_fields::{
    MarkMediaInfoPathTail, MarkMediaInfoRelativeUpmost, MarkMediaInfoShortestFileStem,
    MarkMediaInfoStreams, MarkMediaInfoStreamsOrder, MarkMediaInfoVideoAndAudioDurations,
};

use crate::{ArcPathBuf, Config, ConfigChaptersTimeRange, Result, config::PathConfigs, i18n::logs};
use cache::CacheState::{self, *};
use rayon::prelude::*;
use std::path::Path;

/// Extracts and caches a media information.
///
/// User-defined settings from [`MediaInfo::cfg`] take precedence over extracted values.
#[derive(Debug)]
#[non_exhaustive]
pub struct MediaInfo<'a> {
    pub cfg: &'a Config,
    pub cache: MediaInfoCache<'a>,
    /// Job number. Separates access to temp files.
    pub job: u8,
    buf: Option<Box<[u8]>>,
    // TODO: move to StremsOrder::chapters
    pub(crate) chapters: Option<Vec<ConfigChaptersTimeRange>>,
}

impl<'a> MediaInfo<'a> {
    pub fn new(cfg: &'a Config, job: u8) -> MediaInfo<'a> {
        MediaInfo {
            cfg,
            cache: Default::default(),
            job,
            buf: None,
            chapters: None,
        }
    }

    pub fn path_configs(&mut self, src: &Path) -> PathConfigs<'a> {
        let cfg = self.cfg;
        self.cache
            .caching_file_cache(src)
            .caching_path_configs(cfg, src)
    }
}

impl MediaInfo<'_> {
    pub(crate) fn buffer_mut(&mut self) -> &mut [u8] {
        const BUF_SIZE: usize = 1024 * 128; // 128 KiB
        self.buf
            .get_or_insert_with(|| vec![0; BUF_SIZE].into_boxed_slice())
    }

    /// Clears caches.
    #[inline]
    pub fn clear(&mut self) {
        self.cache.of_group = MediaInfoCacheOfGroup::default();
        self.cache.of_files.clear();
        self.chapters = None;
    }

    /// Tries insert a `src` file into the cache.
    ///
    /// Returns `Ok` if [`MediaInfoCacheOfFile::streams`] for `src` is already cached.
    ///
    /// # Errors
    ///
    /// - Fail build [`MediaInfoCacheOfFile::streams`].
    pub fn try_insert(&mut self, src: impl Into<ArcPathBuf> + AsRef<Path>) -> Result<()> {
        match self.try_key_cache_to_insert(src, true, self.cache.of_files.is_empty()) {
            Ok(Some((key, cache))) => {
                self.cache.of_files.insert(key, cache);
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Tries insert multiple `sources` files into the cache.
    ///
    /// Returns `Ok` if [`MediaInfoCacheOfFile::streams`] for `sources` is already cached.
    ///
    /// # Errors
    ///
    /// - **Only if** [`MediaInfo::cfg`] `exit_on_err` is `true`.
    ///
    /// - Fail build [`MediaInfoCacheOfFile::streams`] for a source.
    ///
    /// # Logging
    ///
    /// - **Only if** [`log`] is initialized with at least [`LevelFilter::Warn`](
    ///   log::LevelFilter::Warn) and [`MediaInfo::cfg`] `exit_on_err` is `false`.
    ///
    /// - Warning: Fail build [`MediaInfoCacheOfFile::streams`] for a source.
    pub fn try_insert_many(
        &mut self,
        sources: impl IntoParallelIterator<Item = impl Into<ArcPathBuf> + AsRef<Path>>,
    ) -> Result<()> {
        let exit_on_err = self.cfg.exit_on_err;
        let cache_is_empty = self.cache.of_files.is_empty();

        let it = sources.into_par_iter().filter_map(|src| {
            match self.try_key_cache_to_insert(src, exit_on_err, cache_is_empty) {
                Ok(Some((key, cache))) => Some(Ok((key, cache))),
                Ok(None) => None,
                Err(e) => Some(Err(e)),
            }
        });

        self.cache.of_files.extend(it.collect::<Result<Vec<_>>>()?);
        Ok(())
    }
}

impl<'a> MediaInfo<'a> {
    #[inline]
    fn try_key_cache_to_insert(
        &self,
        src: impl Into<ArcPathBuf> + AsRef<Path>,
        exit_on_err: bool,
        cache_is_empty: bool,
    ) -> Result<Option<(ArcPathBuf, MediaInfoCacheOfFile<'a>)>> {
        let m = src.as_ref();

        let k_cache = if cache_is_empty {
            None
        } else {
            let k_cache = self.cache.of_files.get_key_value(m);

            if k_cache.is_some_and(|(_, c)| c.streams.is_cached()) {
                return Ok(None);
            }
            k_cache
        };

        match self.build_streams(m) {
            Ok(streams) => {
                let (k, mut cache) = match k_cache {
                    Some((k, c)) => (k.clone(), c.clone()),
                    None => (src.into(), MediaInfoCacheOfFile::default()),
                };
                cache.streams = CacheState::Cached(streams);
                Ok(Some((k, cache)))
            }
            Err(e) if exit_on_err => Err(e),
            Err(e) => {
                logs::warn_not_recognized_media(self.cfg, m, e);
                Ok(None)
            }
        }
    }
}
