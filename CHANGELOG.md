# Changelog

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 与
[语义化版本](https://semver.org/lang/zh-CN/)。

## [0.2.0] - 2026-12-12

### 新增

- 支持 HEIC/HEIF 与 AVIF 静态图解码，使用纯 Rust 解码器，不引入平台原生依赖。
- HEIC/AVIF 缩略图优先读取文件内嵌的 `thmb` 条目，避免为缩略图完整解码大图；没有内嵌缩略图时回退完整解码。
- GIF 暂停/继续、上一帧/下一帧，对应 `Space`、`,`、`.`，工具栏与状态栏同步显示。
- 查看偏好持久化：窗口位置与大小、适应/1:1 缩放模式、缩略图开关，保存到平台配置目录的 `config.txt`。
- 相邻图片预加载（前后各一张），串行后台解码，不占用主图缓存 pin。
- 取消令牌：切换图片时丢弃过期解码结果，并在 GIF 逐帧解码与主图加载的关键阶段检查取消。
- JPEG 缩略图使用 `jpeg-decoder` 按 1/8、1/4、1/2 降采样，减少缩略图条的全尺寸解码。
- 缩略图并发按文件大小折算槽位，避免同时解码多张大图。

### 变更

- 主图像素上限从 2 亿收紧到 1 亿，超出时返回不支持提示。
- GIF 增加 1000 帧、256 MiB 解码总量上限，超限返回明确错误。
- 空文件夹改为居中空状态，并且只在用户主动选择空文件夹后显示。

### 修复

- 修复启动或自动打开空文件夹时顶部出现「该文件夹中没有可显示的图片」横条的问题。
- 修复点击「打开」时文件对话框阻塞 GPUI 事件循环导致的借用崩溃，对话框改为异步。
- 修复空状态仍渲染空白缩略图条的问题。

### 验证

- `cargo test --offline --workspace --jobs 1`：113 passed。
- `cargo clippy --offline --workspace --all-targets -- -D warnings` 通过。
- `cargo fmt --all -- --check` 通过。
- CI 三平台构建通过；发布 workflow 在 `v0.2.0` tag 上构建三平台产物并生成 `checksums.txt`。
- macOS universal 产物：本地 arm64 切片静态校验通过（`lipo -info` 双架构、ad-hoc 签名、与构建产物逐字节一致）；未在 Apple Silicon 实机运行。
- Windows 10 22H2 实机验收 17/17（2026-12-12）：启动到首图 1.01 s、10 MB 解码 13.3 ms、翻页 6.2–16.9 ms、空闲 81–99 MB；12 MP 冷解码 130.5 ms 与 macOS 的 130.3 ms 一致，属解码上限。详见 `docs/acceptance.md`「Windows 实机验收（0.2.0）」。
- Linux 实机验收（2026-12-12，Ubuntu 22.04.5 LTS + GNOME 42.9，VirtualBox + llvmpipe 软件 Vulkan，1280×753）：X11 轮 17 项中 14 PASS、2 PARTIAL（第 12 项 GIF 帧率、第 16 项启动到首图 3.93 s）、1 环境阻塞（第 2 项本机 X11 拖拽源不可用）；Wayland 轮 15 PASS / 2 PARTIAL（第 12 项 GIF 帧率中位 472.56 ms、第 15 项 RSS 含 llvmpipe 软件渲染缓冲），原生 DnD、全屏与 0.2.0 的 HEIC/AVIF、配置持久化（含 v1→v2 迁移）、空文件夹提示均通过。证据 `target/accept-linux/x11/`、`target/accept-linux/wayland/`，详见 `docs/acceptance.md`「Linux 实机验收（0.2.0）」。

### 已知限制

- Linux：2026-12-12 已在真实 Ubuntu 22.04 GNOME 桌面完成 X11 与 Wayland 两轮实机验收（X11 14 PASS / 2 PARTIAL / 1 环境阻塞；Wayland 15 PASS / 2 PARTIAL），发布产物可运行。未达项与注意：llvmpipe 软件渲染下 GIF 帧率仅 ~3–4 fps（X11，252.6–349.8 ms/帧）与中位 472.56 ms/帧（Wayland）；首图约 3.9–4.0 s、RSS 含软件渲染缓冲（300 张约 313 MB），帧率/首图/内存类指标需在真实 GPU 机器复测。X11 轮拖拽因本机 GTK3 拖拽源 `drag-begin` 不触发而无法验证（Wayland 轮原生 DnD 通过），建议人工用文件管理器复测；滚轮缩放/触控板手势两轮均未覆盖。另：验收期间出现过 GDM 登录屏抢占 seat 导致会话 inactive、合成器停帧的环境故障，用 `loginctl activate 2` 恢复，非应用缺陷；复现时先确认 `loginctl` 中当前会话为 active。
- AVIF 没有内嵌 `thmb` 时仍需完整解码后缩小。
- HEIC/AVIF 的 EXIF 方向未单独处理，`irot`/`imir` 交由解码器处理。
- 当前未做代码签名；Windows SmartScreen、macOS Gatekeeper 首次运行提示仍存在。macOS arm64 切片仅做静态校验，未在 Apple Silicon 实机运行。
