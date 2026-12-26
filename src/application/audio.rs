#[cfg(all(
    feature = "audio",
    not(target_os = "macos"),
    not(target_os = "windows")
))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
#[cfg(all(
    feature = "audio",
    not(target_os = "macos"),
    not(target_os = "windows")
))]
use std::error::Error;

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
pub(super) fn play_unix_bell() {
    #[cfg(feature = "audio")]
    std::thread::spawn(|| {
        if let Err(e) = play_bell_sound() {
            log::warn!("Failed to play bell sound: {}", e);
        }
    });
    #[cfg(not(feature = "audio"))]
    log::debug!("Audio bell requested but audio feature is not enabled");
}

#[cfg(all(
    feature = "audio",
    not(target_os = "macos"),
    not(target_os = "windows")
))]
fn play_bell_sound() -> Result<(), Box<dyn Error>> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("No output device available")?;
    let config = device.default_output_config()?;
    match config.sample_format() {
        cpal::SampleFormat::F32 => run_bell::<f32>(&device, &config.into()),
        cpal::SampleFormat::I16 => run_bell::<i16>(&device, &config.into()),
        cpal::SampleFormat::U16 => run_bell::<u16>(&device, &config.into()),
        _ => Err("Unsupported sample format".into()),
    }
}

#[cfg(all(
    feature = "audio",
    not(target_os = "macos"),
    not(target_os = "windows")
))]
fn run_bell<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
) -> Result<(), Box<dyn Error>>
where
    T: cpal::Sample + cpal::SizedSample + cpal::FromSample<f32>,
{
    let sample_rate = config.sample_rate.0 as f32;
    let channels = config.channels as usize;
    let total_samples =
        (sample_rate * crate::constants::BELL_DURATION.as_secs_f32()) as usize;
    let mut clock = 0f32;
    let mut played = 0usize;

    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            for frame in data.chunks_mut(channels) {
                let value = if played >= total_samples {
                    0.0
                } else {
                    clock += 1.0;
                    played += 1;
                    ((clock - 1.0) * 440.0 * std::f32::consts::TAU / sample_rate).sin()
                        * 0.2
                };
                frame.fill(T::from_sample(value));
            }
        },
        |err| log::error!("Audio stream error: {}", err),
        None,
    )?;

    stream.play()?;
    std::thread::sleep(crate::constants::BELL_DURATION);
    Ok(())
}
