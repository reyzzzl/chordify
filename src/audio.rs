use anyhow::anyhow;
use std::fs::File;
use std::path::Path;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

pub fn inspect_audio(path: &Path) -> anyhow::Result<String> {
    // open file
    let file = File::open(path)?;
    let source = MediaSourceStream::new(Box::new(file), Default::default());

    let hint = Hint::new();
    //detect format audio and use hint for detect and get information data
    let probed = symphonia::default::get_probe().probe(
        &hint,
        source,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?;
    let track = probed
        //get main track
        .default_track(TrackType::Audio)
        .ok_or_else(|| anyhow::anyhow!("no audio track found"))?;

    let format = detect_audio_format(track)?;

    //get config audio
    let codec_params = track
        .codec_params
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("codec parameters missing"))?
        .audio()
        .ok_or_else(|| anyhow::anyhow!("audio codec parameters missing"))?;
    let dec_opts = AudioDecoderOptions::default();
    let _decoder = symphonia::default::get_codecs().make_audio_decoder(codec_params, &dec_opts)?;

    Ok(format!("Codec: {}", format))
}
//detect format
fn detect_audio_format(track: &symphonia::core::formats::Track) -> anyhow::Result<String> {
    let codec_params = track
        .codec_params
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("codec parameters missing"))?
        .audio()
        .ok_or_else(|| anyhow::anyhow!("audio codec parameters missing"))?;

    Ok(format!("{:?}", codec_params.codec))
}
//TODO: extract sample rate
//TODO: extract channel count
