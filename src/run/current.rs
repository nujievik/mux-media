use crate::media_info::MarkMediaInfoShortestFileStem;
use crate::{ArcPathBuf, Config, MediaInfo, MuxError, NewMediaGroupedByStem, Result, i18n::logs};
use log::error;
use std::{ffi::OsString, path::Path};

pub fn mux_current_files<'a>(
    cfg: &'a Config,
    mi: &mut MediaInfo<'a>,
    m: NewMediaGroupedByStem<'a>,
) -> Result<()> {
    let mut out = cfg.output.dir().join(&m.stem);
    out.add_extension("mkv");

    match init_current_files(mi, m.stem.into(), m.files, &out) {
        MuxCurrent::Ok(()) => (),
        MuxCurrent::Continue => return Ok(()),
        MuxCurrent::Err(e) => return Err(e),
    }

    match mi.mux_files(&out) {
        Ok(()) => (),
        Err(e) if cfg.exit_on_err => return Err(e),
        Err(e) => error!("{}", e),
    };

    Ok(())
}

fn init_current_files<'a>(
    mi: &mut MediaInfo<'a>,
    stem: OsString,
    files: Vec<&'a ArcPathBuf>,
    out: &Path,
) -> MuxCurrent<()> {
    if out.exists() {
        logs::warn_file_is_already_exists(mi.cfg, out);
        return MuxCurrent::Continue;
    }

    mi.set_cmn(MarkMediaInfoShortestFileStem, stem);

    if let Err(e) = mi
        .try_insert_many(files)
        .and_then(|_| mi.try_finalize_init_streams())
    {
        return Err(e).into();
    }

    if mi.cache.of_files.is_empty() {
        logs::warn_not_out_save_any(mi.cfg, out);
        MuxCurrent::Continue
    } else {
        MuxCurrent::Ok(())
    }
}

/// A result of mux current files.
enum MuxCurrent<T> {
    Continue,
    Ok(T),
    Err(MuxError),
}

impl<T> From<Result<T>> for MuxCurrent<T> {
    fn from(res: Result<T>) -> MuxCurrent<T> {
        match res {
            Ok(val) => MuxCurrent::Ok(val),
            Err(e) => MuxCurrent::Err(e),
        }
    }
}
