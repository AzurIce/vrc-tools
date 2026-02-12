# AGENTS.md

## 项目概述

vrc-tools 是 VRCLS 的 Rust 重写版本。VRChat 语音识别 + OSC 通信工具。

## 关键文档

- `docs/vrcls-analysis.md` — 原 VRCLS Python 项目的完整功能分析
- `docs/roadmap.md` — vrc-tools 功能路线图和里程碑

## 技术栈

- Rust 2024 edition
- eframe/egui — 原生桌面 GUI
- cpal — 跨平台音频采集
- sherpa-rs — Sherpa-ONNX 语音识别 FFI 绑定
- rosc — OSC 协议编解码
- serde/serde_json — 配置序列化

## 构建和运行

```bash
cargo build
cargo run
```

## 架构

```
src/
├── main.rs          # eframe 启动入口
├── app.rs           # egui GUI 应用逻辑
├── config.rs        # 配置加载/保存
├── audio.rs         # cpal 麦克风采集
├── recognizer.rs    # sherpa-onnx 流式识别 FFI
└── osc.rs           # OSC 发送
```

## 数据流

```
audio thread (cpal) → mpsc → recognizer thread (sherpa-onnx) → mpsc → GUI (egui)
                                                              → OSC sender (rosc/UDP)
```

## 开发注意事项

- sherpa-rs 只封装了离线识别器，流式识别需要直接调用 sherpa_rs_sys FFI
- 音频采集目标：16kHz mono f32
- OSC 目标：/chatbox/input [String, Bool(true), Bool(false)] → 127.0.0.1:9000
- 模型目录需要用户配置，默认查找 `./models/`
