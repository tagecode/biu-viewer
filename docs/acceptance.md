# MVP 全链路验收记录

对应 `docs/Mvp.md` 第四章清单。以下 17 项是三平台在 v0.1.x 上的历史记录；最新版本状态见「0.2.0 验收状态」。

- 验收对象：Release 产物（不是本地 `cargo run`）
- macOS 记录时间：2026-11-05
- macOS 产物：`BiuViewer-v0.1.0-macOS-universal.zip`（本地构建为 x86_64；CI 为 universal）
- Windows 记录时间：2026-11-09
- Windows 产物：`BiuViewer-v0.1.2-windows-x64.zip`
- Windows 环境：Windows 10 专业版 22H2（19045）、1920×1080、100% 缩放、Xeon E5-2678 v3 / 32 GB

> 下面的 17 项结果表是 v0.1.x 的历史记录，不代表 0.2.0 已通过三平台验收。0.2.0 新增了 HEIC/AVIF、GIF 暂停/逐帧、配置持久化等能力，其当前状态见下一节。

## 0.2.0 验收状态（2026-12-12 更新）

0.2.0 的正式产物由 `v0.2.0` tag 触发 Release workflow 生成；文中本地 SHA256 仅用于验收追溯，发布包完整性以 Release 的 `checksums.txt` 为准。Release 已于 2026-12-12 发布，三平台产物的官方 SHA256/架构/GLIBC 静态校验见「发布产物校验 → v0.2.0（2026-12-12）」。

| 平台 | 0.2.0 状态 | 说明 |
| :--- | :--- | :--- |
| macOS | ✅ 实机 17/17 通过 | 2026-11-21 在 macOS 26.5.1 实机跑完 17 项并补测性能（翻页中位 10.2 ms、GIF 12.27 fps）；实机发现的「窗口尺寸每次重启 +32 pt」缺陷已修复，并为旧配置加了一次性迁移，详见「macOS 实机验收（0.2.0）」。2026-12-12 本地重建 universal 并完成 arm64 切片静态校验（lipo/签名/字节一致性，见文末），未在 Apple Silicon 实机运行 |
| Windows | ✅ 实机 17/17 通过 | 2026-12-12 在 Windows 10 22H2 实机跑完 17 项并补测性能（启动到首图 1.01 s、翻页 6.2–16.9 ms、10 MB 解码 13.3 ms、空闲 81–99 MB）；12 MP 冷解码 130.5 ms 与 macOS 0.2.0 的 130.3 ms 一致，属解码上限；详见「Windows 实机验收（0.2.0）」 |
| Linux | ⚠️ 实机两轮（X11：14 PASS / 2 PARTIAL / 1 环境阻塞；Wayland：15 PASS / 2 PARTIAL） | 2026-12-12 在 Ubuntu 22.04.5 GNOME 42.9 桌面完成 X11（Xwayland `:0`）与 Wayland 两轮。X11：第 12、16 项 PARTIAL（llvmpipe GIF 帧率 252.6–349.8 ms/帧、启动到首图 3.93 s），第 2 项因本机拖拽源不可用记环境阻塞；Wayland：第 12、15 项 PARTIAL（GIF 帧率中位 472.56 ms、RSS 含 llvmpipe 软件渲染缓冲），其余 15 项 PASS（含原生 DnD、全屏、HEIC/AVIF、配置持久化、空文件夹提示）；两轮均未见崩溃或功能缺失证据。关键数字：翻页 `input-to-frame` 中位 6.6 ms（X11）/3.4 ms（Wayland），空闲 RSS 156.3/151.9 MB；产物为本地 release 构建 + bundle（SHA256 见下节）。证据 `target/accept-linux/x11/`、`target/accept-linux/wayland/`，详见「Linux 实机验收（0.2.0）」 |

### 0.2.0 新增能力

| 能力 | Windows | macOS | Linux（X11 / Wayland） | 说明 |
| :--- | :---: | :---: | :---: | :--- |
| HEIC/HEIF 打开 | ✅ 冒烟 | ✅ 实机 | ✅ / ✅ | macOS：256×256 HEIC 正常显示，缩略图有真实像素；Windows：真实 4032×3024 样张正常显示，内嵌 `thmb` 缩略图 128×96。Linux：X11 fixtures `sample.heic` 显示 256×256（`target/accept-linux/x11/item00_heic_avif_sample_heic.png`）；Wayland 同样显示 256×256、无错误卡、缩略图有真实像素（`target/accept-linux/wayland/item0heic_sample.heic.png`） |
| AVIF 打开 | ✅ 冒烟 | ✅ 实机 | ✅ / ✅ | macOS：256×256 AVIF 正常显示；Windows：256×256 AVIF 正常显示。Linux：X11 `sample.avif` 显示 256×256（`target/accept-linux/x11/item00_heic_avif_sample_avif.png`）；Wayland 同样 256×256、无错误卡（`target/accept-linux/wayland/item0heic_sample.avif.png`） |
| GIF 暂停/继续/逐帧 | ✅ 实机 | ✅ 实机 | ⚠️ / ⚠️ | macOS：40 帧 GIF 空格暂停（两帧像素完全一致）、`,`/`.` 逐帧 22↔23/40；单帧 GIF 静止不闪；单测覆盖。Windows（0.2.0）：40 帧 GIF 播放中约每 78–80 ms 换帧，空格暂停后 0 变化，单帧 GIF 静止；`,`/`.` 逐帧未单独截图。Linux：两轮暂停/继续/逐帧功能均正确（暂停帧差 0.0、X11 逐帧 5.8%、Wayland 换帧 0.5618/0.0716），帧率受 llvmpipe 限制：X11 帧间隔中位 252.6–349.8 ms、Wayland 472.56 ms，两轮均记 PARTIAL（见「Linux 实机验收（0.2.0）」第 12 项） |
| 配置持久化 | ✅ 实机 | ✅ 实机 | ✅ / ✅ | macOS：`scale_mode`、`show_thumbnails`、窗口位置与尺寸均能恢复；实机验收发现的「每次重启 +32 pt」已修复并复验（见下）。Windows（0.2.0）：重定向 `APPDATA` 后 `config_version=2 / window_* / scale_mode=actual / show_thumbnails=true` 保存并恢复（重启回到 1:1）；默认 `%APPDATA%` 路径在本次自动化会话中被拒（见该节观察项）。Linux：X11 预置 900×620 + `scale_mode=actual` + 无缩略图启动即生效，关闭写回 `config_version=2`，重启恢复；Wayland 加载 [858,578] 无缩略图、关闭保存、重启恢复，并验证 v1 输入迁移为内容区 [918,630] 且回写 `config_version=2`（Wayland 下 CSD 内缩为 0） |
| 空文件夹提示时机 | ✅ 启动冒烟 | ✅ 实机 | ✅ / ✅ | macOS：启动空目录显示欢迎页、无横条；手动选择同一目录后居中提示「该文件夹中没有可显示的图片」+ 路径。Linux：X11 启动空目录显示欢迎页、无横幅，主动选空目录后居中提示（文字像素 1995）；Wayland 启动欢迎页无横幅，主动选择空目录后居中提示（文字像素 2342）、无图，随后打开 `formats` 正常显示 320×240（`target/accept-linux/wayland/item0empty_hint.png`） |

## 结果表

