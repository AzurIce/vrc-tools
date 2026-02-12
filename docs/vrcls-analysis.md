# VRCLS 功能分析文档

## 概述

VRCLS (VRChat LinguaSync) 是 VRChat 语音控制和翻译系统，Python 实现，多进程架构。

## 完整功能清单

### 核心功能
- **本地语音识别**：Sherpa-ONNX 流式识别，支持中英日俄越泰印尼阿拉伯文
- **云端语音识别**：Whisper API（通过服务器）
- **翻译**：多引擎（LibreTranslate / OpenAI / translators / 服务器）
- **TTS**：Edge TTS + 虚拟麦克风输出
- **OSC 通信**：VRChat ChatBox / Avatar 参数控制
- **SteamVR Overlay**：掌心文字显示（OpenVR）
- **点阵屏**：VRChat Avatar 点阵 LED 显示
- **语音命令**：自定义脚本控制 Avatar 参数

### 交互模式
| 模式 | 功能 | OSC 输出 |
|------|------|----------|
| translation | 语音→翻译→聊天框 | /chatbox/input |
| text | 语音→原文→聊天框 | /chatbox/input |
| control | 语音→匹配命令→控制 | /avatar/parameters/* |
| bitMapLed | 语音→Unicode→点阵屏 | /avatar/parameters/BitmapLed/* |

### 麦克风模式
- 0: 常开
- 1: 按键切换 (alt+1)
- 2: 按住说话 (V键)
- 3: VRC 静音同步

## 音频管道参数

### 麦克风采集 (PyAudio)
- 采样率：设备默认（通常 48kHz），重采样到 16kHz
- 通道：单声道
- 格式：Float32
- 缓冲区：0.1秒 (samples_per_read = 0.1 * sample_rate)

### Sherpa-ONNX 识别器
```
sample_rate: 16000
feature_dim: 80
num_threads: 1
decoding_method: greedy_search
provider: cpu
enable_endpoint_detection: true
rule1_min_trailing_silence: 2.4s
rule2_min_trailing_silence: 1.2s
rule3_min_utterance_length: 300ms
```

### 模型

https://github.com/k2-fsa/sherpa-onnx/releases/tag/asr-models

- 中英双语：`sherpa-onnx-streaming-zipformer-bilingual-zh-en-2023-02-20`
- 多语言：`sherpa-onnx-streaming-zipformer-ar_en_id_ja_ru_th_vi_zh-2025-02-10`

## OSC 协议细节

### 发送消息
```
/chatbox/input [text: String, immediate: Bool(true), notify: Bool(false)]
/avatar/parameters/{name} [value: Float|Int|Bool]
/input/Voice [value: Int(0|1)]
```

### 点阵屏协议
```
/avatar/parameters/BitmapLed/Pointer [index: Int]
/avatar/parameters/BitmapLed/DataX16 [high_byte: Int]
/avatar/parameters/BitmapLed/Data [low_byte: Int]
/avatar/parameters/BitmapLed/DataX24 [rgb: Int]  # 可选颜色
```

### 发送频率
- ChatBox：端点检测后立即发送
- 实时输出：可配置延迟 (realtimeOutputDelay)
- 点阵屏：每字符 0.2s 间隔

## 性能关键路径

### 本地识别延迟链路
```
音频采集 (100ms 缓冲)
→ 重采样到 16kHz
→ Sherpa-ONNX 流式解码 (~50-100ms)
→ 端点检测 (1.2-2.4s 静音等待)
→ 翻译 (100ms-3s)
→ OSC 发送 (<10ms)
总延迟：1.5-3s（主要是端点检测等待）
```

### 瓶颈
1. 端点检测静音等待是最大延迟源
2. 翻译 API 调用延迟
3. 点阵屏逐字符更新慢

## 配置文件结构 (client.json)

```json
{
  "userInfo": { "username": "", "password": "" },
  "baseurl": "https://...",
  "osc-port": 9000,
  "osc-ip": "127.0.0.1",
  "defaultMode": "translation",
  "micName": "default",
  "voiceMode": 0,
  "sourceLanguage": "zh",
  "targetTranslationLanguage": "en",
  "translateService": "developer",
  "TTSToggle": 0,
  "textInSteamVR": false,
  "realtimeOutputDelay": -1.0,
  "scripts": []
}
```

## 进程架构
```
主进程
├── Flask Web 服务器 (线程)
├── 麦克风识别进程 (multiprocessing)
├── 桌面音频识别进程 (multiprocessing)
├── SteamVR Overlay 线程
├── OSC 服务器线程
└── VRC 麦克风状态监听线程
```
