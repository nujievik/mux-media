mod buf_packets;
mod encoder;
mod header;
mod log_progress;
mod print_info;

use crate::config::{InputMedia, MarkConfigChapters};
use crate::ffmpeg::{self, format};
use crate::media_info::{MarkMediaInfoShortestFileStem, MarkMediaInfoStreamsOrder, StreamsOrder};
use crate::{
    Config, ConfigChaptersTimeRange, MILLISECOND_TIME_BASE, MediaInfo, Msg, MuxError, MuxLogger,
    NewMediaGroupedByStem, Result, TryFinalizeInit, i18n::logs,
};
use buf_packets::BufPackets;
use encoder::EncoderCopy;
use log::{LevelFilter, debug, error, info, warn};
use log_progress::LogProgress;
use rayon::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, path::Path, sync::Mutex};

/// Tries run muxing, taking settings from the arguments that this program was started with
/// (normally passed via the command line).
///
/// # Errors
///
/// 1. Successful exit cases (e.g., `--help`, `--list-targets`, etc.)
///    returns an error with exit code `0`.
///
/// 2. CLI or JSON argument parsing failures
///    returns an error with exit code `2`.
///
/// 3. All other errors return exit code `1`.
///
///    - Critical errors return immediately.
///
///    - Errors while processing current files return an error if `--exit-on-err` is set;
///      otherwise, muxing continues with the next files.
pub fn run() -> Result<()> {
    Msg::set_lang_from_system_locale();

    let mut cfg = Config::try_init()?;
    MuxLogger::init_with_filter(*cfg.log_level);

    if cfg.info {
        print_info::print_info(cfg)?;
        return Err(MuxError::new_ok());
    }

    cfg.try_finalize_init()?;
    init_ffmpeg(&cfg)?;

    let result = cfg.mux_with_count();
    cfg.output.remove_created_dirs();

    result.map(|cnt| match cnt {
        0 => warn!("{}", Msg::NotMuxedAny),
        _ => {
            info!("\n{}: {}", Msg::NumberOfSuccessfullyMuxedFiles, cnt);
            cfg.save_config_or_warn();
        }
    })
}

fn init_ffmpeg(cfg: &Config) -> Result<()> {
    if let Err(e) = ffmpeg::init() {
        cfg.output.remove_created_dirs();
        Err(e.into())
    } else {
        let lvl = match cfg.log_level.0 {
            LevelFilter::Trace => ffmpeg::log::Level::Trace,
            _ => ffmpeg::log::Level::Quiet,
        };
        ffmpeg::log::set_level(lvl);
        Ok(())
    }
}

impl Config {
    /// Tries run muxing.
    ///
    /// # Errors
    /// - **Only if** [`Config::exit_on_err`] is true.
    /// - Returns an error if one occurs during processing.
    // TODO: replace with mux_with_count
    #[inline]
    pub fn mux(&self) -> Result<()> {
        self.mux_with_count().map(|_| ())
    }

    /// Tries run muxing, returning a count of successfully muxed media files.
    ///
    /// # Errors
    /// - **Only if** [`Config::exit_on_err`] is true.
    /// - Returns an error if one occurs during processing.
    pub fn mux_with_count(&self) -> Result<usize> {
        let count = AtomicUsize::new(0);
        let it = Mutex::new(self.input.new_iter_media_grouped_by_stem());

        (0..self.jobs).into_par_iter().try_for_each(|j| {
            let mut mi = MediaInfo::new(self, j);
            loop {
                let Some(media) = it.lock().ok().and_then(|mut it| it.next()) else {
                    return Ok::<(), MuxError>(());
                };
                mux_current_files(self, &count, &mut mi, media)?;
                mi.clear();
            }
        })?;

        remove_input_fonts(self);
        remove_input_empty_dirs(self);

        Ok(count.load(Ordering::Relaxed))
    }
}

