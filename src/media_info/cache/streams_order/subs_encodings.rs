use super::retiming::subs::ty::SubType;
use super::{StreamsOrder, StreamsOrderItem, TextSubs, subs_temp_path};
use crate::config::MarkConfigSubsEncodings;
use crate::media_info::MarkMediaInfoStreams;
use crate::{CharEncoding, MediaInfo, Msg, Result};
use encoding_rs::Encoding;
use encoding_rs_io::DecodeReaderBytesBuilder;
use log::{debug, warn};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

macro_rules! warn_fail_convert {
    ($mi:ident, $item:ident, $err:expr) => {
        warn!(
            "{}: {}. {} '{}' {} {}",
            Msg::FailConvertSubtitlesEncoding,
            $err,
            Msg::CopyAsIs,
            $mi.cfg.display(&$item.key),
            Msg::Stream,
            $item.key_i_stream,
        )
    };
}

impl StreamsOrder {
    /// Tries convert subs encodings.
    ///
    /// # Errors
    /// - **Only if** config exit_on_err true.
    /// - Fails convert a subtitles.
    pub fn convert_subs_encodings(mut self, mi: &mut MediaInfo) -> Result<StreamsOrder> {
        // all in old numbers
        let mut num_adds = vec![None; self.len()];
        let mut max_num_add = 0usize;
        let mut max_num = 0usize;

        for item in self.items.iter_mut() {
            let old_src_num = item.src_num;

            match num_adds[old_src_num] {
                Some(add) => item.src_num += add,
                None if max_num >= old_src_num => (),
                None => {
                    max_num = old_src_num;
                    if max_num_add > 0 {
                        item.src_num += max_num_add;
                        num_adds[old_src_num] = Some(max_num_add);
                    }
                }
            }

            if !item.ty.is_subtitles() {
                continue;
            }

            match convert_item(&mut self.text_subs, mi, item) {
                Ok(Some(converted_src)) => {
                    item.src = Some(converted_src);
                    item.i_stream = 0;
                    if !item.is_first_entry {
                        max_num_add += 1;
                        item.src_num = max_num + max_num_add;
                        item.is_first_entry = true;
                        num_adds[old_src_num] = Some(max_num_add);
                    }
                }
                Ok(None) => (),
                Err(e) if mi.cfg.exit_on_err => return Err(e),
                Err(e) => warn_fail_convert!(mi, item, e),
            }
        }

        Ok(self)
    }
}

fn convert_item(
    text_subs: &mut TextSubs,
    mi: &mut MediaInfo,
    item: &StreamsOrderItem,
) -> Result<Option<PathBuf>> {
    let cfg = mi.cfg;
    let path_configs = mi.path_configs(&item.key);
    let stream = &mi.try_get(MarkMediaInfoStreams, &item.key)?[item.key_i_stream];

    let (i, encodings) = cfg.stream_value(MarkConfigSubsEncodings, &path_configs, &stream);
    let enc = encodings.get(&i, &stream.lang);

    match enc {
        // do nothing if is utf-8
        Some(enc) if matches!(enc.name(), "UTF-8") => return Ok(None),
        // do nothing if no manual enc && no auto enc
        None if !*cfg.auto_flags.subs_encodings => return Ok(None),
        _ => (),
    }

    let Some(src) = text_subs.extract(mi, item)? else {
        warn_fail_convert!(mi, item, msg!(UnsupportedSubtitlesFormat));
        return Ok(None);
    };
    let Some(sub_ty) = SubType::new_from_path(src) else {
        warn_fail_convert!(mi, item, msg!(UnsupportedSubtitlesFormat));
        return Ok(None);
    };

    convert_text_file(mi, item, src, enc, sub_ty)
}

fn convert_text_file(
    mi: &mut MediaInfo,
    item: &StreamsOrderItem,
    src: &Path,
    enc: Option<&'static Encoding>,
    sub_ty: SubType,
) -> Result<Option<PathBuf>> {
    let enc = if let Some(enc) = enc {
        enc
    } else {
        match CharEncoding::detect_text_file(src, mi.buffer_mut()) {
            CharEncoding::NotUtf8Compatible(enc) => enc,
            _ => return Ok(None),
        }
    };

    debug!(
        "{} '{}' {} {}...",
        Msg::ConvertingSubtitlesEncoding,
        mi.cfg.display(&item.key),
        Msg::Stream,
        item.key_i_stream,
    );

    let dest = subs_temp_path(
        mi,
        item.src_num,
        item.key_i_stream,
        sub_ty,
        "converted-subs",
    );

    rw_file(src, enc, &dest)?;

    debug!(
        "{} '{}' {} {} {} '{}'",
        Msg::SuccessfullyConvertedSubtitles,
        mi.cfg.display(&item.key),
        Msg::Stream,
        item.key_i_stream,
        Msg::To,
        mi.cfg.display(&dest),
    );
    Ok(Some(dest))
}

fn rw_file(src: &Path, enc: &'static Encoding, dest: &Path) -> Result<()> {
    let mut dest = fs::File::create(dest)?;
    let src = fs::File::open(src)?;
    let mut src = DecodeReaderBytesBuilder::new()
        .encoding(Some(enc))
        .build(src);

    io::copy(&mut src, &mut dest)?;
    Ok(())
}
