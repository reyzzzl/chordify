use std::fs::File;
use std::path::Path;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::audio::AudioBufferRef;

pub fn inspect_audio(path: &Path) -> anyhow::Result<String> {
    let file = File::open(path)?;
    let source = MediaSourceStream::new(Box::new(file), Default::default());

    let hint = Hint::new();
    let probed = symphonia::default::get_probe().probe(
        &hint,
        source,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?;
    let track = probed
        .default_track(TrackType::Audio)
        .ok_or_else(|| anyhow::anyhow!("no audio track found"))?;

    Ok(format!("Codec: {:?}", track.codec_params))
}