fn mux_current_files<'a>(
    cfg: &'a Config,
    count: &AtomicUsize,
    mi: &mut MediaInfo<'a>,
    m: NewMediaGroupedByStem<'a>,
) -> Result<()> {
    info!(
        "{} '{}'...",
        Msg::ProcessingFilesWithNameBegin,
        Path::new(m.stem).display()
    );

    let mut out = cfg.output.dir().join(&m.stem);
    out.add_extension("mkv");

    if out.exists() {
        warn!(
            "{} '{}'. {}",
            Msg::OutputFileAlreadyExists,
            cfg.display(&out),
            Msg::SkippedMux
        );
        return Ok(());
    }

    mi.set_cmn(MarkMediaInfoShortestFileStem, m.stem.into());
    mi.try_insert_many(m.files)?; // returns err on exit_on_err only

    if let Err(err) = mi.try_finalize_init_streams() {
        if cfg.exit_on_err {
            return Err(err);
        } else {
            error!("{}", err);
        }
    }

    if mi.cache.of_files.is_empty() {
        logs::warn_not_out_save_any(mi.cfg, &out);
        return Ok(());
    }

    match mi.mux_files(&out) {
        Ok(()) => {
            count.update(Ordering::Relaxed, Ordering::Relaxed, |x| {
                x.saturating_add(1)
            });
            Ok(())
        }

        Err(err) => {
            if fs::metadata(&out).is_ok_and(|meta| meta.len() == 0) {
                debug!("{} '{}'...", Msg::RemovingEmptyFile, cfg.display(&out));

                if let Err(e) = fs::remove_file(&out) {
                    warn!(
                        "{} '{}': {}",
                        Msg::FailRemoveEmptyFile,
                        cfg.display(&out),
                        e
                    );
                }
            }

            if cfg.exit_on_err {
                Err(err)
            } else {
                error!("{}", err);
                Ok(())
            }
        }
    }
}

impl MediaInfo<'_> {
    /// Tries muxing all files from [`MediaInfo::cache`] to `dest`.
    pub fn mux_files(&mut self, dest: &Path) -> Result<()> {
        let order = self.try_take_cmn(MarkMediaInfoStreamsOrder)?;

        // scope to drop berore overwrite
        {
            let mut octx = format::output(dest)?;
            let (mut icontexts, mut encoders, idx_map) =
                header::write_header(self, &order, &mut octx)?;

            let mut iters: Vec<_> = icontexts
                .iter_mut()
                .map(|opt_ictx| opt_ictx.as_mut().map(|ictx| Box::new(ictx.packets())))
                .collect();
            let mut buf_packets = BufPackets::new(*self.cfg.auto_flags.ts_offsets, &mut iters);

            info!("{} '{}'...", Msg::MuxingTo, self.cfg.display(dest));
            debug!(
                "{}:\n{}",
                Msg::MuxingFiles,
                crate::display_file_list(self.cfg, order.iter_first_entries().map(|x| x.src()))
            );

            let mut log_progress = LogProgress::new(self.cfg, &order);

            while let Some((idx, (ist, mut packet))) = buf_packets.take_minimal() {
                buf_packets.fill_idx(idx);
                log_progress.log(idx, &packet);

                let Some(Some(i)) = idx_map[idx].get(ist.index()) else {
                    continue;
                };
                if let Some(enc) = encoders[*i].as_mut() {
                    enc.process_packet(&mut octx, &mut packet)?;
                }
            }

            add_chapters(self, &order, &icontexts, &mut octx);

            octx.write_trailer()?;
        }

        info!("\r{} '{}'", Msg::SuccessfullyMuxed, self.cfg.display(dest));
        overwrite(self.cfg, dest, &order);

        self.set_cmn(MarkMediaInfoStreamsOrder, order);
        Ok(())
    }
}

fn add_chapters(
    mi: &mut MediaInfo,
    order: &StreamsOrder,
    icontexts: &Vec<Option<format::context::Input>>,
    octx: &mut format::context::Output,
) {
    let cfg = mi.cfg;

    let cfg_chapters = order
        .iter_first_entries()
        .find_map(|ord| mi.path_configs(&ord.key).get(MarkConfigChapters))
        .unwrap_or(&cfg.chapters);

    if cfg_chapters.no_flag {
        return;
    }

    let mut i = 0i64;

    // user-defined chapters has priority
    if let Some(ranges) = cfg_chapters.ranges.as_ref() {
        for r in ranges {
            add_cfg_chapter(octx, i, r);
            i += 1;
        }
        return;
    }

    if let Some(ranges) = mi.chapters.as_ref() {
        for r in ranges {
            add_cfg_chapter(octx, i, r);
            i += 1;
        }
        return;
    }

    for ord in order.iter_first_entries() {
        let Some(ictx) = icontexts[ord.src_num].as_ref() else {
            continue;
        };

        for chp in ictx.chapters() {
            let meta = chp.metadata();
            let title = meta.get("title").map_or("", |v| v);

            if let Err(e) = octx.add_chapter(i, chp.time_base(), chp.start(), chp.end(), title) {
                warn!("fail copy chapter '{}': {}", title, e)
            }
            i += 1;
        }

        if i > 0 {
            break;
        }
    }
}

