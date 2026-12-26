<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

一个轻巧的应用，管理你的所有邮件：Gmail、Outlook、Hotmail 和你自己的域名。

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
![Linux](https://img.shields.io/badge/Linux-x64-3b6ea8)
![Android](https://img.shields.io/badge/Android-11%2B-3b6ea8)
![Mac](https://img.shields.io/badge/Mac-%E6%9C%AA%E6%B5%8B%E8%AF%95-8a8a8a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/zh-CN.png" width="820" alt="Eskop 窗口，显示两个账号的收件箱">

<img src="../assets/preview/android-zh-CN.png" width="820" alt="Android 手机上的 Eskop：收件箱、一封邮件和一条回复">

**[下载](https://github.com/adrielfig/Eskop/releases/latest)**

</div>

## 功能

- **所有账号在一起。**支持 Gmail、Outlook、Hotmail 以及任何提供 IMAP 和 SMTP 的域名，可合并为一个收件箱，也可逐个查看。输入地址后，Eskop 会自动查找服务器。
- **邮件自动到达。**新邮件片刻即到，并显示通知。关闭窗口后，Eskop 会继续在系统托盘中运行。
- **完整的会话。**每封邮件都与它的回复一起显示，包括你自己的回复。可以逐封或批量归档、加星标、移动、删除或举报垃圾邮件。还可以添加自定义名称和颜色的标签，标签只保存在你的电脑上。
- **写信所需的一切。**格式、附件、草稿、签名，以及联系人建议。可以回复、全部回复或转发。
- **凭记忆搜索。**不区分大小写和重音符号，没有网络也能搜索已保存在电脑上的邮件。可按联系人、主题、文件夹、日期、附件、未读和星标筛选。
- **触手可及。**将鼠标指向邮件即可归档或删除，右键点击可查看更多操作。可以在列表旁边打开邮件、打印、另存为文件或查看原始邮件。
- **随你喜好。**六种主题或自定义颜色，电脑上的任何字体，文字、窗口和项目的大小，以及可调不透明度的背景图片。
- **保护隐私。**来自互联网的图片默认隐藏，需要时再显示，发件人不会知道你打开了什么。邮件不能运行脚本，密码由系统加密，你的邮件不会经过其他服务器。
- **键盘快捷键。**与 Gmail 相同的按键：C 写邮件，R 回复，E 归档，J 和 K 移动，/ 搜索。
- **轻巧。**只有一个小程序，无需安装。在托盘中会释放窗口，只保留接收邮件所需的部分。
- **8 种语言。**英语、德语、西班牙语、法语、葡萄牙语、中文、日语和韩语。默认跟随系统语言，也可以自行选择。

## 开始使用

1. 从[最新版本](https://github.com/adrielfig/Eskop/releases/latest)下载适合你系统的文件并安装。Windows 无需安装：把程序放进一个单独的文件夹即可。

   | 系统 | 文件 |
   | --- | --- |
   | Windows | `Eskop-x64.exe`；32 位 Windows 用 `Eskop-x86.exe`，ARM 处理器用 `Eskop-arm64.exe` |
   | Ubuntu, Debian, Linux Mint | `Eskop-x64.deb`: `sudo apt install ./Eskop-x64.deb` |
   | Fedora | `Eskop-x64.rpm`: `sudo dnf install ./Eskop-x64.rpm` |
   | Arch Linux | `Eskop-x64.pkg.tar.zst`: `sudo pacman -U Eskop-x64.pkg.tar.zst` |
   | Android | `Eskop-android.apk` |
   | Mac (未测试) | `Eskop-mac-arm64.dmg`；Intel 处理器用 `Eskop-mac-x64.dmg` |

2. 打开它，点击**添加账号**，然后输入你的地址。
3. 输入密码。Gmail、Outlook 和 Hotmail 有各自的规则，请看下文。

- **Windows：**已在 64 位 Windows 10 上测试。窗口使用 WebView2，Windows 11 和已更新的 Windows 10 都自带该组件。程序没有数字签名，首次打开时 Windows 可能会显示警告。
- **Linux：**适用于 64 位电脑，已在 Ubuntu 22.04、Debian 13、Linux Mint 22、Fedora 45 和 Arch Linux 的容器中测试。GNOME 需要扩展才会显示托盘图标；没有扩展时，再次打开 Eskop 即可看到窗口。
- **Android：**需要 11 或更高版本，已在 Android 17 模拟器中测试。手机会请你允许安装商店以外的应用。Eskop 不在屏幕上时，大约每 15 分钟检查一次邮件。想立即收到邮件，请在设置中开启**在后台保持连接**。
- **Mac：**为 macOS 11 或更高版本制作，但**未经测试**：从未在 Mac 上打开过。如果你试用了，请[告诉我们结果](https://github.com/adrielfig/Eskop/issues)。应用没有 Apple 签名：首次打开时，请在**系统设置 → 隐私与安全性**中允许。

## Google 和 Microsoft 账号

**Gmail** 使用应用专用密码。在 Google 账号中开启两步验证，在 [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords) 创建密码，然后在 Eskop 中使用。

**Outlook、Hotmail 和 Live** 不再接受邮件应用使用密码：你需要在 Microsoft 的页面上登录，而该页面要求每个应用提供一个代码。代码是免费的，只需获取一次：

1. 打开 [entra.microsoft.com](https://entra.microsoft.com)，进入 **App registrations → New registration**。Microsoft 要求有一个目录；如果没有，免费的 Azure 账号会为你创建。
2. 选择任何组织目录中的账号**以及个人 Microsoft 账号**。重定向 URI 选择 **Public client/native**，并输入 `http://localhost`。
3. 将 **Application (client) ID** 复制到 Eskop 的**设置 → 使用 Google 和 Microsoft 登录**，然后添加账号。

不使用应用专用密码的 **Google 登录**是可选的。在 [console.cloud.google.com](https://console.cloud.google.com) 创建一个项目，设置同意屏幕并把自己添加为测试用户，创建类型为 **Desktop app** 的 OAuth 客户端，再把它的 ID 和密钥复制到同一位置。项目处于测试状态时，Google 每 7 天会要求重新登录。

## 默认设置

| 设置 | 默认值 |
| --- | --- |
| 语言 | 与系统相同 |
| 收到新邮件时通知 | 开启 |
| 在后台保持连接（Android） | 关闭 |
| 始终显示来自互联网的图片 | 关闭 |
| 自动安装更新 | 开启 |
| 开机时启动 | 关闭 |
| 硬件加速 | 关闭 |
| 签名 | 无 |
| 主题 | 与系统相同 |
| 字体 | 使用主题字体 |
| 文字大小 | 14 px |
| 界面大小 | 100% |
| 项目大小 | 标准 |
| 背景图片 | 无 |
| 排序 | 最新的在前 |
| 将邮件按会话分组 | 开启 |
| 显示正文开头 | 开启 |
| 显示每个人的首字母 | 关闭 |
| 在列表旁边打开邮件 | 关闭 |

设置保存在 `eskop.ini` 中，邮件保存在 `eskop.db` 中：Windows 上位于程序旁边，Linux 上位于 `~/.local/share/eskop`，Mac 上位于 `~/Library/Application Support/Eskop`。Eskop 会自动检查新版本。在 Windows 上会直接安装，下次打开 Eskop 时生效；在其他系统上会通知你，由你安装新的软件包。要从 Windows 中移除 Eskop，请关闭**开机时启动**，然后删除它的文件夹。你的邮件仍保留在服务器上。

## 性能测试

| 状态 | CPU（单核） | CPU（整机） | 专用内存 | 仅 Eskop |
| --- | ---: | ---: | ---: | ---: |
| 窗口打开 | 0.19% | 0.05% | 107.4 MB | 4.5 MB |
| 在托盘中 | 0.00% | 0.00% | 4.3 MB | 4.3 MB |

版本 0.1.0，在 Intel Core i5-2400、Windows 10 上每种状态测量 12 秒，使用一个账号和 237 封邮件。窗口打开时，大部分内存属于 Windows 的浏览器引擎 WebView2。硬件加速默认关闭，开启后在这台电脑上会多占用约 80 MB。结果因电脑和邮件而异。要在你的电脑上测量，请使用 PowerShell 7：

```powershell
.\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
```

## 从源代码构建

需要 [Rust](https://rustup.rs) 1.95 或更新版本，以及 Visual Studio 的 C++ 生成工具。

```powershell
git clone https://github.com/adrielfig/Eskop.git
cd Eskop
cargo test
cargo build --release
```

对于其他处理器，先添加一次目标，再为它编译：

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

在 Linux 上，请安装 `libwebkit2gtk-4.1-dev`（或你的系统中对应的软件包），然后使用相同的命令。[`packaging`](../packaging) 中的脚本用于制作 Linux、Android 和 Mac 的安装包，[`build.yml`](../.github/workflows/build.yml) 列出了各自所需的内容。

程序会生成在 `target\release\eskop.exe`。要添加语言，请编辑 [`src/i18n.rs`](../src/i18n.rs)；编译器会指出缺少的内容。要在你的副本中包含 Google 和 Microsoft 的代码，请在构建前设置 `ESKOP_GOOGLE_CLIENT_ID`、`ESKOP_GOOGLE_CLIENT_SECRET` 和 `ESKOP_MICROSOFT_CLIENT_ID`。

## 许可证

[MIT](../LICENSE)：可自由使用、修改、分享和销售，只需保留版权声明。
