use crate::ffmpeg::codec::id::Id;

/// A wrapper around [`ffmpeg::codec::id::Id`](Id).
#[derive(Copy, Clone, Debug)]
pub struct CodecId(pub Id);

deref_struct!(CodecId, Id);

impl Default for CodecId {
    fn default() -> Self {
        CodecId(Id::None)
    }
}

impl CodecId {
    pub(crate) fn is_font(self) -> bool {
        matches!(self.0, Id::TTF | Id::OTF)
    }
}
