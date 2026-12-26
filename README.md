<div align="center">

<img src="assets/eskop.png" width="96" alt="">

# Eskop

All your email in one light app: Gmail, Outlook, Hotmail and your own domain.

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
![Linux](https://img.shields.io/badge/Linux-x64-3b6ea8)
![Android](https://img.shields.io/badge/Android-11%2B-3b6ea8)
![Mac](https://img.shields.io/badge/Mac-not%20tested-8a8a8a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](LICENSE)

<b>English</b> · <a href="docs/README.de.md">Deutsch</a> · <a href="docs/README.es.md">Español</a> · <a href="docs/README.fr.md">Français</a> · <a href="docs/README.pt-BR.md">Português (Brasil)</a> · <a href="docs/README.zh-CN.md">简体中文</a> · <a href="docs/README.ja.md">日本語</a> · <a href="docs/README.ko.md">한국어</a>

<img src="assets/preview/en.png" width="820" alt="The Eskop window with the inbox of two accounts">

<img src="assets/preview/android-en.png" width="820" alt="Eskop on an Android phone: the inbox, a message and a reply">

**[Download](https://github.com/adrielfig/Eskop/releases/latest)**

</div>

## Features

- **All your accounts together.** Gmail, Outlook, Hotmail and any domain with IMAP and SMTP, in one inbox or one by one. Type your address and Eskop looks for the servers by itself.
- **Messages arrive by themselves.** New messages show up in moments, with a notification. When you close the window, Eskop goes on in the system tray.
- **Whole conversations.** Each message is shown together with its answers, including yours. Archive, star, move, delete or report spam, one by one or many at once. Give them labels with your own names and colors, which stay on your PC.
- **Everything to write.** Formatting, attachments, drafts, a signature and suggestions of people you know. Answer, answer all or forward.
- **Search as you remember it.** It finds words in any case, with or without accents, also without internet, in the messages already on your PC. Filters narrow it down by person, subject, folder, date, attachments, unread and starred.
- **Everything at hand.** Point at a message to archive or delete it, or right-click it for the rest. Open messages beside the list, print them, save them as files or see the original.
- **Your way.** Six themes or your own colors, any font of your PC, the size of the text, of the window and of the items, and a picture behind it all with the opacity you want.
- **Private.** Images from the internet stay hidden until you ask, so that senders do not know what you opened. Messages cannot run scripts, passwords are encrypted by the system, and your mail passes through no other server.
- **Keyboard shortcuts.** The same keys as Gmail: C to compose, R to reply, E to archive, J and K to move, / to search.
- **Light.** One small program, with no installer. In the tray it puts the window away and keeps only what is needed to receive messages.
- **8 languages.** English, German, Spanish, French, Portuguese, Chinese, Japanese and Korean. It follows the language of your system, or the one you choose.

## Getting started

1. Download the file for your system from the [latest release](https://github.com/adrielfig/Eskop/releases/latest) and install it. On Windows there is nothing to install: put the program in a folder of its own.

   | System | File |
   | --- | --- |
   | Windows | `Eskop-x64.exe`, `Eskop-x86.exe` for 32-bit Windows or `Eskop-arm64.exe` for ARM processors |
   | Ubuntu, Debian, Linux Mint | `Eskop-x64.deb`: `sudo apt install ./Eskop-x64.deb` |
   | Fedora | `Eskop-x64.rpm`: `sudo dnf install ./Eskop-x64.rpm` |
   | Arch Linux | `Eskop-x64.pkg.tar.zst`: `sudo pacman -U Eskop-x64.pkg.tar.zst` |
   | Android | `Eskop-android.apk` |
   | Mac (not tested) | `Eskop-mac-arm64.dmg`, or `Eskop-mac-x64.dmg` for Intel processors |

2. Open it, click **Add account** and type your address.
3. Type your password. Gmail, Outlook and Hotmail have rules of their own: see below.

- **Windows:** tested on 64-bit Windows 10. The window uses WebView2, which comes with Windows 11 and with updated Windows 10. The program is not signed, so Windows may show a warning the first time.
- **Linux:** for 64-bit PCs, tested in containers of Ubuntu 22.04, Debian 13, Linux Mint 22, Fedora 45 and Arch Linux. GNOME only shows the tray icon with an extension; without it, open Eskop again to see the window.
- **Android:** 11 or newer, tested on an emulator with Android 17. The phone asks you to allow installing apps from outside the store. While Eskop is not on the screen, it looks for messages about every 15 minutes. To get them right away, turn on **Stay connected in the background** in the settings.
- **Mac:** made for macOS 11 or newer, but **not tested**: it was never opened on a Mac. If you try it, [tell how it went](https://github.com/adrielfig/Eskop/issues). The app is not signed by Apple: the first time, allow it in **System Settings → Privacy & Security**.

## Google and Microsoft accounts

**Gmail** works with an app password. Turn on 2-Step Verification in your Google account, create the password at [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords) and use it in Eskop.

**Outlook, Hotmail and Live** no longer accept passwords from email apps: you sign in on the page of Microsoft, which asks each app for a code. The code is free and you get it only once:

1. Open [entra.microsoft.com](https://entra.microsoft.com) and go to **App registrations → New registration**. Microsoft asks for a directory; if you have none, a free Azure account creates it.
2. Choose accounts in any organizational directory **and personal Microsoft accounts**. As redirect URI, choose **Public client/native** and type `http://localhost`.
3. Copy the **Application (client) ID** to **Settings → Sign-in with Google and Microsoft** in Eskop, and add your account.

**Google sign-in**, without an app password, is optional. At [console.cloud.google.com](https://console.cloud.google.com), create a project, set up the consent screen with yourself as a test user, create an OAuth client of type **Desktop app** and copy its ID and secret to the same place. While the project is in testing, Google asks you to sign in again every 7 days.

## Default settings

| Setting | Default |
| --- | --- |
| Language | Same as the system |
| Notify about new messages | On |
| Stay connected in the background (Android) | Off |
| Always show images from the internet | Off |
| Install updates automatically | On |
| Start with the computer | Off |
| Hardware acceleration | Off |
| Signature | None |
| Theme | Same as the system |
| Font | From the theme |
| Text size | 14 px |
| Interface size | 100% |
| Item size | Normal |
| Background image | None |
| Order | Newest first |
| Group messages in conversations | On |
| Show the beginning of the text | On |
| Show the initial of each person | Off |
| Open messages beside the list | Off |

Settings are kept in `eskop.ini` and messages in `eskop.db`: beside the program on Windows, in `~/.local/share/eskop` on Linux and in `~/Library/Application Support/Eskop` on the Mac. Eskop looks for new versions by itself. On Windows it installs them, and the new one starts the next time you open Eskop; on the other systems it tells you, and you install the new package. To remove Eskop from Windows, turn off **Start with the computer** and delete its folder. Your messages stay on the servers.

## Benchmarks

| State | CPU (one core) | CPU (whole PC) | Private memory | Eskop alone |
| --- | ---: | ---: | ---: | ---: |
| Window open | 0.19% | 0.05% | 107.4 MB | 4.5 MB |
| In the tray | 0.00% | 0.00% | 4.3 MB | 4.3 MB |

Version 0.1.0, measured over 12 seconds in each state on an Intel Core i5-2400 with Windows 10, with one account and 237 messages. With the window open, most of the memory belongs to WebView2, the browser engine of Windows. Hardware acceleration, off by default, adds about 80 MB on this PC. Results vary with the PC and the messages. To measure yours, use PowerShell 7:

```powershell
.\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
```

## Build from source

You need [Rust](https://rustup.rs) 1.95 or newer and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/adrielfig/Eskop.git
cd Eskop
cargo test
cargo build --release
```

For the other processors, add the target once and build for it:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

On Linux, install `libwebkit2gtk-4.1-dev` (or the package of your system with the same name) and use the same commands. The scripts in [`packaging`](packaging) make the packages for Linux, Android and Mac, and [`build.yml`](.github/workflows/build.yml) shows what each one needs.

The program is created at `target\release\eskop.exe`. To add a language, edit [`src/i18n.rs`](src/i18n.rs); the compiler points out whatever is missing. To include the codes of Google and Microsoft in your copy, set `ESKOP_GOOGLE_CLIENT_ID`, `ESKOP_GOOGLE_CLIENT_SECRET` and `ESKOP_MICROSOFT_CLIENT_ID` before building.

## License

[MIT](LICENSE): use, change, share and sell it freely, keeping the copyright notice.