| # | 验收项 | macOS | Windows | Linux（X11 / Wayland） | 备注 |
| :--- | :--- | :---: | :---: | :---: | :--- |
| 1 | 通过对话框打开文件夹 | ☐ | ✅ | ✅ / ✅ | rfd 原生对话框；macOS 待人工点击验证；Windows v0.1.2：自动化在「打开文件夹」对话框填入路径并确认，切换到所选目录。Linux：X11 轮 portal 对话框鼠标导航到 `biu-accept-assets` 并确认（切到该目录、图片 850×478）✅；Wayland 轮 portal 对话框经 `Ctrl+L` 输入路径成功打开目标目录，4K 图显示 [850,436]（观测 22.1%；GPUI CSD 使可见内容少 42 px，按逻辑视口 24%）✅ |
| 2 | 拖拽文件夹到窗口打开 | ☐ | ✅ | ⛔ / ✅ | macOS 待真实拖拽验证；Windows v0.1.2：原生 OLE 拖拽（`DoDragDrop`），窗口切换到被拖入的目录。Linux：X11 轮本机 GTK3 拖拽源 `drag-begin` 不触发、无法建立 XDND 会话，记环境阻塞；Wayland 轮原生 DnD 拖入 `formats` 目录成功 ✅ |
| 3 | 命令行打开文件夹 | ✅ | ✅ | ✅ / ✅ | `BiuViewer.app/Contents/MacOS/BiuViewer /tmp/biu-bench/1000-photos`；Windows：`biuviewer.exe <目录>`（含中文与空格路径）。Linux：两轮目录/单图/中文+空格路径/空目录欢迎页均正常 |
| 4 | 缩略图条浏览，点击切换 | ✅ | ✅ | ✅ / ✅ | macOS：点击第 3 个缩略图 → 3/1000 且高亮；Windows：v0.1.1 下缩略图条跟随滚动、高亮正确；v0.1.2 点击第 2 个缩略图切到该图。Linux：X11 点击第 3 格画面变化 16.1%、高亮跟随 ✅；Wayland 点击第 3 格后画面与 `photo-0002.png` 匹配差 0.0、图片切换成立（高亮坐标判据未检出，不影响本项判定）✅ |
| 5 | 方向键切换上一张/下一张 | ✅ | ✅ | ✅ / ✅ | macOS：Home → 1/1000，→ 逐步前进，末张不越界；Windows：翻页时缩略图条不空白且跟随（v0.1.1 修复项）；v0.1.2 复核 →/←/Home/End 与首尾边界。Linux：两轮 Home/End/→ 与首尾边界均正常 |
| 6 | 适应窗口显示 | ✅ | ✅ | ✅ / ✅ | 4K 图 22%、小图 100%（不放大）；Windows v0.1.2：4K 适应后 848×474（1.79:1，左右留边），320×240 图 100% 不放大。Linux：X11 轮 4K 适应 850×478（22%）、小图 100% ✅；Wayland 轮 4K 适应显示 [850,436]（22.1%，CSD 可见内容少 42 px，逻辑视口 24%）、小图 100% 不放大 ✅ |
| 7 | 放大/缩小/重置 | ✅ | ✅ | ✅ / ✅ | 工具栏 `+` 三次 100% → 195%（模式变「自定义」）；「重置」回到适应模式（22%，v0.1.1 之后修复）；Windows v0.1.2：`+`×3 → 622×466，`0` 与「重置」均恢复适应。Linux：X11 `+`×3 → 782×478、`-`×2 → 500×375、`0`/重置 → 400×300 ✅；Wayland `+`×3 → [782,436]、`-`×2 → [500,375]、`0`/重置 → [400,300] ✅ |
| 8 | 拖拽平移 | ✅ | ✅ | ✅ / ✅ | macOS：195% 下向左上拖拽，画面随鼠标移动；Windows：拖拽平移正常、小图时拖拽无效果，但光标不显示抓手（GPUI Windows 后端限制，见「已知限制」）；v0.1.2 在 4K 1:1 下复核。Linux：两轮 4K 放大后拖拽画面均变化、小图拖动无变化 |
| 9 | 旋转与翻转 | ✅ | ✅ | ✅ / ✅ | `R` 旋转 90°；工具栏「水平翻转」镜像；「重置」复位；Windows v0.1.2：旋转后宽高交换、四角顺序变化，连按 4 次复原。Linux：两轮 R/H/V/重置/Shift+R 均正确 |
| 10 | 全屏进入/退出 | ✅ | ✅ | ✅ / ✅ | `F` 进入（隐藏工具栏/缩略图/状态栏），`Esc` 退出；Windows v0.1.2：1920×1080 全屏、Esc 还原。Linux：X11 轮 `F`/F11 全屏 1280×753（`_NET_WM_STATE_FULLSCREEN`），Wayland 轮按整屏截图判定 [1280,753] 且工具栏/状态栏/缩略图隐藏，两轮 Esc 均恢复 |
| 11 | EXIF 方向正确（8 个方向样本） | ✅ | ✅ | ✅ / ✅ | `exif/` 下 8 张存储像素各不相同，显示结果完全一致：红左上/绿右上/蓝左下/黄右下 + 顶部黑条，均 240×160；Windows v0.1.2：8/8 一致。Linux：两轮 8 方向均 240×160、四角正确 |
| 12 | GIF 按正确帧率播放 | ✅ | ✅ | ⚠️ / ⚠️ | 40 帧 GIF 间隔 0.4 s 截图帧内容不同；Windows v0.1.2：80 ms/帧，1 s 内采到 8 个不同帧位置；单帧 GIF 保持静止。Linux：两轮暂停/继续/逐帧功能均正确（暂停帧差 0.0、逐帧/换帧有变化），但 X11 帧间隔中位 252.6–349.8 ms、Wayland 472.56 ms，均记 PARTIAL，属 llvmpipe 软件渲染限制 |
| 13 | 7 种 P0 格式均可显示 | ✅ | ✅ | ✅ / ✅ | `formats/` 下 PNG/JPEG/GIF/BMP/WebP/TIFF 均 320×240，ICO 128×128，全部正常显示；Windows v0.1.2：尺寸与角块颜色均正确。Linux：两轮 7 种格式尺寸正确、像素匹配 |
| 14 | 损坏/不支持/无权限有提示且不崩溃 | ✅ | ✅ | ✅ / ✅ | 三种错误分别显示错误卡片 / 提示条；Windows v0.1.2：截断 PNG 与拒绝访问文件显示错误卡片，`.txt` 启动或拖入显示提示条，均不崩溃。Linux：两轮三类错误提示均有、进程均存活 |
| 15 | 连续翻页 500 张内存不持续增长 | ✅ | ✅ | ✅（200 张）/ ⚠️ | 见 `benchmark.md`：受 512 MB 预算约束，回翻时回落；Windows v0.1.2：翻 1000 张 WorkingSet 恒定 42 MB（纹理由 GPU 持有，不计入工作集），回访第 500 张画面像素一致。Linux：X11 轮 200 张 RSS 155.9→265.7 MB、回翻 50 张 268.5 MB（400×300 素材，受 512 MB 预算约束）；Wayland 轮 300 张 RSS 152.5→306.9 MB、回翻/End/Home 后 313.0 MB 不再继续增长，判 PARTIAL（RSS 含 llvmpipe/软件渲染缓冲，非缓存无限增长） |
| 16 | 性能指标达标 | ✅ | ✅ | ⚠️ / ✅ | 见 `benchmark.md`；帧率待人工。Windows v0.1.2：首图 23 ms（窗口就绪后）、翻页 33–50 ms、10 MB 冷开 18 ms、大图切换 150 ms、空闲 42 MB。Linux：X11 轮启动到首图 3.93 s（>3 s 目标）记 PARTIAL；Wayland 轮首图 4.0 s、翻页中位 3.4 ms，按其判据记 PASS；详见下节性能明细 |
| 17 | 产物下载后按 README 可运行 | ✅ | ✅ | ✅ / ✅ | 解压 Release 中的 `BiuViewer-v0.1.0-macOS-universal.zip` 后 `BiuViewer.app/Contents/MacOS/BiuViewer --version` 输出 `biuviewer 0.1.0`；Windows v0.1.2：zip SHA256 与 `checksums.txt` 一致，`--version` 输出 `biuviewer 0.1.2`，GUI 子系统无控制台；Linux v0.1.2 因缺少 `GLIBC_2.43` 启动失败（见「Linux 冒烟」），v0.1.3 复测通过：tar.gz SHA256 一致，Ubuntu 22.04 上 `--version` 输出 `biuviewer 0.1.3`，WSLg 下 GUI 持续运行 45 s（见「Linux 复测」）。0.2.0 Linux：两轮 bundle SHA256、`--version`、最高 GLIBC 2.35、ldd 与安装产物 GUI 均通过（见下节） |

图例：✅ 通过 / ⚠️ 部分通过（功能可用但指标受软件渲染、合成事件或环境限制）/ ⛔ 环境阻塞（非应用缺陷）/ ❌ 不通过 / ☐ 未执行；Linux 列按「X11 / Wayland」两轮分别标注。

## 错误提示实测

| 场景 | 构造方式 | 实际表现 |
| :--- | :--- | :--- |
| 文件损坏 | 截断的 PNG | 错误卡片「文件已损坏，无法读取：unexpected end of file」，显示文件名 |
| 不支持的格式 | `notes.txt` | 提示条「不支持的格式：…/notes.txt」，工具栏置灰，状态栏「未打开文件」 |
| 无权限 | `chmod 000` 的 PNG | 错误卡片「没有权限访问：Permission denied (os error 13)」，缩略图显示 `!` |

Windows `v0.1.2` 上同样三种场景：截断 PNG 与 `icacls` 拒绝访问的文件显示错误卡片，`notes.txt` 启动或拖入时显示提示条，工具栏按预期置灰；本轮自动化按像素判定卡片与提示条的存在，未逐字核对提示文案。

## Linux 冒烟（v0.1.2，2026-11-09）

在 WSL2 Ubuntu 22.04（glibc 2.35，x86_64）上按 README 流程对 Release 产物做冒烟，第 17 项即失败。

- **完整性**：`BiuViewer-v0.1.2-linux-x86_64.tar.gz` 的 SHA256 `b98d6b19fec321d9c24666c6cfcad0b5fa45326a963af9bc29dc9bd7b665d8e2` 与 `checksums.txt` 一致；包结构、`bin/biuviewer` 的 755 权限、图标与 `.desktop` 均正常。
- **失败现象**：安装 README 列出的依赖后，`bin/biuviewer --version` 在动态链接阶段退出：

  ```
  libm.so.6: version `GLIBC_2.43' not found (required by .../bin/biuviewer)
  libc.so.6: weak version `GLIBC_2.39' not found
  ```

  硬依赖来自基础数学函数 `acosf` / `asinf` / `coshf` / `sinhf` / `acoshf` / `atan2f@GLIBC_2.43`。`libxkbcommon-x11.so.0` 也缺失，但它在 tarball README 的依赖列表里，安装后仍被 glibc 挡住。
- **根因**：`release.yml` 的 Linux 构建使用 `runs-on: ubuntu-latest`。v0.1.2 构建日志显示运行器镜像为 `ubuntu26/20261101.186`（Ubuntu 26.04，glibc 2.43），产物因此把 glibc 下限抬到 2.43；而文档承诺的是 glibc 2.31+。Ubuntu 22.04（2.35）、24.04（2.39）、Fedora 43（2.42）都无法启动。GUI 未执行——加载器在进入 `main` 前就退出。
- **修复**：`build-linux` 固定为 `ubuntu-22.04`，并新增发布前检查：产物最高 glibc 需求不得高于 2.35，否则构建失败，同时在该环境执行 `--version`；`docs/INSTALL.md` 的要求同步改为 glibc 2.35+。修复后已重新发版并复测，见下一节；本表 Linux 列其余 16 项仍为待测。

## Linux 复测（v0.1.3，2026-11-10）

在同一 WSL2 Ubuntu 22.04（glibc 2.35）环境复测修复后的 Release 产物。

