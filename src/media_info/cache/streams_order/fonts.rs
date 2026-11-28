use super::*;
use crate::{Config, Extension, FxHashSet, MediaInfo, Msg, Result, StreamType, display};
use log::{debug, warn};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, ErrorKind, Write};
use subtitle_lines::ass::line::{AssLine, FontName};
use subtitle_lines::{AssLines, FromBytes, StreamingIterator};

impl StreamsOrder {
    pub(crate) fn extract_ass_fonts_and_add_external_fonts(
        mut self,
        mi: &mut MediaInfo,
    ) -> Result<StreamsOrder> {
        if !*mi.cfg.auto_flags.extract_fonts && !mi.cfg.is_save_fonts() {
            return Ok(self);
        }

        let mut external_filenames = FxHashSet::default();
        let mut fonts = Vec::with_capacity(mi.cfg.input.fonts.len());

        push_external_fonts(mi.cfg, &mut external_filenames, &mut fonts);

        let internal_filenames_to_remove = external_filenames
            .drain()
            .filter_map(|f| {
                if self.attach_filenames.contains(&f) {
                    Some(f)
                } else {
                    self.attach_filenames.insert(f);
                    None
                }
            })
            .collect();

        if *mi.cfg.auto_flags.extract_fonts {
            push_ass_fonts(mi, &mut self.items, &mut self.attach_filenames, &mut fonts)?;
        }

        if mi.cfg.is_save_fonts() {
            recalculate_items(&mut self, internal_filenames_to_remove, fonts);
        }

        Ok(self)
    }
}

fn push_external_fonts(
    cfg: &Config,
    attach_filenames: &mut FxHashSet<String>,
    fonts: &mut Vec<(PathBuf, String, String)>,
) {
    for f in cfg.input.iter_fonts() {
        let Some(fname) = f.file_name().and_then(|n| n.to_str()) else {
            continue;
        };

        if !attach_filenames.contains(fname) {
            attach_filenames.insert(fname.into());
            fonts.push((f.into(), fname.into(), fname.to_lowercase()));
        }
    }
}

// TODO: extract ass subtitles in separate method to next check encodings and fonts
fn push_ass_fonts(
    mi: &mut MediaInfo,
    items: &mut [StreamsOrderItem],
    attach_filenames: &mut FxHashSet<String>,
    fonts: &mut Vec<(PathBuf, String, String)>,
) -> Result<()> {
    let ass_iter = items.into_iter().filter(|x| x.is_first_entry).filter(|x| {
        Extension::from_path(x.src())
            .is_some_and(|ext| matches!(ext, Extension::Ass | Extension::Ssa))
    });

    for item in ass_iter {
        debug!(
            "{} '{}'...",
            Msg::ExtractingFontsFromSubtitles,
            display(item.src())
        );

        match ExtractAssFonts::new(mi, attach_filenames, fonts, item).and_then(|ext| ext.extract())
        {
            Ok(Some(path)) => {
                debug!(
                    "{} '{}'\n{}: {}",
                    Msg::SuccessfullyExtractedFontsFromSubtitles,
                    display(item.src()),
                    Msg::CleanedSubtitles,
                    display(&path),
                );
                item.src = Some(path);
            }
            Ok(None) => debug!(
                "{} '{}'. {}",
                Msg::NoFoundFontsInSubtitles,
                display(item.src()),
                Msg::CopyAsIs,
            ),

            Err(e) if mi.cfg.exit_on_err => return Err(e),
            Err(e) => warn!(
                "{} '{}': {}. {}",
                Msg::FailExtractFontsFromSubtitles,
                display(item.src()),
                e,
                Msg::CopyAsIs,
            ),
        }
    }

    Ok(())
}

