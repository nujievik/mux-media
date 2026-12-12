mod utc_time;

use super::EncoderCopy;
use crate::config::{MarkConfigTsOffsets, PathConfigs};
use crate::ffmpeg::{self, Dictionary, format::context};
use crate::media_info::{MarkMediaInfoStreams, StreamsOrder, StreamsOrderItem};
use crate::{DispositionType, Lang, MediaInfo, Result, Stream, StreamType, VERSION, immut};
use enum_map::EnumMap;
use log::warn;

pub(super) fn write_header(
    mi: &mut MediaInfo,
    order: &StreamsOrder,
    octx: &mut context::Output,
) -> Result<(
    Vec<Option<context::Input>>,
    Vec<Option<EncoderCopy>>,
    Vec<Vec<Option<usize>>>,
)> {
    let mut creation_time = utc_time::UtcTime::now();
    let creation_time = creation_time.as_mut().map(|t| t.format_to_iso_8601());

    let sources_count = order.iter_first_entries().count();
    let mut icontexts = Vec::with_capacity(sources_count);
    let mut idx_map: Vec<Vec<Option<usize>>> = vec![vec![]; sources_count];
    let mut encoders: Vec<Option<EncoderCopy>> = Vec::with_capacity(order.len());

    let auto = mi.cfg.auto_flags.map_dispositions();
    let mut counts: EnumMap<StreamType, EnumMap<DispositionType, usize>> = EnumMap::default();

    // (is_locale, value)
    let mut lang_default_audio: Option<(bool, Lang)> = None;

    for ord in order.iter() {
        if let Some(filename) = ord.get_font_file_filename() {
            icontexts.push(None);
            encoders.push(None);
            push_err_warn(
                mi,
                &mut idx_map,
                ord,
                EncoderCopy::add_font_file(octx, ord.src(), filename),
                "fail attach font file",
            )?;
            continue;
        }

        let ist = ictx_stream(&mut icontexts, ord)?;

        if let StreamType::AttachedPic = ord.ty {
            encoders.push(None);
            push_err_warn(
                mi,
                &mut idx_map,
                ord,
                EncoderCopy::copy_attached_pic(&ist, octx),
                "fail copy attached pic",
            )?;
            continue;
        }

        let (mut ost, mut enc) = EncoderCopy::new(&ist, octx)?;

        let path_configs = mi.path_configs(&ord.key);

        if let Some(xs) = immut!(mi, MarkMediaInfoStreams, &ord.key) {
            let stream = &xs[ord.key_i_stream];
            ost.set_metadata(new_ost_metadata(
                creation_time,
                mi.cfg.clean_meta,
                stream,
                &ist,
            ));

            set_ost_dispositions(
                mi,
                &path_configs,
                &auto,
                &mut counts,
                &mut lang_default_audio,
                ord,
                stream,
                &mut ost,
            );

            let (i, offsets) = mi
                .cfg
                .stream_value(MarkConfigTsOffsets, &path_configs, stream);

            enc.set_ts_offset(offsets.get(&i, &stream.lang));
        }

        push_idx(&mut idx_map[ord.src_num], ord.i_stream, ost.index());
        encoders.push(Some(enc));
    }

    set_octx_metadata(octx, creation_time);
    octx.write_header()?;

    for (i, ord) in order.iter().enumerate() {
        let Some(enc) = encoders[i].as_mut() else {
            continue;
        };
        let Some(ictx) = &icontexts[ord.src_num] else {
            continue;
        };
        let Some(ost_index) = idx_map[ord.src_num][ord.i_stream] else {
            continue;
        };

        let ist_tb = ictx.stream(ord.i_stream).unwrap().time_base();
        let ost_tb = octx.stream(ost_index).unwrap().time_base();

        enc.set_ist_time_base(ist_tb);
        enc.set_ost_time_base(ost_tb);
    }

    Ok((icontexts, encoders, idx_map))
}

fn push_err_warn<'a>(
    mi: &MediaInfo,
    idx_map: &mut Vec<Vec<Option<usize>>>,
    ord: &StreamsOrderItem,
    res: Result<ffmpeg::StreamMut<'a>>,
    warn_message: &str,
) -> Result<()> {
    match res {
        Ok(ost) => push_idx(&mut idx_map[ord.src_num], ord.i_stream, ost.index()),
        Err(e) if mi.cfg.exit_on_err => return Err(e),
        Err(e) => warn!(
            "{} '{}': {}. Skipping",
            warn_message,
            mi.cfg.display(ord.src()),
            e
        ),
    }
    Ok(())
}