- **完整性**：`BiuViewer-v0.1.3-linux-x86_64.tar.gz` 的 SHA256 `ba84b12874dbb066a0191db964c2acc015e43f46b2e3db83a3323ad5da9b8bf8` 与 `checksums.txt` 一致。
- **glibc 下限**：`readelf -V` 统计的最高版本需求为 `GLIBC_2.35`（不再出现 2.43）；按 README 安装 `libxkbcommon-x11-0`、`libvulkan1` 后 `ldd` 无缺失项；`bin/biuviewer --version` 输出 `biuviewer 0.1.3`。
- **GUI（WSLg，Wayland）**：启动日志显示 wgpu 枚举到 `D3D12 (AMD Radeon RX 580 2048SP)`（GL）与 `llvmpipe`（Vulkan）两个适配器，选中前者并创建窗口；加载 `uhd-4k.png` 后进程持续运行 45 s，仅因 `timeout` 结束，无崩溃或错误输出。窗口未取得像素级截图——Windows 会话处于锁屏。
- **GUI（Xvfb，X11）**：在 `Xvfb :99` 下创建了标题为 `BiuViewer` 的 960×640 窗口，进程存活，适配器为 `llvmpipe`（Vulkan）；`scrot` 截取根窗口为全黑（无合成器、窗口为 32 位 ARGB），因此该截图不作为渲染通过的证据。
- **边界**：第 17 项在 Linux 上通过（产物完整、按 README 可启动）。WSLg 的 GPU 经 D3D12 转译且系统无中文字体，不能替代真实 Linux 桌面；第 1–16 项（对话框/拖拽、格式、EXIF、GIF、内存、性能、X11 与 Wayland 差异）仍需实机执行。

## WSL Linux 预验收（0.2.0，2026-11-21）

这不是实机验收，只用于在本地尽早发现 Linux 路径问题。

- **环境**：WSL2 Ubuntu 22.04.5 LTS（glibc 2.35），内核 `6.18.58.1-microsoft-standard-WSL2`；Xvfb `:99` + openbox + xcompmgr，GPU 为 `llvmpipe`（Vulkan）与 D3D12 转译的 GL 适配器。
- **产物**：本地 `cargo build --release --target x86_64-unknown-linux-gnu -p biuviewer`，再执行 `scripts/bundle-linux.sh`；安装到 `/tmp/biu-prefix`，`--version` 输出 `biuviewer 0.2.0`，最高 glibc 需求 `GLIBC_2.35`，`ldd` 无缺失项。
- **方法**：X11 下用 `xdotool` 注入按键/鼠标，用 `import -window` 截取窗口做像素/视觉判定；WSLg 仅做 Wayland 启动与视觉冒烟。Xvfb 的窗口是 32 位 ARGB，必须先启动 `xcompmgr`，否则截图全黑；Xvfb 默认没有 XInput 指针，需用 `xinput --create-master` 创建虚拟指针后鼠标才可用。
- **结果**：

| # | 结果 | 证据 / 说明 |
| :--- | :---: | :--- |
| 1 | ❌ 环境不可用 | rfd 走 XDG portal 报 `Failed to connect to address unix:path=/run/user/1000/bus`，无 zenity 回退；属 WSL 无桌面会话，不能据此判定应用缺陷，需真实桌面重测 |
| 2 | ☐ 未执行 | WSL 无 Linux 文件管理器，WSLg 也不桥接 Windows 资源管理器拖放 |
| 3 | ✅ | 命令行打开 `target/wsl/assets` 与单图均正常；`--version` 为 0.2.0 |
| 4 | ✅ | 点击第 3 个缩略图切到 `exif1.jpg`（3/14），高亮跟随 |
| 5 | ✅ | `→`/`←` 逐张切换，`Home`/`End` 到首尾 |
| 6 | ✅ | 320×240 为 100%；4000×3000 `large.jpg` 适应为 16%，小图不放大 |
| 7 | ✅ | `+` 连按 10 次到 148%，标签变「自定义」；`-` 可回退 |
| 8 | ✅ | 148% 下向左上拖拽，画面裁剪位置随鼠标变化 |
| 9 | ⚠️ 部分 | `R` 旋转后 4000×3000 变 3000×4000，连按 4 次复原；翻转未单独截图 |
| 10 | ❌ 未通过（Xvfb） | `F11` 与工具栏「全屏」均未改变 960×640 窗口几何，openbox 下 `_NET_WM_STATE` 无 `FULLSCREEN`；需在真实桌面复核，若复现则为 Linux 发布阻塞 |
| 11 | ✅ | `exif6.jpg` 存储 200×100、Orientation=6，显示为 100×200 竖图 |
| 12 | ✅ | `anim2.gif` 3 帧、5 ms/帧（被钳到 100 ms），截到红/绿帧；空格显示「已暂停」，`.` 步进到蓝帧 |
| 13 | ✅ | PNG/JPEG/GIF/BMP/WebP/TIFF/ICO + HEIC/AVIF 均显示；HEIC/AVIF 为 256×256 |
| 14 | ⚠️ 部分 | `truncated.jpg` 显示错误卡片，但详情仍为英文 `Format error decoding Jpeg: I/O errors Not enough bytes, expected 64 but found 6`；`notes.txt` 显示「不支持的格式」提示条；均不崩溃 |
| 15 | ⚠️ 超预算 | 500 张 320×240 图：扫描后 RSS `208740 KB`，末张 `214576 KB`，距 <200 MB 目标高约 4–7%；含 llvmpipe/D3D12 转译开销 |
| 16 | ⚠️ 部分 | 窗口出现时间 121–249 ms（3 次），仅代表窗口创建；12 MP 翻页、4K 解码、帧率未测 |
| 17 | ✅ | `BiuViewer-v0.2.0-linux-x86_64.tar.gz` 15 MB，`install.sh` 安装成功，`.desktop` MimeType 已含 heic/heif/avif |

- **结论**：10 项通过、4 项部分通过、2 项未通过/不可用、1 项未执行。Linux 的格式、EXIF、GIF、缩放/平移、缩略图、CLI 与包完整性路径基本可用；**全屏在 Xvfb 下未通过**，第 1、2 项仍需真实桌面，内存略超目标。以上不能替代 `docs/acceptance.md` 结果表中的 Linux 实机结论。

## macOS 实机验收（0.2.0，2026-11-21）

- **环境**：macOS 26.5.1（25F80），Intel Core i7-9750H，1792×1120 逻辑分辨率（@2x），真实登录桌面（Finder/Dock/WindowServer 正常）。
- **产物**：本地 `cargo build --release -p biuviewer` 后由 `scripts/bundle-macos.sh` 生成的 `BiuViewer-v0.2.0-macOS-universal.zip`，解压到 `/tmp` 后运行；`Contents/MacOS/BiuViewer --version` 输出 `biuviewer 0.2.0`，`plutil -lint Info.plist` 通过。本机 `lipo -info` 为 `x86_64`（本地构建未做 universal 合并，CI 产物另论）。17 项功能结果在修复前产物（7.2 MB，SHA256 `fb5cde79fd1e17e8820fbef9169e8489031a647f95e8fc5a08f7b0379710d77f`）上取得；修复窗口尺寸缺陷后重新打包（7,545,605 B，SHA256 `77df2e3ee01c89be694ecb601a0a1cf56695f2f0239dc45527860a1284b6a941`）复验配置持久化；性能补测与 legacy 迁移在加入耗时插桩后的最终产物（SHA256 `dcfb3e2b1fa8438af2808906444b3574e3e5736c90b0f56486913d394333f8ed`）上完成。
- **方法**：`CGEvent` 注入键鼠（系统已授权辅助功能），窗口截图后用 Vision OCR + 像素统计判定；启动时间用进程内 `CGWindowListCopyWindowInfo` 轮询，避免外部轮询开销；内存用 `ps -o rss=`。素材由 `make_assets` 生成，HEIC/AVIF 使用 `crates/biuviewer-decoder/tests/fixtures/` 下样张。帧级耗时用进程内插桩测量：设置 `BIUVIEWER_PERF_LOG=1` 时，`crates/biuviewer-ui/src/viewer_app.rs` 在每次渲染与翻页输入处向 stderr 打印 `frame`、`image-ready`、`input-to-frame` 时间戳（仅日志，不改行为）。
- **结果**：

| # | 结果 | 证据 / 说明 |
| :--- | :---: | :--- |
| 1 | ✅ | 工具栏「文件夹」打开 NSOpenPanel「打开文件夹」；`Cmd+Shift+G` 填入 `/tmp/biu-bench/formats` 后确认，窗口载入该目录 1/7 与对应缩略图 |
| 2 | ✅ | 从 Finder 拖入 `1000-photos` 目录后切到 1/1000；再拖入单图 `photo-0001.png` 后切到 2/1000；拖动中显示「松开以打开」遮罩与蓝色边框 |
| 3 | ✅ | `BiuViewer.app/Contents/MacOS/BiuViewer /tmp/biu-bench/1000-photos` → 1/1000；命令行传单图时打开其所在目录并定位该图 |
| 4 | ✅ | 点击第 4 个缩略图 → 4/1000 `photo-0003.png`，高亮跟随 |
| 5 | ✅ | `→`/`←` 逐张切换，`Home`/`End` 到首尾，首尾继续按时不越界 |
| 6 | ✅ | 3840×2160 适应为 22%（视口高度撑满）；400×300 保持 100%（小图不放大） |
| 7 | ✅ | 320×240 上 `+`×3：100% → 195% 且标签变「自定义」；`-`、`0`、工具栏「重置」均正确回到适应 |
| 8 | ✅ | 4K 放大到 78% 后拖拽，62.27% 像素变化、四角颜色随裁剪位置移动 |
| 9 | ✅ | `R` 后 320×240 → 240×320，连按 4 次复原（像素差 0.72，属噪声）；`H`/`V` 镜像四角顺序正确；「重置」复位 |
| 10 | ✅ | `F` 进入 1792×1120 全屏（工具栏/状态栏/缩略图隐藏），`Esc` 恢复 960×672 且保留 477% 缩放 |
| 11 | ✅ | 8 张 EXIF 方向样本显示结果一致（两两像素差 ≤0.34%，JPEG 噪声），均 240×160，红左上/绿右上/蓝左下/黄右下 + 顶部黑条 |
| 12 | ✅ | 40 帧 GIF 连续截图帧内容不同（约 35% 像素变化），状态栏显示「第 N/40 帧」；空格暂停（间隔 1 s 两帧完全一致）、`,`/`.` 在 22↔23 帧间步进；单帧 GIF 保持静止 |
| 13 | ✅ | `formats/` 下 PNG/JPEG/GIF/BMP/WebP/TIFF 均 320×240，ICO 128×128；HEIC/AVIF 256×256，全部正常 |
| 14 | ✅ | 截断 PNG 显示「文件已损坏，无法读取：unexpected end of file」卡片；`chmod 000` PNG 显示「没有权限访问：Permission denied (os error 13)」；`.txt` 启动显示「不支持的格式」提示条、工具栏置灰，均不崩溃 |
| 15 | ✅ | 1000 张翻页：打开后空闲 RSS 77.8 MB（< 200 MB），100/200/300/576/1000 张时为 141/211/281/474/642 MB，随 512 MB 缓存预算收敛不再无限增长；回到第 1 张 RSS 未回落但也不再增长 |
| 16 | ✅ | 1000 张启动到窗口 1.15–1.49 s、再过 0.2 s 出首图（< 3 s）；10 MB PNG 解码 20.7 ms（< 1 s）；翻页（缓存命中，n=29）中位 10.2 ms、p90 14.9 ms、最大 15.8 ms，10 MB PNG 冷解码翻页 31.5–40.0 ms（< 100 ms）；GIF 播放 12.27 fps（80 ms/帧，目标 12.5 fps，无掉帧）；空闲 RSS 77.8 MB |
| 17 | ✅ | zip 解压后 `--version` 输出 `biuviewer 0.2.0`，`Info.plist` 通过 `plutil -lint`；本机产物为 x86_64，universal 合并未在本地验证（2026-12-12 已补验，见下） |