fn recalculate_items(
    order: &mut StreamsOrder,
    internal_filenames_to_remove: FxHashSet<String>,
    add_fonts: Vec<(PathBuf, String, String)>,
) {
    let mut not_attached_srcs_count = 0usize;
    let mut max_old_src_num = 0usize;
    let mut pos_first_attach = None;

    for (i, item) in order.iter().enumerate() {
        max_old_src_num = max_old_src_num.max(item.src_num);
        if pos_first_attach.is_none() {
            if item.ty.is_attached() {
                pos_first_attach = Some(i);
            } else if item.is_first_entry {
                not_attached_srcs_count += 1;
            }
        }
    }

    let mut fonts: Vec<StreamsOrderItem> = Vec::new();
    let mut tail: Vec<StreamsOrderItem> = Vec::new();

    if let Some(i) = pos_first_attach {
        for item in order.items.drain(i..) {
            match item.ty {
                StreamType::AttachedFont => {
                    if !item
                        .filename
                        .as_ref()
                        .is_some_and(|n| internal_filenames_to_remove.contains(n))
                    {
                        fonts.push(item);
                    }
                }
                _ => tail.push(item),
            }
        }
    }

    for (key, filename, lowercased_filename) in add_fonts {
        fonts.push(StreamsOrderItem {
            ty: StreamType::AttachedFont,
            is_signs: false,
            key: key.into(),
            key_i_stream: 0,
            src: None,
            i_stream: 0,
            src_num: usize::MAX,
            is_first_entry: true,
            filename: Some(filename),
            lowercased_filename: Some(lowercased_filename),
            is_font_file: true,
        });
    }

    fonts.sort_by(|a, b| a.lowercased_filename.cmp(&b.lowercased_filename));

    // map old_src_num -> new_src_num
    let mut old_to_new_src: Vec<Option<usize>> = vec![None; max_old_src_num + 1];
    for i in 0..not_attached_srcs_count {
        old_to_new_src[i] = Some(i);
    }

    let mut next_src_num = not_attached_srcs_count;

    for mut item in fonts.into_iter().chain(tail.into_iter()) {
        if item.src_num == usize::MAX {
            // new extracted font (always unique)
            item.src_num = next_src_num;
            next_src_num += 1;
        } else if let Some(mapped_num) = old_to_new_src[item.src_num] {
            item.src_num = mapped_num;
            item.is_first_entry = false;
        } else {
            old_to_new_src[item.src_num] = Some(next_src_num);
            item.src_num = next_src_num;
            item.is_first_entry = true;
            next_src_num += 1;
        }
        order.items.push(item);
    }
}

struct ExtractAssFonts<'a> {
    cfg: &'a Config,
    job: u8,
    src_lines: AssLines<'static, BufReader<File>>,
    attach_filenames: &'a mut FxHashSet<String>,

    extracted_fonts: &'a mut Vec<(PathBuf, String, String)>,
    out_ass_path: PathBuf,
    out_ass: BufWriter<File>,

    is_blank_written: bool,
    is_fonts_section: bool,
}

