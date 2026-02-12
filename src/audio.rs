use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::mpsc;

pub struct AudioDevice {
    /// 用于显示的友好名称
    pub label: String,
    /// 用于匹配设备的稳定 ID
    pub id: String,
}

fn device_label(desc: &cpal::DeviceDescription) -> String {
    // desc.name() = generic type ("麦克风")
    // desc.driver() = specific device name ("HECATE G1500 BAR")
    match desc.driver() {
        Some(drv) => format!("{} ({})", desc.name(), drv),
        None => desc.name().to_string(),
    }
}

pub fn list_input_devices() -> Vec<AudioDevice> {
    let host = cpal::default_host();
    host.input_devices()
        .map(|devices| {
            devices
                .filter_map(|d| {
                    let desc = d.description().ok()?;
                    let id = d.id().ok()?.to_string();
                    Some(AudioDevice {
                        label: device_label(&desc),
                        id,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub struct AudioCapture {
    #[allow(dead_code)]
    stream: cpal::Stream,
}

impl AudioCapture {
    /// Start capturing audio from the given device ID (empty = default).
    /// Sends chunks of f32 samples at 16kHz mono via the returned receiver.
    pub fn start(
        device_id: &str,
        target_sample_rate: u32,
    ) -> eyre::Result<(Self, mpsc::Receiver<Vec<f32>>)> {
        let host = cpal::default_host();

        let device = if device_id.is_empty() {
            host.default_input_device()
                .ok_or_else(|| eyre::eyre!("没有找到默认输入设备"))?
        } else {
            host.input_devices()?
                .find(|d| d.id().ok().map(|id| id.to_string()) == Some(device_id.to_string()))
                .ok_or_else(|| eyre::eyre!("找不到设备: {device_id}"))?
        };

        let supported = device.default_input_config()?;
        let device_rate = supported.sample_rate();
        let channels = supported.channels() as usize;

        if let Ok(desc) = device.description() {
            tracing::info!(
                "音频设备: {} ({}Hz, {}ch)",
                device_label(&desc),
                device_rate,
                channels
            );
        }

        let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(64);

        let config = cpal::StreamConfig {
            channels: supported.channels(),
            sample_rate: supported.sample_rate(),
            buffer_size: cpal::BufferSize::Default,
        };

        // Accumulate samples and resample to target_sample_rate mono
        let ratio = target_sample_rate as f64 / device_rate as f64;
        let chunk_duration_samples = (device_rate as f64 * 0.1) as usize; // 100ms chunks
        let mut buffer = Vec::with_capacity(chunk_duration_samples * channels);

        let stream = device.build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                buffer.extend_from_slice(data);

                while buffer.len() >= chunk_duration_samples * channels {
                    let chunk: Vec<f32> = buffer
                        .drain(..chunk_duration_samples * channels)
                        .collect();

                    // Downmix to mono
                    let mono: Vec<f32> = chunk
                        .chunks(channels)
                        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
                        .collect();

                    // Resample if needed
                    let resampled = if (ratio - 1.0).abs() < 0.001 {
                        mono
                    } else {
                        linear_resample(&mono, ratio)
                    };

                    let _ = tx.try_send(resampled);
                }
            },
            |err| {
                tracing::error!("音频流错误: {err}");
            },
            None,
        )?;

        stream.play()?;

        Ok((Self { stream }, rx))
    }
}

fn linear_resample(input: &[f32], ratio: f64) -> Vec<f32> {
    let out_len = (input.len() as f64 * ratio) as usize;
    let mut output = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src_pos = i as f64 / ratio;
        let idx = src_pos as usize;
        let frac = src_pos - idx as f64;
        let s0 = input[idx.min(input.len() - 1)];
        let s1 = input[(idx + 1).min(input.len() - 1)];
        output.push(s0 + (s1 - s0) * frac as f32);
    }
    output
}