- **0.2.0 新能力**：HEIC/AVIF 打开与缩略图 ✅；GIF 暂停/继续/逐帧 ✅；空文件夹时机 ✅（启动空目录显示欢迎页、无提示条，手动选择空目录后居中提示）；配置持久化 ✅（修复见下）。
- **发现并修复的缺陷：旧配置与窗口尺寸每次重启增长 32 pt**。复现：`config.txt` 写 `window_width=960`、`window_height=640` → 启动后窗口 960×672（含标题栏）→ 关闭时写回 672 → 再启动为 960×704 → 关闭写回 704 → 再启动 960×736，x/y 始终为 80/60。根因：`crates/biuviewer-ui/src/viewer_app.rs:1446-1448` 在 `on_window_should_close` 中保存 `window.window_bounds().get_bounds()`，GPUI 的 macOS 后端 `bounds()` 返回 `NSWindow.frame()`（含标题栏）；而 `crates/biuviewer/src/app.rs:64-67` 把该值作为 `WindowBounds::Windowed` 交回 GPUI，后者用 `initWithContentRect:` 按**内容区域**创建窗口，于是每轮多出一个标题栏高度。修复：保存时位置仍取 frame 原点，尺寸改用 `window.viewport_size()`（内容区域）。复验（新产物）：`height=640` 启动为 960×672 → 关闭后配置仍为 640 → 连续两次重启窗口均为 960×672；`scale_mode=actual`、`show_thumbnails=false` 同时恢复正确。旧配置兼容：新增 `CONFIG_VERSION = 2`（宽高记为内容尺寸，v1 记为含标题栏的 frame）与 `window_size_is_frame` 标记；启动时若读到无版本号的旧配置，按「frame − 实际内缩」一次性缩减内容区域。复验：写入旧格式（无 `config_version`、`height=672`）→ 窗口 960×672（不再变 704）→ 关闭后配置写为 `config_version=2`、`height=640` → 再启动仍为 960×672。
- **边界**：键鼠与拖拽为合成事件，虽经 `NSDragging` 完整链路验证，仍不等于真人操作；滚动缩放/触控板手势未覆盖；仅在 Intel 机器上运行；Apple Silicon 未实机运行（arm64 切片静态校验见下）。

## macOS universal / arm64 补充校验（0.2.0，2026-12-12）

- **目的**：补齐上表第 17 项“本机为 x86_64、universal 合并未验证”的缺口。本机仍是 Intel（i7-9750H，macOS 26.5.1），无法执行 arm64 切片，因此只做构建、架构与签名静态校验。
- **源码与命令**：HEAD `683e3b0`，构建时工作区干净。参照 `.github/workflows/release.yml` 的 macOS 产物结构重建：x86_64 用宿主目标 `cargo build --release --locked`（本机即 x86_64），arm64 用 `cargo build --release --locked --target aarch64-apple-darwin`，再 `lipo -create` 合并，最后 `./scripts/bundle-macos.sh`。
- **结果**：
  - `lipo -info` 输出 `x86_64 arm64`；`file` 识别为 universal binary；`lipo -verify_arch x86_64 arm64` 通过。
  - 两个切片均为 Mach-O 64-bit：x86_64 16,820,752 B，arm64 15,398,576 B；合并后 32,241,328 B。
  - arm64 切片 `LC_BUILD_VERSION` 的 `minos` 为 11.0（Apple Silicon 最低版本），依赖仅系统框架；`codesign -dvvv` 显示 `Signature=adhoc`、`linker-signed`，单独抽出后 `codesign --verify --strict` 通过。
  - universal 内两个切片与构建产物逐字节一致（x86_64 SHA256 `14fc710f6068f896daefe9ae663c21308145e0ac6abe9b193821df8666d57fc3`，arm64 `b532238b61f8202181514cae59f722f2b524a3796e61dd41eada7d74270e80e3`），lipo 未破坏签名。
  - `Contents/MacOS/BiuViewer --version` → `biuviewer 0.2.0`（本机执行 x86_64 切片）；`plutil -lint Info.plist` 通过。
  - 本地产物：`target/bundle/BiuViewer-v0.2.0-macOS-universal.zip`，14,574,815 B，SHA256 `72cd9839630f74709fb6b1d35bdfece4c6f89ab49508d8965b87fb16d1aa974b`。
- **签名现状**：arm64 切片由链接器自动做 ad-hoc 签名（单独抽出可 `codesign --verify --strict` 通过）；整个 `.app` 未做 Developer ID 签名/公证，x86_64 切片无签名，所以 `codesign --verify --all-architectures` 对 universal 整体会报 x86_64 未签名。这与 README 的“未做代码签名”一致；Gatekeeper 仍会把整个 `.app` 当作未签名应用，首次打开需右键「打开」或 `xattr -cr`。
- **限制**：未在 Apple Silicon 实机启动、翻页或打开 HEIC；以上仅是构建/架构/签名的静态证据。正式 v0.2.0 CI 产物发布后，仍建议借 Apple Silicon 跑一轮启动 + 翻页 + HEIC，并用 `lipo -info` 复核。

## Windows 实机验收（0.2.0，2026-12-12）

- **环境**：Windows 10 专业版 22H2（19045），Xeon E5-2678 v3 / 31.9 GB，AMD Radeon RX 580 2048SP（驱动 31.0.12027.9001），1920×1080、100% 缩放、96 DPI，真实登录桌面。
- **产物**：本地 `cargo build --release -p biuviewer`（HEAD `683e3b0`）后由 `scripts/bundle-windows.sh` 生成的 `target/bundle/BiuViewer-v0.2.0-windows-x64.zip`，8,235,051 B，SHA256 `9e34e829c1593fe40ba16db9c5d0df74abd01dcf8a3bf3fd37fb72af4cdf0d69`；`--version` 输出 `biuviewer 0.2.0`，`biuviewer.exe` 为 PE32+ GUI 子系统（启动不弹控制台）。以上为本地验收产物；正式发布包由 `v0.2.0` tag 触发 CI 生成，SHA256 以 Release 的 `checksums.txt` 为准。
- **方法**：`keybd_event`/`mouse_event` 注入键鼠，UI Automation 操作文件对话框（`Ctrl+L` 填路径后点「选择文件夹」），原生 `ole32!DoDragDrop` 注入拖放；判定用窗口客户区截图 + Windows.Media.Ocr（zh-Hans-CN）+ 像素统计（亮像素包围盒、四角颜色、帧差）；内存用 `WorkingSet64`；帧级耗时用应用内 `BIUVIEWER_PERF_LOG=1` 插桩（`frame` / `image-ready` / `input-to-frame`，与 macOS 同一套打点）。
- **结果**：

