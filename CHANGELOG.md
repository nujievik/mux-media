# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [0.21.12] - 2026-12-25

### Added
- Log count of successfully muxed media.
- Windows: pause before exit on double-click launch.

### Changed
- Remove empty 'muxed' file on error.
- Save config only if mux ok and count of muxed > 0.

### Fixed
- Calculate StreamsOrder src numbers.


## [0.21.11] - 2026-12-23

### Changed
- Log expensive extracting subtitles without --verbose.
- Sort files in input directory.


## [0.21.10] - 2026-12-13

### Added
- Remove input empty directories on --overwrite.

### Changed
- Display relative paths in logs.

### Fixed
- Overwrite:
  - remove input media, not temp files
  - don't remove input fonts if muxed files have no fonts


## [0.21.9] - 2026-12-11

### Changed
- No remove stream paddings.
- Prebuilts: update ffmpeg version.


## [0.21.8] - 2026-12-10

### Fixed
- Muxing while stream sample_aspect_ratio != parameters sample_aspect_ratio.
- Multiple log warn 'no external media found' for 1 file.


## [0.21.7] - 2026-12-01

### Added
- Extract fonts from extracted ASS files too.

### Changed
- Optimize: extract all subtitles streams from file by 1 pass.

### Fixed
- Set creation_time for output files.
- Skip ASS font while fails extract same fontname.


## [0.21.6] - 2026-11-29

### Changed
- Order for resolving font name conflicts: external > internal > ASS fonts.

### Fixed
- Remove extracted ASS font file while extract fails to prevent take this font next.


## [0.21.5] - 2026-11-26

### Added
- Extract fonts from ass subtitles and attach its as MKV attach.

### Changed
- Allow multi `--input <dir>` if dir identical.
- Attach each external font individually, no writing temp fonts file.
- No write `--input <m>` in txt config while media is auto.
- No write `--output <dir>` in txt config while output is auto.
- Print sorted streams order on --info with external fonts.

### Fixed
- Missing n in --auto-subs-encodings arg.
- Save txt config.


## [0.21.4] - 2026-11-17

### Fixed
- Fix extract file number while number length diff.


## [0.21.3] - 2026-11-17 [YANKED]

### Changed
- Internal optimize.
- Logs on collecting files.


## [0.21.2] - 2026-11-16

### Changed
- Optimize collect files: break while no media files found in input directory.


## [0.21.1] - 2026-11-16 [YANKED]

### Changed
- Allow `-i <dir>` and `-i <font>` at the same time.
- File iteration:
  - follow symlinks
  - optimize by reducing syscalls


## [0.21.0] - 2026-11-14

### Added
- --info to print files info.
- Convert subtitles encoding for container subs too
- Set creation_time to output files.

### Changed
- Do not print number of successfully muxed files.
- Rename --auto-encs to --auto-subs-encodings to match --subs-encodings.
- Replace --subs-encoding with --subs-encodings.


## [0.20.2] - 2026-11-07

### Changed
- No write temp external fonts on --no-fonts.

### Fixed
- Skip attached streams with duplicate fnames.


## [0.20.1] - 2026-10-31

### Changed
- Windows prebuilts: no system Visual C++ dependency.


## [0.20.0] - 2026-10-28

### Changed
- Replace --attachs to --pics.
- Save meta & flags on --clean-meta & --clean-flags.

### Fixed
- Error while --clean-flags & attached_pic.
- Get file number for long Windows filenames (>255 bytes in UTF-8
representation).


## [0.19.11] - 2026-10-27

### Fixed
- Copy attached_pic as attached_pic.
- Retiming chapters while remove segment.
- Retiming subtitles.


## [0.19.10] - 2026-10-25

### Fixed
- Auto-chapters while retiming.
- Don't copy chapters on --no-chapters flag.
- Retiming: fix concat retimed parts.


## [0.19.9] - 2026-10-24

### Removed
- Set creation_time metadata because it causes issues with the bitrate display.

### Fixed
- Display bitrate in output files.


## [0.19.8] - 2026-10-24 [YANKED]

### Added
- Auto-fix "delay relative to video" for external audio.
- Configuration --auto-ts-offsets / --no-auto-ts-offsets.


## [0.19.7] - 2026-10-23 [YANKED]

### Added
- Configuration --clean-flags & --clean-meta.
- Set creation_time metadata for output.

### Changed
- Rename --solo to --orphans-too.
- Do not set language & title meta for an attachs in auto.

### Fixed
- Iter while setted range and has unpaired-number files: returns an unpair file only if range
contains 1st number from filename.


## [0.19.6] - 2026-10-22

### Added
- Configuration --locale-streams & --locale-log.

### Changed
- Set output chapters from first found chapters only.

### Fixed
- Internal fixes.
- Rescale tb_offsets to stream time base.


## [0.19.5] - 2026-10-21

### Added
- Configuration --ts-offsets.


## [0.19.4] - 2026-10-19

