# TikTok Downloader Pro

Windows 桌面应用程序，支持 TikTok 直播录制和视频下载。

## 功能特性

- 🔴 **直播录制** - 批量监控用户，实时录制直播
- ⬇️ **视频下载** - 批量下载短视频，支持多种分辨率
- ⚙️ **代理支持** - 支持 HTTP/SOCKS5 代理，解决大陆访问问题
- 🔐 **授权验证** - 机器码绑定，保护软件权益

## 技术栈

- **前端**: HTML/CSS/JavaScript
- **框架**: Tauri 2.x
- **后端**: Rust + Node.js

## 开发环境要求

- Windows 10/11
- Rust 1.70+
- Node.js 18+
- Visual Studio Build Tools

## 构建步骤

### 1. 安装依赖

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 Node.js (推荐使用 nvm)
# https://github.com/nvm-sh/nvm

# 安装 Visual Studio Build Tools
# https://visualstudio.microsoft.com/visual-cpp-build-tools/
```

### 2. 克隆项目

```bash
git clone <your-repo-url>
cd tiktok-downloader
```

### 3. 构建开发版本

```bash
cd src-tauri
cargo tauri dev
```

### 4. 构建发布版本

```bash
cd src-tauri
cargo tauri build
```

构建完成后，安装包位于：
- `src-tauri/target/release/bundle/nsis/`
- `src-tauri/target/release/bundle/msi/`

## 使用说明

1. **首次运行**：获取机器码，联系开发者获取激活码
2. **添加监控**：在直播监控页面添加 TikTok 用户
3. **开始录制**：用户开播后点击录制按钮
4. **下载视频**：在视频下载页面粘贴链接或浏览已缓存视频

## 配置说明

在设置页面可以配置：
- 代理服务器（如果无法直接访问 TikTok）
- 默认下载路径
- 视频分辨率
- 同时下载/录制数量

## 项目结构

```
tiktok-downloader/
├── src/                      # 前端源代码
│   ├── index.html           # 主页面
│   ├── styles.css           # 样式
│   └── app.js               # 前端逻辑
├── src-tauri/               # Tauri 后端
│   ├── src/
│   │   ├── main.rs          # 入口
│   │   ├── lib.rs           # 库入口
│   │   ├── auth.rs          # 授权模块
│   │   ├── config.rs        # 配置模块
│   │   ├── tiktok.rs        # TikTok 解析模块
│   │   ├── download.rs      # 下载模块
│   │   └── recorder.rs      # 录制模块
│   ├── Cargo.toml
│   └── tauri.conf.json
├── SPEC.md                   # 项目规范
└── README.md                 # 本文件
```

## 注意事项

- 本软件仅供个人学习使用
- 下载的内容请遵守相关版权法律法规
- 直播录制功能需要 TikTok 直播链接

## 许可证

专有软件