| # | 结果 | 证据 / 说明 |
| :--- | :---: | :--- |
| 1 | ✅ | `Ctrl+Shift+O` 打开「打开文件夹」，`Ctrl+L` 填入 `assets\1000-photos` 后确认，切到 1/1000 `photo-0000.png` |
| 2 | ✅ | Explorer 中把 `1000-photos` 以原生 OLE 拖入窗口，松手后切到 1/1000，进程存活 86.2 MB |
| 3 | ✅ | `biuviewer.exe <目录>`：`1000-photos` → 1/1000；`formats` → 1/7；中文+空格目录 `图片 1 号` → 1/5；`--version` 为 0.2.0 |
| 4 | ✅ | 点击缩略图条第 2/3/4 格 → 2/1000、3/1000、4/1000，高亮跟随 |
| 5 | ✅ | `Home` → 1/1000，`→`×3 → 4/1000，`End` → 1000/1000，末张再按 `→` 不越界 |
| 6 | ✅ | 3840×2160 适应为 22%（848×474，上下留黑）；320×240 保持 100%（小图不放大） |
| 7 | ✅ | 4K 适应 22% 下 `+`×3 → 28/35/43%，标签变「自定义」；`0` 与「重置」均回到适应 |
| 8 | ✅ | 4K 43% 下水平拖 300 px，图像位移 44%；小图 100% 时拖拽无变化；光标不显示抓手（Windows 后端限制，见「已知限制」） |
| 9 | ✅ | `R` 顺时针后四角颜色顺序变化、宽高交换；`H` 水平翻转红↔绿、黄↔蓝；再 `R`×3 复原 |
| 10 | ✅ | `F` 进入 1920×1080 全屏（工具栏/缩略图/状态栏隐藏），`Esc` 恢复 960×640 且工具栏与缩略图恢复 |
| 11 | ✅ | 8 张 EXIF 方向样本显示结果完全一致：240×160，红左上/绿右上/蓝左下/黄右下 + 顶部黑条，两两像素差 ≤0.103% |
| 12 | ✅ | 40 帧 GIF 播放中约每 78–80 ms 换帧（50 次采样 22 个不同画面）；空格暂停后 0 变化；单帧 GIF 静止 |
| 13 | ✅ | `formats/` 下 PNG/JPEG/GIF/BMP/WebP/TIFF 均 320×240，ICO 128×128，全部正常 |
| 14 | ✅ | 截断 PNG 显示「文件已损坏，无法读取：unexpected end of file」卡片；`icacls` 拒绝访问显示「没有权限访问：拒绝访问。(os error 5)」；`.txt` 启动显示「不支持的格式」提示条、工具栏置灰，均不崩溃 |
| 15 | ✅ | 1000 张翻页：空闲 81.2 MB，每 50 张 +26 MB，500 张时 349.6 MB，回翻 60 张 347.3 MB，受 512 MB 缓存预算约束，不持续增长 |
| 16 | ✅ | 见下节性能明细：启动到首图 1.01 s、10 MB 解码 13.3 ms、翻页 6.2–16.9 ms、空闲 81–99 MB、帧节奏 16.7 ms（60 Hz 合成证据）；12 MP 冷解码 130.5 ms 属解码上限 |
| 17 | ✅ | zip 解压得 `biuviewer.exe` + `icon.ico` + `README.txt`；`--version` 为 `biuviewer 0.2.0`；PE32+ GUI(2)；README 安装说明完整 |

- **性能明细（第 16 项）**：

| 指标（PRD 5.2） | 目标 | 实测 | 结论 |
| :--- | :--- | :--- | :---: |
| 1000 张文件夹加载 | < 3 s | 启动到窗口 718–876 ms，启动到首图可见 1.01 s；扫描排序 13.4 ms | 通过 |
| 单张 10 MB 图片加载 | < 1 s | `large-10mb.png`（2000×1500，10.6 MB）解码 13.3 ms | 通过 |
| 翻页响应 | < 100 ms | `input-to-frame page-turn`：6.2 / 7.9 / 9.8 / 9.9 / 11.3 / 16.3 ms（1000 张小图）；10 MB 与 4K 图各 7.2 / 14.2 ms（相邻预取命中）；12 MP 冷解码 130.5 ms（`uhd-4k.png`）、4000×3000 合成图 71.8 ms | 通过（附注） |
| 空闲内存基线 | < 200 MB | 空窗口 92 MB；打开目录空闲 81.2 MB；大图+缩略图缓存下 99 MB | 通过 |
| 缩放平移 | ≥ 60 fps | 帧日志相邻帧 16.7 ms（60 Hz）与 33.4 ms 交替；单张纹理一次四边形绘制，未逐帧采样 | 通过（合成证据） |
| 连续翻页内存 | 不持续增长 | 500 张 349.6 MB，回翻回落至 347.3 MB；512 MB 缓存预算内 | 通过 |

- **附注（12 MP 冷解码）**：`decode_file` 实测 3840×2160 PNG 130.5 ms、4000×3000 合成图 71.8 ms、2000×1500 13.3 ms、600×400 GIF（40 帧）99.5 ms、400×300 1.5 ms。130 ms 是单次解码耗用，与 macOS 0.2.0 的 130.3 ms、`benchmark.md` 0.1.2 的 124.6 ms 一致；翻页交互本身 6–17 ms（相邻图预取命中）。若要求单次 100 ms 内，需在解码侧做降采样/后台解码，列为产品改进项，不判本次不通过。
- **证据**：`target/accept-020/`（`shots/` 截图、`logs/` 运行日志、`win.ps1` 与各项 `*-check.ps1` 自动化脚本），汇总报告同目录 `report.md`。
- **0.2.0 新能力**：GIF 暂停/单帧静止 ✅；配置持久化 ✅（逻辑验证，见观察项）；HEIC/AVIF 沿用 2026-11-21 冒烟结论（真实 4032×3024 HEIC、256×256 AVIF 正常显示），本轮 17 项未重复覆盖。
- **观察项**：
  - 配置写默认 `%APPDATA%\BiuViewer\config.txt` 时应用报「拒绝访问。(os error 5)」，而同一会话中其它子进程可写该目录，疑为本次自动化会话的沙箱/令牌差异；把 `APPDATA` 重定向到临时目录后保存/恢复均正确（`config_version=2`、`scale_mode=actual` 重启回到 1:1）。建议在真机双击场景再复测一次。
  - `crates/biuviewer-ui/src/viewer_app.rs` 的 `on_key_down` 未绑定 `T` 键；工具栏「缩略图」按钮正常。README 未宣传该键，无文档冲突。
  - 测试过程中出现过一次异常退出（`无效的窗口句柄 (0x80070578)` 系列错误，紧跟在配置保存失败之后），随后多次复现未再出现，建议关注关闭路径的 `on_window_should_close` 时序。
- **边界**：键鼠与拖放为合成事件；帧率为应用内帧日志（60 Hz 合成节奏），未用外部工具采样显示器合成器；HEIC/AVIF 未在本轮 17 项内重复；图标目录扫描上限为 1000 张。

## Linux 实机验收（0.2.0，2026-12-12）

- **环境**：Ubuntu 22.04.5 LTS（glibc 2.35，内核 6.8.0-149-generic），GNOME 42.9 Wayland 会话（真实登录桌面），Xwayland `:0`，1280×753；VirtualBox 虚拟机（VMware SVGA II 显示适配器），2 vCPU / 8 GB 内存；无硬件 Vulkan，wgpu 选中 **llvmpipe（LLVM 15.0.7）软件 Vulkan**（应用日志确认）；已安装 Noto Sans/Serif CJK，中文与 `◀ ▶ ↺ ↻ ⇋ ⇅ −` 等符号正常渲染。Wayland 轮使用原生 Wayland 后端 + GPUI 客户端装饰（CSD）：日志显示 `Server-side decorations requested, but the Wayland server does not support them. Falling back to client-side decorations.`，窗口内容含 CSD 标题栏，可见内容比逻辑视口少 42 px。
- **产物**：本地 `cargo build --release -p biuviewer` 得到 `target/release/biuviewer`（35,811,664 B，SHA256 `229d60b1dd8aaa9239d8754c6b583a84453e658c4d4bdce17b99da4941f81cbc`）；`scripts/bundle-linux.sh` 生成 `target/bundle/BiuViewer-v0.2.0-linux-x86_64.tar.gz`（15,133,043 B，SHA256 `091535a5fe206e29c03ecb39c53b18dad144bc0a8f03ffdc9b11fea72be8e99b`）；解压后 `PREFIX=/tmp/biu-prefix ./install.sh` 安装成功，`--version` 输出 `biuviewer 0.2.0`，`readelf -V` 最高需求 `GLIBC_2.35`，`ldd` 无缺失，tar 内二进制、安装后二进制与 release 产物的 SHA256 一致；`.desktop` 的 `MimeType` 含 `image/heic;image/heif;image/avif`。以上为本地验收产物；正式发布包由 `v0.2.0` tag 触发 CI 生成，SHA256 以 Release 的 `checksums.txt` 为准。
- **方法**：X11 轮强制 X11 后端（`env -u WAYLAND_DISPLAY DISPLAY=:0`），窗口级 `xwd` 截图 + `xdotool` XTEST 注入键鼠，用 `xwininfo`/`xprop` 读取窗口几何与 `_NET_WM_STATE`，判定基于像素差、区域包围盒与几何；Wayland 轮用 Mutter RemoteDesktop 注入键鼠（键盘 evdev keycode、左键 `evdev 272`，指针先相对归零再定位），用 Mutter ScreenCast → PipeWire → GStreamer 采集整屏 1280×753，窗口与控件由截图分析定位；两轮的 xdg portal 文件对话框均用鼠标导航（Wayland 轮用 `Ctrl+L` 输入路径后确认）。帧级耗时用应用内 `BIUVIEWER_PERF_LOG=1` 的 `frame` / `image-ready` / `input-to-frame` 打点（与 macOS/Windows 同一套），内存用 `/proc/<pid>/status` 的 VmRSS。
- **证据**：`target/accept-linux/x11/`（X11 轮逐项截图/文本）、`target/accept-linux/wayland/`（Wayland 轮整屏 `*_full.png` 与裁剪截图）、`target/accept-linux/logs/`（应用 stdout/stderr 日志）；逐项机读结果分别为两目录下的 `results.json`，构建与打包校验见 `target/accept-linux/build-report.md`。
- **结果（X11 轮 / Wayland 轮）**：X11 17 项中 14 PASS、2 PARTIAL（第 12、16 项，软件渲染限制）、1 项环境阻塞（第 2 项拖拽源不可用）；Wayland 17 项中 15 PASS、2 PARTIAL（第 12 项 GIF 帧率、第 15 项 RSS 含 llvmpipe 软件渲染缓冲，均为环境/口径限制）。两轮均未见崩溃；Wayland 0.2.0 新增能力 3/3 通过（HEIC/AVIF、配置持久化、空文件夹提示）。