fn add_cfg_chapter(
    octx: &mut format::context::Output,
    i: i64,
    cfg_chapter: &ConfigChaptersTimeRange,
) {
    let start = cfg_chapter.start.as_millis() as i64;
    let end = cfg_chapter.end.as_millis() as i64;
    let title = cfg_chapter.title.as_ref().map_or("", |v| v);

    if let Err(e) = octx.add_chapter(i, MILLISECOND_TIME_BASE, start, end, title) {
        warn!("fail add chapter '{}': {}", title, e);
    }
}

fn overwrite(cfg: &Config, temp_muxed_file: &Path, order: &StreamsOrder) {
    if !cfg.input.overwrite {
        return;
    }

    info!(
        "{} '{}' {}...",
        Msg::MovingMuxedFile,
        cfg.display(temp_muxed_file),
        Msg::ToInputDirectory
    );

    for x in order.iter_first_entries().filter(|x| !x.is_font_file) {
        remove_input_file(cfg, &x.key);
    }

    let Some(dest_file_name) = temp_muxed_file.file_name() else {
        warn!(
            "{} '{}': fail get file name",
            Msg::FailMoveMuxedFile,
            cfg.display(temp_muxed_file)
        );
        return;
    };
    let dest = cfg.input.dir().join(dest_file_name);

    if fs::rename(temp_muxed_file, &dest).is_err() {
        if let Err(e) = fs::copy(temp_muxed_file, &dest) {
            warn!(
                "{} '{}': {}",
                Msg::FailMoveMuxedFile,
                cfg.display(temp_muxed_file),
                e
            );
            return;
        }
    }

    info!(
        "{} '{}' {} '{}'",
        Msg::MuxedFile,
        cfg.display(temp_muxed_file),
        Msg::SuccessfullyMovedTo,
        cfg.display(&dest),
    );
}

fn remove_input_fonts(cfg: &Config) {
    if !cfg.input.overwrite {
        return;
    }
    if !cfg.is_save_fonts() {
        return;
    }

    info!("{}...", Msg::RemovingInputFonts);

    for f in &cfg.input.fonts {
        remove_input_file(cfg, f);
    }
}

fn remove_input_file(cfg: &Config, f: &Path) {
    debug!("{} '{}'...", Msg::RemovingInputFile, cfg.display(f));
    match fs::remove_file(f) {
        Ok(()) => debug!("{} '{}'", Msg::InputFileSuccessfullyRemoved, cfg.display(f)),
        Err(e) => warn!("{} '{}': {}", Msg::FailRemoveInputFile, cfg.display(f), e),
    }
}

fn remove_input_empty_dirs(cfg: &Config) {
    if !cfg.input.overwrite {
        return;
    }
    let InputMedia::Dir(d) = cfg.input.media.deref() else {
        return;
    };

    info!("{}...", Msg::RemovingInputEmptyDirectories);

    for entry in walkdir::WalkDir::new(&d.dir)
        .min_depth(1)
        .contents_first(true)
        .into_iter()
        .flatten()
        .filter(|entry| !entry.path().starts_with(cfg.output.dir()))
        .filter(|entry| entry.file_type().is_dir())
    {
        let p = entry.path();
        match fs::remove_dir(p) {
            Ok(()) => debug!(
                "{} '{}'",
                Msg::EmptyDirectorySuccessfullyRemoved,
                cfg.display(p)
            ),
            Err(e) => warn!("{} '{}': {}", Msg::FailRemoveDirectory, cfg.display(p), e),
        }
    }
}
