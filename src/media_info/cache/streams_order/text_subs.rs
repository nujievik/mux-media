use super::retiming::subs::ty::SubType;
use super::*;
use crate::media_info::MarkMediaInfoStreams;
use crate::{MediaInfo, Msg, Result};
use log::{debug, info, warn};

#[derive(Clone, Debug, Default)]
pub struct TextSubs {
    streams_of_sources: Vec<Vec<Option<PathBuf>>>,
}

impl<'a> TextSubs {
    pub fn extract(
        &'a mut self,
        mi: &MediaInfo,
        item: &'a StreamsOrderItem,
    ) -> Result<Option<&'a Path>> {
        if !matches!(item.ty, StreamType::Subtitles) {
            return Ok(None);
        }

        if let Some(src) = item.src.as_ref() {
            return Ok(Some(src));
        }

        if SubType::new_from_path(&item.key).is_some() {
            return Ok(Some(&item.key));
        }

        if self.insert_none_if_unfilled(item) {
            self.streams_of_sources[item.src_num] = extract_streams(mi, item)?;
        }

        Ok(self.get(item))
    }

    fn insert_none_if_unfilled(&mut self, item: &'a StreamsOrderItem) -> bool {
        for _ in self.streams_of_sources.len()..=item.src_num {
            self.streams_of_sources.push(Vec::new());
        }

        let streams = &mut self.streams_of_sources[item.src_num];
        let mut is_inserted = false;

        for _ in streams.len()..=item.i_stream {
            streams.push(None);
            is_inserted = true;
        }
        is_inserted
    }

    fn get(&'a self, item: &'a StreamsOrderItem) -> Option<&'a Path> {
        self.streams_of_sources[item.src_num][item.i_stream]
            .as_ref()
            .map(|p| p.as_path())
    }
}

macro_rules! ok_or_continue_or_return_err {
    ($res: expr, $cfg:expr, $src:expr, $i_stream:expr) => {
        match $res {
            Ok(v) => v,
            Err(err) if $cfg.exit_on_err => return Err(err.into()),
            Err(err) => {
                warn!(
                    "{} '{}' {} {}: {}. {}",
                    Msg::FailExtractSubtitles,
                    $cfg.display($src),
                    Msg::Stream,
                    $i_stream,
                    err,
                    Msg::CopyAsIs,
                );
                continue;
            }
        }
    };
}

fn extract_streams(mi: &MediaInfo, item: &StreamsOrderItem) -> Result<Vec<Option<PathBuf>>> {
    use crate::ffmpeg::format;

    let streams = mi.try_immut(MarkMediaInfoStreams, &item.key)?;
    let mut ictx = format::input(&item.key)?;

    let mut opaths = vec![None; streams.len()];
    let mut ocontexts: Vec<_> = (0..streams.len()).map(|_| None).collect();

    info!(
        "{} '{}'...",
        Msg::ExtractingSubtitlesFrom,
        mi.cfg.display(&item.key)
    );

    for (i, stream) in streams.iter().enumerate() {
        let Some(ist) = ictx.stream(i) else {
            continue;
        };
        let Some(sub_type) = SubType::get_from_codec(&stream.codec) else {
            continue;
        };

        debug!(
            "{} '{}' {} {}...",
            Msg::ExtractingSubtitles,
            mi.cfg.display(&item.key),
            Msg::Stream,
            i,
        );

        let opath = subs_temp_path(mi, item.src_num, i, sub_type, "extracted-subs");

        let new_octx = || -> Result<_> {
            let mut octx = format::output(&opath)?;
            octx.add_stream(None)?.set_parameters(ist.parameters());
            octx.write_header()?;

            let ost_time_base = octx.stream(0).unwrap().time_base();
            Ok((octx, ost_time_base))
        };
        let octx = ok_or_continue_or_return_err!(new_octx(), mi.cfg, &item.key, i);

        ocontexts[i] = Some(octx);
        opaths[i] = Some(opath);
    }

    for (ist, mut packet) in ictx.packets() {
        let i = ist.index();
        let Some((octx, ost_time_base)) = ocontexts[i].as_mut() else {
            continue;
        };

        packet.set_stream(0);
        packet.rescale_ts(ist.time_base(), *ost_time_base);

        let res = packet.write(octx);
        if res.is_err() {
            ocontexts[i] = None;
            opaths[i] = None;
        }
        ok_or_continue_or_return_err!(res, mi.cfg, &item.key, i);
    }

    for (i, opt) in ocontexts.into_iter().enumerate() {
        let Some((mut octx, _)) = opt else {
            continue;
        };

        let res = octx.write_trailer();
        if res.is_err() {
            opaths[i] = None;
        }
        ok_or_continue_or_return_err!(res, mi.cfg, &item.key, i);

        debug!(
            "{} '{}' {} {} {} '{}'",
            Msg::SuccessfullyExtractedSubtitles,
            mi.cfg.display(&item.key),
            Msg::Stream,
            i,
            Msg::To,
            mi.cfg.display(opaths[i].as_ref().unwrap())
        );
    }

    Ok(opaths)
}