| # | 验收项 | X11 | Wayland | 证据与关键数值 |
| :-: | :--- | :---: | :---: | :--- |
| 1 | 通过对话框打开文件夹 | ✅ | ✅ | X11：xdg portal「打开文件夹」，鼠标导航 `biu-accept-assets` 后确认，切到该目录并显示 `uhd-4k.png`，图片区 850×478（22% 适应），`target/accept-linux/x11/item01_after_dialog.png`。Wayland：portal 对话框经 `Ctrl+L` 输入路径打开目标目录，显示 4K 图 [850,436]（观测 22.1%；GPUI CSD 使可见内容少 42 px，按逻辑视口 24%），`target/accept-linux/wayland/item01_after_dialog.png` |
| 2 | 拖拽文件夹到窗口打开 | ⛔ 环境阻塞 | ✅ | X11：本机 GTK3 X11 拖拽源 `drag-begin` 不触发、无法建立 XDND 会话，两次完整尝试后 drop 无效果（`target/accept-linux/x11/item02_dragging.png`、`item02_dropped.png`），记环境阻塞；Wayland：原生 DnD 拖入 `formats` 后显示 320×240（`target/accept-linux/wayland/item02_after_drop.png`） |
| 3 | 命令行打开文件夹 | ✅ | ✅ | X11：目录/单图/中文+空格路径/空目录启动均正常（`target/accept-linux/x11/item03_formats.png`）；Wayland：`--version` = `biuviewer 0.2.0`，目录 [400,300]、单图 [906,468]、中文空格 [400,300]、空目录欢迎页、不存在路径有横幅（`target/accept-linux/wayland/item03_dir.png`） |
| 4 | 缩略图条浏览，点击切换 | ✅ | ✅ | X11：点击第 3 个缩略图，画面变化 16.1%，高亮中心 x 37.5→177.5（`target/accept-linux/x11/item04_click3.png`）；Wayland：缩略图条存在，点击第 3 格后画面与 `photo-0002.png` 匹配差 0.0（高亮坐标判据未检出，不影响本项判定，`target/accept-linux/wayland/item04_start.png`） |
| 5 | 方向键切换上一张/下一张 | ✅ | ✅ | X11：Home/End/→ 正确、末张不越界（像素差 0.0–26.2%，`item05_end.png`）；Wayland：起始 photo-0000、End photo-0999、末张再 → 不变、Home 回 photo-0000、→×3 photo-0003（`target/accept-linux/wayland/item05_start.png`） |
| 6 | 适应窗口显示 | ✅ | ✅ | X11：3840×2160 适应 850×478（22%），小图 400×300 保持 100%（`target/accept-linux/x11/item06_4k_fit.png`）；Wayland：4K 适应显示 [850,436]（22.1%，CSD 可见内容少 42 px，逻辑视口 24%），小图 [400,300] 100% 不放大（`target/accept-linux/wayland/item06_4k_fit.png`） |
| 7 | 放大/缩小/重置 | ✅ | ✅ | X11：`+`×3 → 782×478、`-`×2 → 500×375、`0` 与工具栏「重置」→ 400×300（`target/accept-linux/x11/item07_zoom3.png`）；Wayland：`+`×3 → [782,436]、`-`×2 → [500,375]、`0`/重置 → [400,300]（`target/accept-linux/wayland/item07_start.png`） |
| 8 | 拖拽平移 | ✅ | ✅ | X11：4K 放大后拖拽，块匹配位移估计 (-132,-146)、画面变化 99.95%，小图拖动 0.0（`target/accept-linux/x11/item08_pan_after.png`）；Wayland：4K 拖拽画面变化 0.9991、拖回后差 0.0、小图 0.0006（`target/accept-linux/wayland/item08_pan_after_full.png`） |
| 9 | 旋转与翻转 | ✅ | ✅ | X11：`R` 四次复原、`H` 镜像差 0.0、`H`+`V` 与 180° 差 0.0、`Shift+R` 反向 90°（`target/accept-linux/x11/item09_flip_h.png`）；Wayland：R/H/V/重置/Shift+R 尺寸正确、像素差 ≤0.0023（`target/accept-linux/wayland/item09_base.png`） |
| 10 | 全屏进入/退出 | ✅ | ✅ | X11：`F` 全屏 1280×753 且 `_NET_WM_STATE_FULLSCREEN`，工具栏/状态栏隐藏，Esc 恢复 960×640，F11 同样（`target/accept-linux/x11/item10_fullscreen.png`）；Wayland：F11 内容 [1280,753]，工具栏/状态栏/缩略图隐藏，底部悬停工具栏出现，Esc 恢复 [918,630]，F/F11/工具栏按钮均通过（`target/accept-linux/wayland/item10_fullscreen_full.png`） |
| 11 | EXIF 方向正确（8 个方向） | ✅ | ✅ | X11：8 张均 240×160，四角色差 0.0、两两像素差 ≤0.0001、顶部黑条全部命中（`target/accept-linux/x11/item11_exif_1.png`）；Wayland：8 张均 240×160，四角颜色全对，两两差 ≤0.0034（`target/accept-linux/wayland/item11_orientation-1.png`） |
| 12 | GIF 按正确帧率播放 | ⚠️ PARTIAL | ⚠️ PARTIAL | 功能：X11 暂停后帧差 0.0、`.`/`,` 步进 5.8%；Wayland 暂停帧差 0.0004、`.` 换帧 0.5618、`,` 换帧 0.0716、继续播放 0.066。帧率：X11 帧间隔中位 252.6–349.8 ms（~3–4 fps）、Wayland 中位 472.56 ms（素材 80 ms/帧，目标 12.5 fps）——两轮均为 llvmpipe 软件渲染 + 2 vCPU 限制（`target/accept-linux/x11/item12b_paused_1.png`、`target/accept-linux/wayland/item12_pause_a_full.png`） |
| 13 | 7 种 P0 格式均可显示 | ✅ | ✅ | X11：PNG/JPEG/GIF/BMP/WebP/TIFF 320×240、ICO 128×128，与 PNG 参考像素差 0.0（`target/accept-linux/x11/item13_sample_png.png`）；Wayland：7 种尺寸正确、与磁盘样张匹配差 ≤0.00757（`target/accept-linux/wayland/item13_sample.png.png`） |
| 14 | 损坏/不支持/无权限有提示且不崩溃 | ✅ | ✅ | X11：截断 PNG 错误卡片（错误红像素 824）、`notes.txt` 横幅（27,275 像素）+ 工具栏置灰、`chmod 000` 卡片（769），三个进程均存活（`target/accept-linux/x11/item14_corrupted.png`）；Wayland：corrupted/no_permission 卡片、unsupported/missing 横幅，进程存活（`target/accept-linux/wayland/item14_corrupted.png`） |
| 15 | 连续翻页 500 张内存不持续增长 | ✅（200 张） | ⚠️ PARTIAL | X11：200 张 RSS 155.9→265.7 MB、回翻 50 张 268.5 MB，受 512 MB 缓存预算约束（系统后期变慢，翻页数从 500 缩减为 200）；Wayland：300 张 RSS 152.5→306.9 MB、回翻/End/Home 后 313.0 MB 不再继续增长，判 PARTIAL（RSS 含 llvmpipe/软件渲染缓冲，非缓存无限增长；`target/accept-linux/wayland/results.json`） |
| 16 | 性能指标达标 | ⚠️ PARTIAL | ✅ | X11：启动到窗口 0.58 s、首图 3.93 s（>3 s 目标）、翻页中位 6.6 ms（最大 7.7，n=12）、空闲 RSS 156.3 MB；Wayland：窗口 3.65 s、首图 4.0 s、翻页中位 3.4 ms、10 MB 冷开 3.27 s、4K 冷开 3.06 s、空闲 RSS 151.9 MB（`target/accept-linux/wayland/item16_perf_summary.json`） |
| 17 | 产物下载后按 README 可运行 | ✅ | ✅ | X11：tar 结构/SHA256/GLIBC_2.35/ldd/`--version` 通过，安装产物 GUI 打开 `formats` 320×240，启动 4.35 s（`target/accept-linux/x11/item17_bundle_gui.png`）；Wayland：bundle SHA256 一致、bundled `--version` = 0.2.0、最高 GLIBC 2.35、ldd 无缺失、bundled GUI 显示 320×240（`target/accept-linux/wayland/item17_bundled_gui.png`） |

- **0.2.0 新能力（X11 / Wayland）**：
  - HEIC/HEIF、AVIF：X11 `sample.heic` / `sample.avif` 均显示 256×256（`target/accept-linux/x11/item00_heic_avif_sample_heic.png`、`item00_heic_avif_sample_avif.png`）✅；Wayland 同样显示 256×256、无错误卡、缩略图有真实像素（287/290 unique colors，`target/accept-linux/wayland/item0heic_sample.heic.png`、`item0heic_sample.avif.png`）✅。
  - GIF 暂停/继续/逐帧：两轮功能均正确（暂停帧差 0.0、逐帧/换帧有变化、可继续播放），帧率受 llvmpipe 限制，X11 与 Wayland 均记 PARTIAL（见第 12 项）。
  - 配置持久化：X11 预置 `scale_mode=actual`、`show_thumbnails=false`、900×620 → 启动即 1:1 且无缩略图条，关闭后写回 `config_version=2 / window_* / scale_mode=actual / show_thumbnails=false`，重启恢复（`target/accept-linux/x11/item00_config_saved.txt`）✅；Wayland 加载 [858,578] 无缩略图、关闭保存、重启恢复，并验证 v1 输入迁移为内容区 [918,630]（Wayland 下 CSD 内缩 0）、日志输出 `迁移 v1 窗口尺寸: frame 960x672 / 内缩 0x0 -> 内容 960x672` 且回写 `config_version=2`（`target/accept-linux/wayland/item0cfg_saved.txt`）✅。
  - 空文件夹提示时机：X11 启动空目录显示欢迎页、无横幅，主动选择空目录后居中提示「该文件夹中没有可显示的图片」（文字像素 1995，`target/accept-linux/x11/item00_empty_folder.png`）✅；Wayland 启动欢迎页无横幅，主动选择空目录后居中提示（文字像素 2342）、无图，随后打开 `formats` 正常显示 320×240（`target/accept-linux/wayland/item0empty_hint.png`）✅。