impl ExtractAssFonts<'_> {
    fn new<'a>(
        mi: &MediaInfo<'a>,
        attach_filenames: &'a mut FxHashSet<String>,
        extracted_fonts: &'a mut Vec<(PathBuf, String, String)>,
        item: &StreamsOrderItem,
    ) -> Result<ExtractAssFonts<'a>> {
        let src_lines = AssLines::open_file(item.src())?;
        let cfg = mi.cfg;

        let out_ass_path = cfg.output.temp_dir().join(format!(
            "{}-subs-without-fonts-{}.ass",
            mi.job, item.src_num
        ));
        let out_ass = BufWriter::new(File::create(&out_ass_path)?);

        Ok(ExtractAssFonts {
            cfg,
            job: mi.job,
            src_lines,
            attach_filenames,
            extracted_fonts,
            out_ass_path,
            out_ass,
            is_blank_written: false,
            is_fonts_section: false,
        })
    }

    fn extract(mut self) -> Result<Option<PathBuf>> {
        self.find_fonts_section()?;

        if !self.is_fonts_section {
            return Ok(None);
        }

        let mut name = None;
        while let Some(fontname) = self.find_fontname(&mut name)? {
            if self.attach_filenames.contains(&fontname) {
                continue;
            }

            self.attach_filenames.insert(fontname.clone());
            let path = self
                .cfg
                .output
                .temp_dir()
                .join(format!("{}-{}", self.job, &fontname));
            let lowercased_filename = fontname.to_lowercase();

            let file = match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(f) => f,
                Err(err) if matches!(err.kind(), ErrorKind::AlreadyExists) => {
                    self.extracted_fonts
                        .push((path, fontname, lowercased_filename));
                    continue;
                }
                Err(err) => return Err(err.into()),
            };
            let mut writer = BufWriter::new(file);

            match self.decode_font(&mut writer) {
                Ok(n) => name = n,
                Err(err) => {
                    drop(writer);
                    let _ = fs::remove_file(&path);
                    return Err(err);
                }
            }

            writer.flush()?;
            self.extracted_fonts
                .push((path, fontname, lowercased_filename));
        }

        self.write_remainder()?;
        Ok(Some(self.out_ass_path))
    }

    fn write_remainder(&mut self) -> Result<()> {
        while let Some(line) = self.src_lines.next() {
            match line {
                AssLine::Blank if self.is_blank_written => continue,
                AssLine::Blank => self.is_blank_written = true,
                _ => self.is_blank_written = false,
            }
            self.out_ass.write_all(line.as_bytes())?;
            self.out_ass.write_all(b"\n")?;
        }
        self.out_ass.flush()?;
        Ok(())
    }

    fn find_fonts_section(&mut self) -> Result<()> {
        while let Some(line) = self.src_lines.next() {
            match line {
                AssLine::Blank if self.is_blank_written => continue,
                AssLine::Blank => self.is_blank_written = true,
                AssLine::SectionMark(mark) if mark.as_bytes() == b"[Fonts]" => {
                    self.is_fonts_section = true;
                    break;
                }
                _ => self.is_blank_written = false,
            }
            self.out_ass.write_all(line.as_bytes())?;
            self.out_ass.write_all(b"\n")?;
        }
        Ok(())
    }

    fn find_fontname(&mut self, current: &mut Option<String>) -> Result<Option<String>> {
        if let Some(current_fontname) = current.take() {
            return Ok(Some(current_fontname));
        }

        while let Some(line) = self.src_lines.next() {
            match line {
                AssLine::SectionMark(_) => {
                    self.is_blank_written = false;
                    self.is_fonts_section = false;
                    self.out_ass.write_all(line.as_bytes())?;
                    self.out_ass.write_all(b"\n")?;
                    return Ok(None);
                }
                AssLine::FontName(n) => return try_some_fontname(n),
                AssLine::Unrecognized(l) => {
                    if let Some(fontname) = l.strip_prefix(b"fontname: ") {
                        let fontname = str::from_utf8(fontname)?;
                        return Ok(Some(fontname.into()));
                    }
                }
                _ => continue,
            }
        }

        Ok(None)
    }

    fn decode_font(&mut self, writer: &mut BufWriter<File>) -> Result<Option<String>> {
        while let Some(line) = self.src_lines.next() {
            match line {
                AssLine::Blank => return Ok(None),
                AssLine::SectionMark(mark) => {
                    if !self.is_blank_written {
                        self.out_ass.write_all(b"\n")?;
                    }
                    self.out_ass.write_all(mark.as_bytes())?;
                    self.out_ass.write_all(b"\n")?;

                    self.is_fonts_section = false;
                    self.is_blank_written = false;
                    return Ok(None);
                }
                AssLine::FontName(n) => return try_some_fontname(n),
                AssLine::Font(l) => decode_font_line(writer, l.as_bytes())?,

                _ => return Err(err!("unexpected line type in [Fonts] section")),
            }
        }

        Ok(None)
    }
}

fn try_some_fontname(font_name: FontName) -> Result<Option<String>> {
    let fontname = str::from_utf8(font_name.name())?;
    Ok(Some(fontname.into()))
}

fn decode_font_line(writer: &mut BufWriter<File>, line_bytes: &[u8]) -> Result<()> {
    let mut iter = line_bytes.into_iter();

    loop {
        let mut chunk = [0u8; 4];
        let mut count = 0;

        for item in iter.by_ref().take(4) {
            if !(33..=96).contains(item) {
                return Err(err!("invalid font symbol"));
            }
            chunk[count] = item - 33;
            count += 1;
        }

        if count == 0 {
            return Ok(());
        }

        if count >= 2 {
            let b0 = (chunk[0] << 2) | (chunk[1] >> 4);
            writer.write_all(&[b0])?;
        } else {
            return Err(err!("invalid font block length"));
        }

        if count >= 3 {
            let b1 = (chunk[1] << 4) | (chunk[2] >> 2);
            writer.write_all(&[b1])?;
        }

        if count == 4 {
            let b2 = (chunk[2] << 6) | chunk[3];
            writer.write_all(&[b2])?;
        }
    }
}
