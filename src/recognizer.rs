//! 流式语音识别器 — 直接调用 sherpa_rs::sherpa_rs_sys FFI
//!
//! sherpa-rs 高层 API 只封装了离线识别器，
//! 流式 (Online) 识别需要直接使用 C FFI。

use sherpa_rs::sherpa_rs_sys::*;
use std::ffi::{CStr, CString};
use std::ptr;
use std::sync::mpsc;

/// 识别事件，发送给 GUI 线程
#[derive(Debug, Clone)]
pub enum RecognitionEvent {
    /// 中间结果（实时更新）
    Partial(String),
    /// 最终结果（endpoint 检测后）
    Final(String),
    /// 错误
    Error(String),
}

/// 流式识别器配置
pub struct RecognizerConfig {
    pub encoder: String,
    pub decoder: String,
    pub joiner: String,
    pub tokens: String,
    pub bpe_vocab: String,
    pub sample_rate: i32,
    pub feature_dim: i32,
    pub num_threads: i32,
    pub rule1_min_trailing_silence: f32,
    pub rule2_min_trailing_silence: f32,
    pub rule3_min_utterance_length: f32,
}

impl Default for RecognizerConfig {
    fn default() -> Self {
        Self {
            encoder: String::new(),
            decoder: String::new(),
            joiner: String::new(),
            tokens: String::new(),
            bpe_vocab: String::new(),
            sample_rate: 16000,
            feature_dim: 80,
            num_threads: 1,
            rule1_min_trailing_silence: 2.4,
            rule2_min_trailing_silence: 1.2,
            rule3_min_utterance_length: 300.0,
        }
    }
}

/// 从模型目录自动检测模型文件，构建 RecognizerConfig。
pub fn config_from_model_dir(model_dir: &str) -> eyre::Result<RecognizerConfig> {
    use std::path::Path;

    let dir = Path::new(model_dir);
    if !dir.is_dir() {
        return Err(eyre::eyre!("模型目录不存在: {model_dir}"));
    }

    let find = |pattern: &str| -> eyre::Result<String> {
        let entries = std::fs::read_dir(dir)?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.contains(pattern) && name.ends_with(".onnx") && !name.contains("int8") {
                return Ok(entry.path().to_string_lossy().to_string());
            }
        }
        // 回退：尝试 int8 版本
        let entries = std::fs::read_dir(dir)?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.contains(pattern) && name.ends_with(".onnx") {
                return Ok(entry.path().to_string_lossy().to_string());
            }
        }
        Err(eyre::eyre!("未找到 {pattern}*.onnx"))
    };

    let encoder = find("encoder")?;
    let decoder = find("decoder")?;
    let joiner = find("joiner")?;

    let tokens = dir.join("tokens.txt");
    if !tokens.exists() {
        return Err(eyre::eyre!("未找到 tokens.txt"));
    }

    let bpe_vocab_path = dir.join("bpe.vocab");
    let bpe_vocab = if bpe_vocab_path.exists() {
        bpe_vocab_path.to_string_lossy().to_string()
    } else {
        String::new()
    };

    Ok(RecognizerConfig {
        encoder,
        decoder,
        joiner,
        tokens: tokens.to_string_lossy().to_string(),
        bpe_vocab,
        ..Default::default()
    })
}

/// 在独立线程中运行流式识别。
/// 从 `audio_rx` 接收 f32 音频块，通过 `event_tx` 发送识别事件。
/// 当 `audio_rx` 断开时自动退出。
pub fn run_recognition_thread(
    config: RecognizerConfig,
    audio_rx: mpsc::Receiver<Vec<f32>>,
    event_tx: mpsc::Sender<RecognitionEvent>,
) {
    std::thread::spawn(move || {
        if let Err(e) = recognition_loop(&config, &audio_rx, &event_tx) {
            let _ = event_tx.send(RecognitionEvent::Error(e.to_string()));
        }
        tracing::info!("识别线程退出");
    });
}