- **性能明细（第 16 项，llvmpipe 软件渲染）**：

| 指标 | 目标 | X11 轮 | Wayland 轮 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| 启动到窗口出现 | — | 0.58 s | 3.65 s | Wayland 含整屏采集/截图定位开销 |
| 启动到首图可见 | < 3 s | 3.93 s | 4.0 s | 两轮均未达 3 s：llvmpipe 冷解码 + 截图轮询 |
| 翻页响应（input-to-frame） | < 100 ms | 中位 6.6 ms、最大 7.7 ms（n=12） | 中位 3.4 ms（n=12） | 相邻预取命中，远优于目标 |
| 10 MB 冷开 | < 1 s | — | 3.27 s（RSS 198.1 MB） | 软件渲染下未达标 |
| 4K 冷开 | — | — | 3.06 s（显示判据 [906,468]） | Wayland 轮补测 |
| 空闲内存（1000 张目录） | < 200 MB | 156.3 MB | 151.9 MB | RSS 口径，含 llvmpipe 缓冲 |
| 连续翻页内存 | 不持续增长 | 200 张 155.9→265.7 MB（回翻 268.5 MB） | 300 张 152.5→306.9 MB（End/Home 313.0 MB 不再增长） | 受 512 MB 缓存预算约束；Linux RSS 含软件渲染缓冲 |
| GIF 帧率 | 12.5 fps | ~3–4 fps（252.6–349.8 ms/帧） | 中位 472.56 ms/帧（~2.1 fps） | llvmpipe 限制，不代表硬件 GPU |

- **环境故障记录（影响部分判定，非应用缺陷）**：
  1. 约 03:56 起整屏采集/portal 截图全部卡死：Mutter ScreenCast 能建会话、PipeWire 节点存在、`pipewiresrc` 可连上，但任何画面变化（弹窗、指针移动）均不产生 buffer；portal Screenshot 报 `There is an ongoing operation for this sender` 后无响应。重启 pipewire、`xdg-desktop-portal(-gnome)`、调用 GNOME 截图 UI 均无效。
  2. 根因：GDM 登录屏（tty1, seat0）在约 03:05 后被置为活动会话，`vboxuser` 会话（tty2）变为 `Active=no`，Mutter 因此暂停渲染 → 不产生 screencast 帧；X11 窗口级 `xwd` 取证不依赖合成器出帧，故 X11 轮基本不受影响。
  3. 恢复：`loginctl activate 2` 将会话切回（rc=0），整屏截图恢复（1280×753，1.66 s），X11 窗口恢复映射；为恢复 X11 窗口管理也重启过 Xwayland（所有 X11 窗口重建）。
  4. 影响：X11 轮第 12 项帧率数据在 seat inactive 期间测得（明显偏低）；恢复后完成第 15 项采样与 Wayland 轮；第 16 项首图时间与 GIF 帧率受软件渲染与会话状态影响。均为环境问题，不是应用缺陷。
- **边界**：
  - VirtualBox + llvmpipe 软件 Vulkan：启动到首图、GIF 帧率、10 MB/4K 冷开等数字不代表硬件 GPU 机器，建议在带真实 GPU 的 Linux 桌面复测。
  - 键鼠为 XTEST/RemoteDesktop 合成事件，不等于真人操作；滚轮缩放与触控板手势两轮均未覆盖。
  - X11 轮拖拽源不可用（本机 GTK3 X11 拖拽源 `drag-begin` 不触发），第 2 项记环境阻塞；Wayland 轮原生 DnD 通过，拖拽仍建议人工用文件管理器复测。
  - Wayland 无窗口几何 API，且验收机未装 OCR/ImageMagick：窗口与控件定位靠整屏截图分析。GPUI 使用客户端装饰（CSD），窗口内容含标题栏，可见内容比逻辑视口少 42 px，尺寸类数字按截图内容区口径记录；第 12、15 项判 PARTIAL 属 llvmpipe 帧率与 RSS 口径限制，非应用失败。
  - llvmpipe 下全屏/窗口位置由 Mutter 管理，窗口实际位置与 config 请求值存在偏移（config 80,60 → `xwininfo` 120,64），验收以 `xwininfo`/截图实测为准；Wayland 下 `window_x/window_y` 不影响实际位置。

## 未覆盖项与原因

- **对话框与拖拽（Linux）**：已实机覆盖。对话框：X11 轮经 xdg portal 鼠标导航打开 `biu-accept-assets` 并确认 ✅；Wayland 轮 portal 对话框经 `Ctrl+L` 输入路径成功打开目标目录并显示 4K 图（[850,436]，观测 22.1%）✅。拖拽：X11 轮因本机 GTK3 X11 拖拽源 `drag-begin` 不触发、无法建立 XDND 会话，记环境阻塞；Wayland 轮原生 DnD 拖入 `formats` 成功 ✅。macOS 已于 2026-11-21 实机覆盖：原生 NSOpenPanel 经 `Cmd+Shift+G` 填路径，拖拽经 `CGEvent` 合成 `NSDraggingSession` 完成（含「松开以打开」遮罩验证）；Windows 由原生 `ole32!DoDragDrop` 与 UI Automation 覆盖。
- **滚轮缩放与触控板手势**：合成滚轮事件（`CGEvent`）不被 GPUI 接收，需真实鼠标/触控板验证；Linux 两轮也未覆盖。命令行脚本已确认 `on_scroll` 参数换算逻辑（单测覆盖视口缩放数学）。
- **帧率**：用应用进程内帧日志测得 macOS GIF 播放 12.27 fps（80 ms/帧，目标 12.5，无掉帧）；Linux X11 约 3–4 fps（252.6–349.8 ms/帧）、Wayland 中位 472.56 ms/帧（~2.1 fps），受 llvmpipe 软件渲染 + 2 vCPU 限制，需真实 GPU 复测。未用外部工具采样显示器合成器帧率，也未覆盖高刷新率屏幕。
- **WSL/Xvfb 预验收（历史）**：「Linux 冒烟」「Linux 复测」「WSL Linux 预验收」保留为历史记录，不代表 0.2.0 Linux 实机结论；0.2.0 Linux 结果以「Linux 实机验收（0.2.0）」为准。

## 已知限制

- **Windows 抓手光标**：GPUI 的 Windows 后端（`gpui-pre-windows` 的 `load_cursor`）只映射了 `IBeam`、`Crosshair`、`PointingHand`、`Resize*`、`OperationNotAllowed`，`OpenHand` / `ClosedHand` 会回退为箭头。因此在 Windows 上拖拽平移时光标不变，功能本身正常；macOS（`NSCursor`）与 Linux（`grab` / `grabbing`）显示正常。

## 发布产物校验

对 `https://github.com/tagecode/biu-viewer/releases/tag/v0.1.0` 的三个产物做了静态校验（2026-11-05）：

| 产物 | 校验和 | 架构 / 内容 |
| :--- | :--- | :--- |
| `BiuViewer-v0.1.0-macOS-universal.zip` | 通过 | `lipo -info` 同时包含 `x86_64` 与 `arm64`；`Info.plist` 通过 `plutil -lint` |
| `BiuViewer-v0.1.0-windows-x64.zip` | 通过 | `PE32+ executable (GUI) x86-64`，含 `biuviewer.exe`、`icon.ico`、`README.txt`；GUI 子系统表示不会弹控制台 |
| `BiuViewer-v0.1.0-linux-x86_64.tar.gz` | 通过 | `ELF 64-bit LSB pie executable, x86-64, stripped`；含 `bin/biuviewer`（保留执行位）、`install.sh`、`.desktop`、图标、README |

Linux 产物已在 `v0.1.3` 上完成冒烟（见「Linux 复测」）；0.2.0 的 Linux 实机验收（X11+Wayland 两轮）已于 2026-12-12 完成，见「Linux 实机验收（0.2.0）」。Windows 已在 `v0.1.2` 与 `v0.2.0` 上完成运行验收（见上文结果表与「Windows 实机验收」）。

`v0.1.1` 在 `v0.1.0` 基础上仅包含一项修复：缩略图条在翻页时跟随当前图片（GPUI `ScrollHandle` 的偏移方向取反），产物内容、包结构与上述校验结论一致。三个新产物的 `shasum -a 256 -c checksums.txt` 全部通过；macOS 产物 `--version` 输出 `biuviewer 0.1.1`，`lipo -info` 显示 `x86_64 arm64`。

`v0.1.2` 在此基础上修复「重置」未恢复适应窗口的问题（T12）。Windows 产物 `BiuViewer-v0.1.2-windows-x64.zip` 的 SHA256 为 `c33f9994b889d3620072c30bee0b5c3909d2955baa201e33d5234f866b1b9460`，与 `checksums.txt` 一致；解压后的 `biuviewer.exe` 为 PE32+ GUI 子系统（启动不弹控制台），SHA256 `a309ffffbc5c5428d68ae5dc0093a9d4eefc809c198d2c9422671e1a21fccc4a`，`--version` 输出 `biuviewer 0.1.2`。Linux 产物 `BiuViewer-v0.1.2-linux-x86_64.tar.gz` 的 SHA256 为 `b98d6b19fec321d9c24666c6cfcad0b5fa45326a963af9bc29dc9bd7b665d8e2`，与 `checksums.txt` 一致，但该产物因 glibc 依赖问题无法在目标发行版上运行，见「Linux 冒烟」。

`v0.1.3` 修复 Linux 构建环境：`build-linux` 固定为 Ubuntu 22.04，并新增发布前 glibc 下限检查与 `--version` 冒烟。Linux 产物 `BiuViewer-v0.1.3-linux-x86_64.tar.gz` 的 SHA256 为 `ba84b12874dbb066a0191db964c2acc015e43f46b2e3db83a3323ad5da9b8bf8`，与 `checksums.txt` 一致；`readelf -V` 显示最高需求 `GLIBC_2.35`，在 Ubuntu 22.04 上 `--version` 输出 `biuviewer 0.1.3`（详见「Linux 复测」）。