### Added
- Configuration --order.

### Changed
- Auto-on default disposition:
    - for signs: only if signs language == language default audio
    - for other subtitles: only if audio language not locale
AND subtitles language != language default audio

### Fixed
- Update auto flags configuration.
- Manual set MediaInfo::LazyPathField.


## [0.19.3] - 2026-10-17

### Changed
- Prebuilds: update ffmpeg build configs.
- Print ffmpeg version: on verbose only & exclude --prefix on static
feature.
- Save ORIGINAL & DUB disposition.


## [0.19.2] - 2026-10-14

### Fixed
- Set 'Writing application' header info.


## [0.19.1] - 2026-10-09

### Added
- Copy more input stream parameters.

### Changed
- Retiming.
- Linux prebuilds building.


## [0.19.0] - 2026-10-02

### Added
- Configuration --subs-encoding.

### Changed
- Improve performance.

### Fixed
- Update configuration.


## [0.18.4] - 2026-09-30

### Added
- Configuration --chapters.

### Changed
- Improve performance.


## [0.18.3] - 2026-09-27

### Added
- Log messages.

### Fixed
- Remove external fonts on --overwrite.
- Overwrite file log message.


## [0.18.2] - 2026-09-27

### Fixed
- Output file paths.


## [0.18.1] - 2026-09-22

### Added
- Localization for log prefixes.

### Changed
- Print ffmpeg logs on -vv arg.

### Fixed
- Write non-monotonic DTS files.
- Write PTS < DTS files.


## [0.18.0] - 2026-09-19

### Fixed
- Save styles for retimed subtitles.


## [0.17.1] - 2026-09-05

### Added
- --overwrite arg to overwrite input files.
- Support NO_COLOR, TERM=dumb envs to disable color logs.
- Windows: color logs.

