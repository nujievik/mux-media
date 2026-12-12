use crate::{Config, Msg, MuxError};
use log::{debug, warn};
use std::{ffi::OsStr, path::Path};

#[inline(always)]
pub(crate) fn warn_file_is_already_exists(cfg: &Config, path: &Path) {
    warn!(
        "{}. {} '{}'",
        Msg::FileAlreadyExists,
        Msg::Skipping,
        cfg.display(path)
    )
}

#[inline(always)]
pub(crate) fn warn_no_ext_media(stem: &OsStr) {
    warn!(
        "{}. {} '{}'",
        Msg::NoExternalMediaFound,
        Msg::Skipping,
        AsRef::<Path>::as_ref(stem).display()
    )
}

#[inline(always)]
pub(crate) fn warn_not_out_save_any(cfg: &Config, out: &Path) {
    warn!(
        "{} '{}'. {}",
        Msg::NotOutSaveAny,
        cfg.display(out),
        Msg::Skipping
    )
}

#[inline(always)]
pub(crate) fn warn_not_recognized_media(cfg: &Config, path: &Path, e: MuxError) {
    warn!(
        "{} '{}': {}. {}",
        Msg::NotRecognizedMedia,
        cfg.display(path),
        e,
        Msg::Skipping
    )
}

pub(crate) fn debug_media_out_of_range(stem: &OsStr) {
    debug!(
        "{}. {} '{}'",
        Msg::MediaNumberIsOutOfRange,
        Msg::Skipping,
        AsRef::<Path>::as_ref(stem).display(),
    )
}