fn ictx_stream<'a>(
    icontexts: &'a mut Vec<Option<context::Input>>,
    ord: &StreamsOrderItem,
) -> Result<ffmpeg::Stream<'a>> {
    if icontexts.len() <= ord.src_num {
        let ictx = ffmpeg::format::input(ord.src())?;
        icontexts.push(Some(ictx));
    }

    let ictx = icontexts[ord.src_num].as_mut().unwrap();
    ictx.stream(ord.i_stream)
        .ok_or_else(|| err!("not found stream"))
}

fn set_octx_metadata(octx: &mut context::Output, creation_time: Option<&str>) {
    let mut meta = Dictionary::new();
    meta.set("encoding_tool", VERSION);

    if let Some(time) = creation_time {
        meta.set("creation_time", time);
    }
    octx.set_metadata(meta);
}

fn new_ost_metadata<'a>(
    creation_time: Option<&str>,
    clean_meta: bool,
    stream: &Stream,
    ist: &'a ffmpeg::Stream<'a>,
) -> Dictionary<'a> {
    let ist_meta = ist.metadata();

    let mut meta = if clean_meta {
        let mut new = Dictionary::new();
        if let Some(s) = ist_meta.get("mimetype") {
            new.set("mimetype", s);
        }
        new
    } else {
        ist_meta.to_owned()
    };

    if stream.lang.is_user() || !stream.ty.is_attached() {
        meta.set("language", stream.lang.as_str());
    }

    if let Some(title) = stream.title.as_ref() {
        if title.is_user() || !stream.ty.is_attached() {
            meta.set("title", &*title);
        }
    }

    if let Some(s) = stream.filename.as_ref() {
        meta.set("filename", s);
    }

    if matches!(
        stream.ty,
        StreamType::Video | StreamType::Audio | StreamType::Subtitles
    ) {
        const _STATISTICS_TAGS: &str = "_STATISTICS_TAGS";
        if meta.get(_STATISTICS_TAGS).is_none() {
            meta.set(_STATISTICS_TAGS, "DURATION");
        }

        meta.set("_STATISTICS_WRITING_APP", VERSION);
        if let Some(time) = creation_time {
            meta.set("_STATISTICS_WRITING_DATE_UTC", time);
        }
    }

    meta
}

fn set_ost_dispositions(
    mi: &MediaInfo,
    path_configs: &PathConfigs<'_>,
    auto: &EnumMap<DispositionType, bool>,
    counts: &mut EnumMap<StreamType, EnumMap<DispositionType, usize>>,
    lang_default_audio: &mut Option<(bool, Lang)>,
    ord: &StreamsOrderItem,
    stream: &Stream,
    ost: &mut ffmpeg::StreamMut,
) {
    let st = unsafe { &mut *ost.as_mut_ptr() };

    if mi.cfg.clean_flags {
        st.disposition &= ffmpeg::ffi::AV_DISPOSITION_ATTACHED_PIC;
    }

    for ty in DispositionType::iter() {
        let (i_key, values) = mi.cfg.stream_dispositions(ty, path_configs, stream);

        let v = match values.get(&i_key, &stream.lang) {
            Some(v) => v,
            None if !auto[ty] => false,
            None if counts[stream.ty][ty] >= values.max_for_stream_type(ty, stream.ty) => false,

            None if !matches!(ty, DispositionType::Default) => true,

            None if stream.ty.is_subtitles() => {
                match lang_default_audio.as_ref() {
                    // set default signs only if signs lang == lang_default_audio
                    Some((_, lang)) if ord.is_signs => lang == &*stream.lang,

                    // set default subtitles only if audio language not locale
                    Some((is_locale, _)) if *is_locale => false,

                    // set default subtitles only if stream language != audio language
                    Some((_, lang)) => lang != &*stream.lang,

                    None => true,
                }
            }

            None => true,
        };

        if v {
            if matches!(ty, DispositionType::Default)
                && lang_default_audio.is_none()
                && stream.ty.is_audio()
            {
                let is_locale = &*stream.lang == &Lang::Code(mi.cfg.locales.locale_streams());
                *lang_default_audio = Some((is_locale, (*stream.lang).clone()));
            }

            counts[stream.ty][ty] += 1;
            st.disposition |= ty.bits();
        }
    }
}

fn push_idx(map: &mut Vec<Option<usize>>, ist_index: usize, ost_index: usize) {
    if map.get(ist_index).is_none() {
        for _ in map.len()..=ist_index {
            map.push(None);
        }
    }
    map[ist_index] = Some(ost_index);
}
