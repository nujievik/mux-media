macro_rules! impl_msg_as_str {
    ($fn:ident, $( $enum_var:ident => $text:expr ),* $(,)?) => {
        impl $crate::Msg {
            #[inline(always)]
            pub const fn $fn(self) -> &'static str {
                #[allow(deprecated)]
                match self {
                    $( Self::$enum_var => $text ),*
                }
            }
        }
    };
}

mod as_eng;
mod as_rus;

pub(crate) mod logs;
mod pubs;

/// A message with localized methods.
#[derive(Copy, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Msg {
    HelpIOOptions,
    HelpInput,
    HelpOutput,
    HelpOverwrite,
    HelpRange,
    HelpSkip,
    HelpDepth,
    HelpOrphansToo,

    HelpGlobalOptions,
    HelpLocale,
    HelpLocaleStreams,
    HelpLocaleLog,
    HelpVerbosity,
    HelpQuiet,
    HelpJobs,
    HelpExitOnErr,
    HelpLoad,
    HelpSaveConfig,

    HelpAutoFlags,
    HelpNoAuto,
    HelpAutoDefaults,
    HelpAutoForceds,
    HelpAutoTitles,
    HelpAutoLangs,
    HelpAutoSubsEncodings,
    HelpNoAutoSubsEncodings,
    HelpAutoTsOffsets,
    HelpNoAutoTsOffsets,
    HelpAutoExtractFonts,
    HelpNoAutoExtractFonts,

    HelpSaveStreams,
    HelpAudio,
    HelpNoAudio,
    HelpSubs,
    HelpNoSubs,
    HelpVideo,
    HelpNoVideo,
    HelpFonts,
    HelpNoFonts,
    HelpPics,
    HelpNoPics,
    HelpCleanFlags,
    HelpCleanMeta,

    HelpTargetOptions,
    HelpTarget,
    HelpListTargets,
    HelpStreams,
    HelpNoStreams,
    HelpChapters,
    HelpNoChapters,
    HelpOrder,
    HelpDefaults,
    HelpMaxDefaults,
    HelpForceds,
    HelpMaxForceds,
    HelpTitles,
    HelpLangs,
    HelpSubsEncodings,
    HelpTsOffsets,

    HelpRetimingOptions,
    HelpParts,
    HelpNoLinked,

    HelpOtherOptions,
    HelpListLangs,
    HelpInfo,
    HelpVersion,
    HelpHelp,

    CollectingFiles,
    ErrorCollectingFiles,
    #[deprecated]
    CollectFiles,
    #[deprecated]
    CollectFilesError,
    InInputDirectory,
    NoMediaFilesFoundInInputDirectory,
    #[deprecated]
    CollectedFilesSuccessfully,
    FilesCollectedSuccessfully,

    ProcessingFilesWithNameBegin,

    OutputFileAlreadyExists,
    SkippedMux,

    #[deprecated]
    WritingExternalFontsToTempFile,
    #[deprecated]
    ExternalFontsSuccessfullyWritten,
    #[deprecated]
    FailWriteExternalFonts,

    ExtractingSubtitlesFrom,
    ExtractingSubtitles,
    SuccessfullyExtractedSubtitles,
    FailExtractSubtitles,

    #[deprecated]
    ExtractingSubtitlesStreamToCheckEncoding,
    ConvertingSubtitlesEncoding,
    Stream,
    SuccessfullyConvertedSubtitles,
    To,
    FailConvertSubtitlesEncoding,
    CopyAsIs,
    UnsupportedSubtitlesFormat,

    ExtractingFontsFromSubtitles,
    SuccessfullyExtractedFontsFromSubtitles,
    CleanedSubtitles,
    NoFoundFontsInSubtitles,
    FailExtractFontsFromSubtitles,

    MuxingTo,
    MuxingFiles,
    SuccessfullyMuxed,
    NumberOfSuccessfullyMuxedFiles,
    NotMuxedAny,

    MovingMuxedFile,
    ToInputDirectory,
    MuxedFile,
    SuccessfullyMovedTo,
    FailMoveMuxedFile,

    RemovingEmptyFile,
    FailRemoveEmptyFile,

    RemovingInputFonts,
    RemovingInputFile,
    InputFileSuccessfullyRemoved,
    FailRemoveInputFile,
    #[deprecated]
    FailOverwriteInputFiles,

    RemovingInputEmptyDirectories,
    EmptyDirectorySuccessfullyRemoved,
    FailRemoveDirectory,

    NonMonotonicDts,
    Previous,
    Current,
    ChangingTo,
    ThisMayResultInIncorrectTimestampsInTheOutputFile,
    PtsLessThanDts,

    Error,
    Warning,
    Debug,
    Trace,

    ForMoreInformationTry,
    PressEnterToExit,

    FailSaveConfig,
    FailUpdateLanguage,
    #[deprecated]
    FileAlreadyExists,
    FileNotCached,
    #[deprecated]
    FoundRepeat,
    LanguageIsNotSupportedForLogging,
    LoadingTxtConfig,
    MediaNumberIsOutOfRange,
    NoExternalMediaFound,
    NotASubtitleFile,
    NotOutSaveAny,
    NotRecognizedMedia,
    Skipping,
    UnsupportedFileExtension,
    Using,

    ListTargets,
}
