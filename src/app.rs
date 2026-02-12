use eframe::egui;
use std::sync::mpsc;

use crate::audio::{self, AudioCapture};
use crate::config::Config;
use crate::osc::OscSender;
use crate::recognizer::{self, RecognitionEvent};

/// GUI 应用事件（从工作线程发送到 GUI）
enum AppEvent {
    Recognition(RecognitionEvent),
}

/// 运行时状态
struct RunState {
    _capture: AudioCapture,
}

pub struct App {
    config: Config,
    // GUI 状态
    devices: Vec<audio::AudioDevice>,
    selected_device: usize,
    model_path_input: String,
    osc_ip_input: String,
    osc_port_input: String,
    // 运行状态
    running: bool,
    run_state: Option<RunState>,
    event_rx: Option<mpsc::Receiver<AppEvent>>,
    // 显示
    partial_text: String,
    history: Vec<String>,
    status: String,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::load();
        let devices = audio::list_input_devices();
        let selected_device = devices
            .iter()
            .position(|d| d.id == config.mic_device)
            .unwrap_or(0);

        Self {
            model_path_input: config.model_path.clone(),
            osc_ip_input: config.osc_ip.clone(),
            osc_port_input: config.osc_port.to_string(),
            config,
            devices,
            selected_device,
            running: false,
            run_state: None,
            event_rx: None,
            partial_text: String::new(),
            history: Vec::new(),
            status: "就绪".into(),
        }
    }

    fn start(&mut self) {
        // 更新配置
        self.config.model_path = self.model_path_input.clone();
        self.config.osc_ip = self.osc_ip_input.clone();
        self.config.osc_port = self.osc_port_input.parse().unwrap_or(9000);

        let device_id = self
            .devices
            .get(self.selected_device)
            .map(|d| d.id.clone())
            .unwrap_or_default();

        // 保存配置
        self.config.mic_device = device_id.clone();
        let _ = self.config.save();

        // 启动音频采集
        let (capture, audio_rx) =
            match AudioCapture::start(&device_id, self.config.sample_rate) {
                Ok(v) => v,
                Err(e) => {
                    self.status = format!("音频启动失败: {e}");
                    return;
                }
            };

        // 创建事件通道
        let (event_tx, event_rx) = mpsc::channel();

        // 启动 OSC 发送线程
        let osc_ip = self.config.osc_ip.clone();
        let osc_port = self.config.osc_port;
        let event_tx_for_recog = event_tx.clone();

        // 构建识别器配置
        let model_dir = &self.config.model_path;
        if model_dir.is_empty() {
            self.status = "请先设置模型目录".into();
            return;
        }
        let recog_config = match recognizer::config_from_model_dir(model_dir) {
            Ok(c) => c,
            Err(e) => {
                self.status = format!("模型加载失败: {e}");
                return;
            }
        };

        // 创建识别事件通道
        let (recog_tx, recog_rx) = mpsc::channel();

        // 启动识别线程
        recognizer::run_recognition_thread(recog_config, audio_rx, recog_tx);

        // 桥接线程：识别事件 → AppEvent + OSC 发送
        std::thread::spawn(move || {
            let osc = OscSender::new(&osc_ip, osc_port).ok();
            for event in recog_rx {
                if let RecognitionEvent::Final(ref text) = event {
                    if let Some(ref osc) = osc {
                        let _ = osc.send_chatbox(text);
                    }
                }
                let _ = event_tx_for_recog.send(AppEvent::Recognition(event));
            }
        });

        self.run_state = Some(RunState {
            _capture: capture,
        });
        self.event_rx = Some(event_rx);
        self.running = true;
        self.status = "运行中".into();
    }

    fn stop(&mut self) {
        self.run_state = None;
        self.event_rx = None;
        self.running = false;
        self.partial_text.clear();
        self.status = "已停止".into();
    }

    fn poll_events(&mut self) {
        let mut should_stop = false;
        if let Some(ref rx) = self.event_rx {
            while let Ok(event) = rx.try_recv() {
                match event {
                    AppEvent::Recognition(RecognitionEvent::Partial(text)) => {
                        self.partial_text = text;
                    }
                    AppEvent::Recognition(RecognitionEvent::Final(text)) => {
                        self.history.push(text);
                        self.partial_text.clear();
                        if self.history.len() > 50 {
                            self.history.remove(0);
                        }
                    }
                    AppEvent::Recognition(RecognitionEvent::Error(e)) => {
                        self.status = format!("识别错误: {e}");
                        should_stop = true;
                    }
                }
            }
        }
        if should_stop {
            self.stop();
        }
    }
}
// CONTINUE_MARKER

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events();

        // 运行时持续刷新
        if self.running {
            ctx.request_repaint();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("vrc-tools");
            ui.separator();

            // 配置区域
            ui.horizontal(|ui| {
                ui.label("麦克风:");
                let current = self
                    .devices
                    .get(self.selected_device)
                    .map(|d| d.label.as_str())
                    .unwrap_or("无设备");
                egui::ComboBox::from_id_salt("mic_select")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for (i, dev) in self.devices.iter().enumerate() {
                            ui.selectable_value(
                                &mut self.selected_device,
                                i,
                                &dev.label,
                            );
                        }
                    });
                if ui.button("刷新").clicked() {
                    self.devices = audio::list_input_devices();
                }
            });

            ui.horizontal(|ui| {
                ui.label("模型目录:");
                ui.text_edit_singleline(&mut self.model_path_input);
            });

            ui.horizontal(|ui| {
                ui.label("OSC:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.osc_ip_input)
                        .desired_width(120.0),
                );
                ui.label(":");
                ui.add(
                    egui::TextEdit::singleline(&mut self.osc_port_input)
                        .desired_width(60.0),
                );
            });

            ui.separator();

            // 控制按钮
            ui.horizontal(|ui| {
                if !self.running {
                    if ui.button("▶ 开始").clicked() {
                        self.start();
                    }
                } else if ui.button("⏹ 停止").clicked() {
                    self.stop();
                }
                ui.label(&self.status);
            });

            ui.separator();

            // 实时识别结果
            if !self.partial_text.is_empty() {
                ui.horizontal(|ui| {
                    ui.label("识别中:");
                    ui.colored_label(egui::Color32::YELLOW, &self.partial_text);
                });
            }

            // 历史记录
            ui.label("历史记录:");
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for (i, text) in self.history.iter().enumerate() {
                        ui.label(format!("[{}] {}", i + 1, text));
                    }
                });
        });
    }
}
