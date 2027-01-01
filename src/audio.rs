use std::fs::File;
use std::path::Path;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

//changed to decode function
pub fn decode_mono(path: &Path) -> anyhow::Result<(Vec<f32>, u32)> {
    // open file
    let file = File::open(path)?;
    let source = MediaSourceStream::new(Box::new(file), Default::default());

    let hint = Hint::new();
    //detect format audio and use hint for detect and get information data
    let mut probed = symphonia::default::get_probe().probe(
        &hint,
        source,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?;
    let track = probed
        //get main track
        .default_track(TrackType::Audio)
        .ok_or_else(|| anyhow::anyhow!("no audio track found"))?;

    //get config audio
    let codec_params = track
        .codec_params
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("codec parameters missing"))?
        .audio()
        .ok_or_else(|| anyhow::anyhow!("audio codec parameters missing"))?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(codec_params, &AudioDecoderOptions::default())?;
//decode frame buffr mono
    let mut mono: Vec<f32> = Vec::new();
    let mut sample_rate = codec_params.sample_rate.unwrap_or(44_100);
    loop {
        let packet = match probed.next_packet()? {
            Some(packet) => packet,
            None => break,
        };
        //decode audio
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(Error::DecodeError(_)) => continue,
            Err(Error::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        let channels = decoded.spec().channels().count().max(1);
        sample_rate = decoded.spec().rate();
        let mut interleaved = Vec::new();
        decoded.copy_to_vec_interleaved::<f32>(&mut interleaved);
        for frame in interleaved.chunks(channels) {
            let sum: f32 = frame.iter().sum();
            mono.push(sum / channels as f32);
        }
    }
    Ok((mono, sample_rate))
}