### Changed
- Log messages.
- Windows: display paths without `\\?\` prefix in logs.

### Fixed
- Convert target config to txt if target contains non-UTF8 character.


## [0.17.0] - 2026-09-04

### Added
- Set Input as file list.

### Changed
- API.
- Disable write --save-config flag to config: its disable rewrite
config without explicit --save-config.
- Log messages.
- Move config file to .mux-media/config.txt.
- Output config to directory only.
- Rename --names args to --titles to match ffmpeg metadata fields.
- Rename --pro to --no-auto to match --no-auto-langs and other args.
- Set disposition default,forced for attach and font to 0 by default.

### Fixed
- Write retiming options to config file.


## [0.16.7] - 2026-08-30

### Fixed
- Decrease priority attach stream (eg. cover.jpg) marked as 'Video'
type in source.


## [0.16.6] - 2026-08-23

### Fixed
- Fix retiming base streams for prebuilt binaries.


## [0.16.5] - 2026-08-15

### Added
- Print ffmpeg version info on --version flag.
- Prebuilt Windows-x32, Windows-arm64, and Linux-x32 binaries.

### Fixed
- Illegal instruction: prebuilt Windows-x64, Linux-x64 binaries
requires basic x86_64 CPU instructions only now.


## [0.16.4] - 2026-07-15

### Changed
- Percentage progress: increase frequency & exclude repeats.

### Fixed
- Remove ANSI-codes in Windows logs.
- Remove AVX-512 require for prebuilt Linux binary.


## [0.16.3] - 2026-01-29

### Added
- Percentage progress in 1-job mode. (Adventurer_Kun idea)


## [0.16.2] - 2026-01-20

### Fixed
- Panic while skip streams.


## [0.16.1] - 2026-01-03

### Added
- `--auto-encs` (restored, was removed in 0.16.0).


## [0.16.0] - 2026-01-01

### Added
- Common sort internal & external fonts and attachs.
- Static build via `ffmpeg-static` and `ffmpeg-build` features.

### Changed
- Auto `default`: first track of each type.
- Decrease default jobs to 1 (was 4).
- Indexes of each stream type starts from 0.
- Rename `--json` to `--load`.
- Rename `--threads` to `--jobs`.
- Replace `--rm-segments` to `--parts`.
- Replace dependencies on external tools to ffmpeg library.
- Short `--list-langs` to ISO639-1 and extend auto-langs to its.
- Support any format language string.

### Removed
- External tools (ffprobe, ffmpeg and mkvmerge).
- Output containers except Matroska.
- Reencoding.
- Tracks (streams) `enabled` flags.
- `--auto-charsets`.
- `--raws`.
- `--chapters`.

### Fixed
- MediaInfo durations.
- Retiming SSA/ASS subtitles.
- Retiming single part.
- Retiming sync.


## [0.15.0] - 2025-09-27

### Added
- Parallel muxing.
- Limitation parallel muxing with the `--threads <n>` option.
- Retiming (restored, was removed in 0.13.0).
- Remove external linked Matroska segments with the `--no-linked` flag.
- Remove Matroska segments with the `--rm-segments <n[,m]...>` option.

### Changed
- Auto-read `mux-media.json` config.
- Save config with the `--save-config` flag.
- Load config with the `--json <json>` option.
- Rename `--specials` option to `--raws`.
- Short version of `--locale <lng>` option.
- Short version of `--target <trg>...` option.

### Removed
- Button tracks settings.


## [0.14.3] - 2025-08-18

### Added
- Support for single-media groups with the `--solo` flag.


## [0.14.2] - 2025-08-15

### Fixed
- Remove created directories on failure.


## [0.14.1] - 2025-08-10

### Fixed
- Publication on crates.io.


## [0.14.0] - 2025-08-10

### Added
- Reencoding.


## [0.13.6] - 2025-07-25

## [0.13.5] - 2025-07-25

## [0.13.4] - 2025-07-21

## [0.13.3] - 2025-07-18

## [0.13.2] - 2025-07-17

## [0.13.1] - 2025-07-16

## [0.13.0] - 2025-07-15

### Changed
- First Rust version.
- Rename to mux-media.

### Removed
- Retiming.


## [0.12.7] - 2025-04-19 [YANKED]

## [0.12.6] - 2025-04-18 [YANKED]

## [0.12.5] - 2025-04-06 [YANKED]

## [0.12.4] - 2025-04-06 [YANKED]

## [0.12.3] - 2025-03-27 [YANKED]

## [0.12.2] - 2025-03-27 [YANKED]

## [0.12.1] - 2025-03-27 [YANKED]

## [0.12.0] - 2025-03-27 [YANKED]

## [0.11.3] - 2025-02-12 [YANKED]

## [0.11.2] - 2025-02-11 [YANKED]

## [0.11.1] - 2025-02-10 [YANKED]

## [0.11.0] - 2025-02-09 [YANKED]

## [0.10.8] - 2025-01-25 [YANKED]

## [0.10.7] - 2025-01-24 [YANKED]

## [0.10.6] - 2025-01-23 [YANKED]

## [0.10.5] - 2025-01-23 [YANKED]

## [0.10.4] - 2025-01-22 [YANKED]

## [0.10.3] - 2025-01-22 [YANKED]

## [0.10.2] - 2025-01-22 [YANKED]

## [0.10.1] - 2025-01-21 [YANKED]

## [0.10.0] - 2025-01-21 [YANKED]

## [0.9.3] - 2025-01-13 [YANKED]

## [0.9.2] - 2025-01-12 [YANKED]

## [0.9.1] - 2025-01-12 [YANKED]

## [0.9.0] - 2025-01-12 [YANKED]

## [0.8.1] - 2025-01-11 [YANKED]

## [0.8.0] - 2025-01-11 [YANKED]

## [0.7.5] - 2025-01-09 [YANKED]

## [0.7.4] - 2025-01-06 [YANKED]

## [0.7.3] - 2025-01-05 [YANKED]

## [0.7.2] - 2025-01-04 [YANKED]

## [0.7.1] - 2025-01-04 [YANKED]

## [0.7.0] - 2025-01-03 [YANKED]

## [0.6.3] - 2024-12-06 [YANKED]

## [0.6.2] - 2024-12-06 [YANKED]

## [0.6.1] - 2024-12-06 [YANKED]

## [0.6.0] - 2024-12-05 [YANKED]

## [0.5.8] - 2024-12-05 [YANKED]

## [0.5.7] - 2024-11-30 [YANKED]

## [0.5.6] - 2024-11-30 [YANKED]

## [0.5.5] - 2024-11-29 [YANKED]

## [0.5.4] - 2024-11-28 [YANKED]

## [0.5.3] - 2024-11-28 [YANKED]

## [0.5.2] - 2024-11-27 [YANKED]

## [0.5.1] - 2024-11-25 [YANKED]

## [0.5.0] - 2024-11-22 [YANKED]

## [0.4.11] - 2024-11-03 [YANKED]

## [0.4.10] - 2024-11-03 [YANKED]

## [0.4.9] - 2024-11-02 [YANKED]

## [0.4.8] - 2024-11-02 [YANKED]

## [0.4.7] - 2024-11-01 [YANKED]

## [0.4.6] - 2024-11-01 [YANKED]

## [0.4.5] - 2024-10-31 [YANKED]

## [0.4.4] - 2024-10-30 [YANKED]

## [0.4.3] - 2024-10-29 [YANKED]

## [0.4.2] - 2024-10-26 [YANKED]

## [0.4.1] - 2024-10-26 [YANKED]

## [0.4.0] - 2024-10-24 [YANKED]

## [0.3.2] - 2024-10-13 [YANKED]

## [0.3.1] - 2024-09-22 [YANKED]

## [0.3.0] - 2024-09-20 [YANKED]

## [0.2.2] - 2024-09-17 [YANKED]

## [0.2.1] - 2024-09-14 [YANKED]

## [0.2.0] - 2024-09-14 [YANKED]

## [0.1.0] - 2024-09-05 [YANKED]