fn recognition_loop(
    config: &RecognizerConfig,
    audio_rx: &mpsc::Receiver<Vec<f32>>,
    event_tx: &mpsc::Sender<RecognitionEvent>,
) -> eyre::Result<()> {
    let encoder = CString::new(config.encoder.as_str())?;
    let decoder = CString::new(config.decoder.as_str())?;
    let joiner = CString::new(config.joiner.as_str())?;
    let tokens = CString::new(config.tokens.as_str())?;
    let bpe_vocab = CString::new(config.bpe_vocab.as_str())?;
    let provider = CString::new("cpu")?;
    let decoding = CString::new("greedy_search")?;

    // 构建零初始化的配置结构体
    let mut c_config: SherpaOnnxOnlineRecognizerConfig =
        unsafe { std::mem::zeroed() };

    c_config.feat_config.sample_rate = config.sample_rate;
    c_config.feat_config.feature_dim = config.feature_dim;

    c_config.model_config.transducer.encoder = encoder.as_ptr();
    c_config.model_config.transducer.decoder = decoder.as_ptr();
    c_config.model_config.transducer.joiner = joiner.as_ptr();
    c_config.model_config.tokens = tokens.as_ptr();
    c_config.model_config.num_threads = config.num_threads;
    c_config.model_config.provider = provider.as_ptr();
    c_config.model_config.debug = 0;
    c_config.model_config.model_type = ptr::null();
    c_config.model_config.modeling_unit = ptr::null();
    c_config.model_config.bpe_vocab = bpe_vocab.as_ptr();
    c_config.model_config.bpe_vocab = bpe_vocab.as_ptr();
    c_config.model_config.tokens_buf = ptr::null();
    c_config.model_config.tokens_buf_size = 0;

    c_config.decoding_method = decoding.as_ptr();
    c_config.max_active_paths = 4;
    c_config.enable_endpoint = 1;
    c_config.rule1_min_trailing_silence = config.rule1_min_trailing_silence;
    c_config.rule2_min_trailing_silence = config.rule2_min_trailing_silence;
    c_config.rule3_min_utterance_length = config.rule3_min_utterance_length;
    c_config.hotwords_file = ptr::null();
    c_config.hotwords_score = 1.5;
    c_config.rule_fsts = ptr::null();
    c_config.rule_fars = ptr::null();
    c_config.blank_penalty = 0.0;
    c_config.hotwords_buf = ptr::null();
    c_config.hotwords_buf_size = 0;

    let recognizer = unsafe { SherpaOnnxCreateOnlineRecognizer(&c_config) };
    if recognizer.is_null() {
        return Err(eyre::eyre!("创建识别器失败，请检查模型路径"));
    }

    let stream = unsafe { SherpaOnnxCreateOnlineStream(recognizer) };
    if stream.is_null() {
        unsafe { SherpaOnnxDestroyOnlineRecognizer(recognizer) };
        return Err(eyre::eyre!("创建识别流失败"));
    }

    tracing::info!("流式识别器已初始化");

    let mut last_text = String::new();

    // 主循环：接收音频 → 解码 → 检测端点
    loop {
        let samples = match audio_rx.recv() {
            Ok(s) => s,
            Err(_) => break, // 通道关闭，退出
        };

        if samples.is_empty() {
            continue;
        }

        unsafe {
            SherpaOnnxOnlineStreamAcceptWaveform(
                stream,
                config.sample_rate,
                samples.as_ptr(),
                samples.len() as i32,
            );

            while SherpaOnnxIsOnlineStreamReady(recognizer, stream) != 0 {
                SherpaOnnxDecodeOnlineStream(recognizer, stream);
            }

            let result = SherpaOnnxGetOnlineStreamResult(recognizer, stream);
            if !result.is_null() {
                let text_ptr = (*result).text;
                if !text_ptr.is_null() {
                    let text = CStr::from_ptr(text_ptr)
                        .to_string_lossy()
                        .trim()
                        .to_string();

                    if !text.is_empty() && text != last_text {
                        last_text = text.clone();
                        let _ = event_tx.send(RecognitionEvent::Partial(text));
                    }
                }
                SherpaOnnxDestroyOnlineRecognizerResult(result);
            }

            // 检测端点
            if SherpaOnnxOnlineStreamIsEndpoint(recognizer, stream) != 0 {
                if !last_text.is_empty() {
                    let _ = event_tx.send(RecognitionEvent::Final(
                        last_text.clone(),
                    ));
                    last_text.clear();
                }
                SherpaOnnxOnlineStreamReset(recognizer, stream);
            }
        }
    }

    // 清理
    unsafe {
        SherpaOnnxDestroyOnlineStream(stream);
        SherpaOnnxDestroyOnlineRecognizer(recognizer);
    }

    Ok(())
}