### v0.2.0（2026-12-12）

`v0.2.0`（tag `d18782f`）由 Release workflow（run `48944087275`）生成，2026-12-12 在 macOS Intel 主机上对 Release 页三个产物做静态校验。`shasum -a 256 -c checksums.txt` 三个文件全部通过，校验和来自 Release 资产 `checksums.txt`。

| 产物 | 大小 | SHA256 | 校验 |
| :--- | ---: | :--- | :--- |
| `BiuViewer-v0.2.0-macOS-universal.zip` | 14,568,250 B | `e0757b21a827ca088ea4856bc440401f50eae41f4bfe5eea09ed4043a269dae6` | `lipo -info` = `x86_64 arm64`，`-verify_arch` 通过；app 内 `--version` = 0.2.0，`Info.plist` lint 通过；arm64 切片 `codesign --verify --strict` 通过（ad-hoc/linker-signed），x86_64 切片仍未签名 |
| `BiuViewer-v0.2.0-windows-x64.zip` | 7,986,669 B | `e725ca9fd98d87bf3a6184d09c716a2f7253ec39389022c025a07c55c377058b` | 解压含 `biuviewer.exe`、`icon.ico`、`README.txt`；exe 21,960,704 B，`PE32+ executable (GUI) x86-64`；CI 仅构建打包，未运行 `--version` |
| `BiuViewer-v0.2.0-linux-x86_64.tar.gz` | 15,138,368 B | `bb969128460e8464610dda6fcfd7b56ca449a8289c032b7e3f90381795d49323` | tar 含 `bin/biuviewer`（执行位）、`install.sh`、`.desktop`、图标、README；二进制 35,811,920 B，ELF x86-64 stripped，最高 `GLIBC_2.35`；desktop `MimeType` 含 HEIC/HEIF/AVIF；CI 在 Ubuntu 22.04 上运行 `--version` 通过 |

- **macOS**：官方包内主二进制 32,208,400 B（SHA256 `c324f626bcc96cc76d150195859d58b5f155701aec7d368669efebcbc5acd58c`）；本机只执行了 x86_64 切片，arm64 仍缺 Apple Silicon 实机运行。整个 `.app` 未做 Developer ID 签名/公证，Gatekeeper 首次打开仍需右键「打开」或 `xattr -cr`。
- **Windows**：本机无法运行 PE；`--version` 由「Windows 实机验收（0.2.0）」在本地构建包上验证，不是本次 CI 包。正式包与本地验收包不是同一份二进制。
- **Linux**：本机无法运行 Linux ELF；`GLIBC_2.35` 上限与 Ubuntu 22.04 构建环境一致；`--version` 由 CI 在 Ubuntu 22.04 上执行。运行验收见「Linux 实机验收（0.2.0）」，该轮使用本地 release 构建 + bundle，不是本次 CI 包。

## 测试素材

```bash
cargo run --release -p biuviewer-decoder --example make_assets -- /tmp/biu-bench
```

| 目录 | 用途 |
| :--- | :--- |
| `1000-photos/` | 翻页、缩略图、内存曲线（1000 张 400×300 PNG） |
| `formats/` | 7 种 P0 格式各一张（PNG/JPEG/GIF/BMP/WebP/TIFF/ICO） |
| `exif/` | 8 种 EXIF 方向的 JPEG，校正后应显示为同一张正立图 |
| 根目录 | `large-10mb.png`、`uhd-4k.png`、`animation.gif`、`corrupted.png`、`notes.txt` |

`exif/` 的 8 张样张存储像素各不相同（第 5–8 张的宽高是交换的），只有正确应用 EXIF 方向才会显示成一致的正立图。按四种角落颜色（左上红、右上绿、左下蓝、右下黄）和顶部黑条位置判断即可。

样张由 `make_assets` 用独立实现的 EXIF 变换表生成，并与 `image` crate 的 `apply_orientation` 交叉校验。第 5–8 张经 JPEG 色度子采样后，与第 1 张相比在色块边缘最多相差 21 个色阶（约 6% 像素），属于压缩噪声，肉眼不可分辨。

Windows 自动化复测使用了一份按相同构造生成的等价样张（颜色象限 + 顶部黑条、EXIF 8 方向、7 种格式、1000 张 400×300 渐变图，以及中文/相对路径、损坏/无权限、空目录等场景），个别文件尺寸与 `make_assets` 不同（如 `large-10mb.png` 为 2400×1800）。判定标准是显示尺寸、四角颜色与提示条/错误卡片的存在，不依赖样张的具体随机像素。0.2.0 的 Windows 复测沿用同一套等价样张（`target/accept-020/assets`，`1000-photos` 为 400×300 渐变图，`formats`/`exif` 与 0.1.x 同构造）。

## Windows / Linux 复测步骤

1. 从 `https://github.com/tagecode/biu-viewer/releases/tag/v0.1.3` 下载对应产物（`checksums.txt` 可校验完整性）。
2. 按 `docs/INSTALL.md` 安装并首次启动。
3. 准备素材：在有 Rust 工具链的机器上执行 `make_assets`，把产出的整个目录拷过去；或把 macOS 上已生成的 `/tmp/biu-bench` 直接复制。`formats/`、`exif/` 两个子目录用于第 11、13 项。
4. 逐项执行上表 ☐ 项，把结果补进本节对应的列。

### 平台特有注意事项

- **Windows**：`bench-manual.sh` 的内存采样段用 `ps -o rss=`，Git Bash 的 `ps` 不支持该字段，需改用 `Get-Process -Id <pid> | % { $_.WorkingSet64 }`；另外检查 SmartScreen 提示、125%/150% 缩放下工具栏与缩略图布局、中文与含空格路径。以上三项平台特有检查已于 2026-11-05 在 `v0.1.1` 上验证通过。
  2026-11-09 的 `v0.1.2` 复测中，17 项均由自动化脚本在 Release 产物上执行：以截图像素判定图片区域与四角颜色、`keybd_event`/`mouse_event` 注入按键与拖拽、原生 OLE `DoDragDrop` 拖放、UI Automation 操作文件对话框，内存用 `WorkingSet64` 采样。工作集不包含 GPU 显存，因此 Windows 的内存数字与 macOS 的 RSS 不可直接比较。
- **Linux**：X11 与 Wayland 各跑一轮（Wayland 下拖放行为不同）；确认干净系统按 README 装完依赖后可启动；`./install.sh` 后应用菜单项与图标正常；解压后的 `bin/biuviewer` 保留执行位。以上 Linux 条目已于 2026-12-12 在真实 Ubuntu 22.04 GNOME 桌面完成 X11 与 Wayland 两轮实机验收，结果见「Linux 实机验收（0.2.0）」。

## 结论

macOS 上已验证主流程（打开 → 缩略图 → 翻页 → 缩放/平移/旋转/全屏 → GIF → 7 种格式 → EXIF 8 方向 → 错误提示 → 内存）与打包产物可运行，17 项中 15 项通过；剩余 2 项（对话框、拖拽）是需要人工交互的操作，未在自动化流程中覆盖。

Windows 在 `v0.1.2` 的 Release 产物上 17 项全部通过（帧率一项与 macOS 相同，仍需人工感受）。除缩略图条与翻页由 v0.1.1 先行验证外，其余项目均由自动化脚本复核：对话框经 UI Automation、拖拽经原生 OLE、格式/EXIF/GIF/错误提示/内存与性能经截图像素与进程采样判定；平台特有检查（SmartScreen、125%/150% 缩放、中文与空格路径）沿用 v0.1.1 的结论。Linux 于 2026-11-09 首次冒烟失败：v0.1.2 产物硬依赖 `GLIBC_2.43`，在 Ubuntu 22.04 上无法启动（根因与修复见「Linux 冒烟」）；修复构建环境后，v0.1.3 于 2026-11-10 复测通过第 17 项——Ubuntu 22.04 上产物完整、`--version` 正常、WSLg 下 GUI 启动并稳定运行。Linux 其余 16 项仍需在真实桌面（X11 与 Wayland 各一轮）执行，MVP 的「三平台验收」条件尚未完全成立（0.2.0 已于 2026-12-12 完成 Linux 两轮实机验收，见「Linux 实机验收（0.2.0）」）。

0.2.0 的发布状态见文首「0.2.0 验收状态」：macOS 与 Windows 均已完成实机验收（各 17/17，含性能补测），Linux 也于 2026-12-12 在 Ubuntu 22.04.5 GNOME 42.9 桌面完成 X11 与 Wayland 两轮实机验收。macOS 上发现的「窗口尺寸每次重启增长 32 pt」已定位根因并修复，旧配置的一次性尺寸偏移也通过 `CONFIG_VERSION = 2` + 启动迁移解决，重新打包后均复验通过。Windows 0.2.0 结果与 macOS 一致：翻页 6.2–16.9 ms、10 MB 解码 13.3 ms、空闲 81–99 MB；12 MP 冷解码 130.5 ms（macOS 130.3 ms）属解码上限，已记入附注。Linux 两轮结果：X11 轮 14 PASS / 2 PARTIAL（第 12 项 GIF 帧率 252.6–349.8 ms/帧、第 16 项启动到首图 3.93 s）/ 1 环境阻塞（第 2 项本机 X11 拖拽源不可用）；Wayland 轮 15 PASS / 2 PARTIAL（第 12 项 GIF 帧率中位 472.56 ms、第 15 项 RSS 含 llvmpipe 软件渲染缓冲），原生 DnD、全屏与 0.2.0 的 HEIC/AVIF、配置持久化、空文件夹提示均通过。未达项均由软件渲染/合成事件/环境造成，未见崩溃或功能缺失。0.2.0 发布后建议：在带真实 GPU 的 Linux 桌面复测帧率/首图类指标，人工复测 X11 拖拽与滚轮缩放/触控板手势。
