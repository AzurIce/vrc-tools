# vrc-tools 功能路线图

## MVP (v0.1) — 语音识别 + ChatBox

核心功能：麦克风采集 → sherpa-onnx 流式识别 → OSC 发送到 VRChat ChatBox

- [x] 项目骨架 + eframe 窗口
- [ ] cpal 麦克风采集 (16kHz mono f32)
- [ ] sherpa-rs FFI 流式识别
- [ ] rosc OSC 发送 /chatbox/input
- [ ] GUI：设备选择、开始/停止、实时结果显示
- [ ] 配置持久化 (serde_json)

## v0.2 — 翻译

- [ ] 多翻译引擎支持 (LibreTranslate / OpenAI API)
- [ ] 多目标语言
- [ ] ChatBox 格式模板
- [ ] 实时输出模式（边识别边显示）

## v0.3 — TTS

- [ ] Edge TTS 集成
- [ ] 音频播放到虚拟麦克风
- [ ] 语音包选择

## v0.4 — SteamVR Overlay

- [ ] OpenVR 集成
- [ ] 掌心文字显示
- [ ] 双手支持

## v0.5 — 语音命令

- [ ] 命令脚本系统
- [ ] Avatar 参数控制
- [ ] 模式切换（translation/text/control）

## 未来

- 桌面音频捕获 (WASAPI loopback)
- 点阵屏模块
- Web UI 配置界面
- 自动更新
