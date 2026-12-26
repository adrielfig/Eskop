<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

모든 이메일을 가벼운 앱 하나로: Gmail, Outlook, Hotmail, 그리고 내 도메인.

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
![Linux](https://img.shields.io/badge/Linux-x64-3b6ea8)
![Android](https://img.shields.io/badge/Android-11%2B-3b6ea8)
![Mac](https://img.shields.io/badge/Mac-%ED%85%8C%EC%8A%A4%ED%8A%B8%20%EC%95%88%20%EB%90%A8-8a8a8a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b>

<img src="../assets/preview/ko.png" width="820" alt="두 계정의 받은편지함이 보이는 Eskop 창">

<img src="../assets/preview/android-ko.png" width="820" alt="Android 휴대전화의 Eskop: 받은편지함, 메시지, 답장">

**[다운로드](https://github.com/adrielfig/Eskop/releases/latest)**

</div>

## 기능

- **모든 계정을 한곳에.** Gmail, Outlook, Hotmail과 IMAP 및 SMTP를 지원하는 모든 도메인을 하나의 받은편지함에서, 또는 계정별로 볼 수 있습니다. 주소를 입력하면 Eskop이 서버를 스스로 찾습니다.
- **메일이 저절로 도착합니다.** 새 메일이 금세 나타나고 알림이 표시됩니다. 창을 닫아도 Eskop은 시스템 트레이에서 계속 실행됩니다.
- **대화 전체를 한눈에.** 메일은 내가 보낸 답장을 포함해 주고받은 내용과 함께 표시됩니다. 보관, 별표, 이동, 삭제, 스팸 신고를 하나씩 또는 한꺼번에 할 수 있습니다. 원하는 이름과 색상의 라벨도 붙일 수 있으며, 라벨은 내 PC에만 저장됩니다.
- **쓰는 데 필요한 모든 것.** 서식, 첨부 파일, 임시보관, 서명, 아는 사람 추천. 답장, 전체 답장, 전달을 할 수 있습니다.
- **기억나는 대로 검색.** 대소문자와 악센트를 구분하지 않으며, PC에 저장된 메일은 인터넷 없이도 찾습니다. 사람, 제목, 폴더, 날짜, 첨부파일, 읽지 않음, 별표로 좁혀 찾을 수 있습니다.
- **모든 기능을 가까이에.** 메일에 마우스를 올리면 보관하거나 삭제할 수 있고, 오른쪽 클릭으로 나머지 기능을 쓸 수 있습니다. 목록 옆에 열고, 인쇄하고, 파일로 저장하고, 원본을 볼 수 있습니다.
- **내 취향대로.** 여섯 가지 테마나 직접 고른 색상, PC에 있는 모든 글꼴, 글자와 화면과 항목의 크기, 그리고 원하는 불투명도로 보이는 배경 이미지.
- **개인 정보 보호.** 인터넷 이미지는 요청할 때까지 숨겨지므로 보낸 사람은 무엇을 열었는지 알 수 없습니다. 메일은 스크립트를 실행할 수 없고, 비밀번호는 시스템이 암호화하며, 메일은 다른 서버를 거치지 않습니다.
- **키보드 단축키.** Gmail과 같은 키입니다. C로 쓰기, R로 답장, E로 보관, J와 K로 이동, /로 검색.
- **가벼움.** 작은 프로그램 하나뿐이며 설치가 필요 없습니다. 트레이에서는 창을 정리하고 메일을 받는 데 필요한 것만 남깁니다.
- **8개 언어.** 영어, 독일어, 스페인어, 프랑스어, 포르투갈어, 중국어, 일본어, 한국어. 시스템 언어를 따르거나 직접 고를 수 있습니다.

## 시작하기

1. [최신 릴리스](https://github.com/adrielfig/Eskop/releases/latest)에서 사용하는 시스템에 맞는 파일을 내려받아 설치하세요. Windows에서는 설치할 필요 없이 프로그램을 별도의 폴더에 넣으면 됩니다.

   | 시스템 | 파일 |
   | --- | --- |
   | Windows | `Eskop-x64.exe`, 32비트 Windows는 `Eskop-x86.exe`, ARM 프로세서는 `Eskop-arm64.exe` |
   | Ubuntu, Debian, Linux Mint | `Eskop-x64.deb`: `sudo apt install ./Eskop-x64.deb` |
   | Fedora | `Eskop-x64.rpm`: `sudo dnf install ./Eskop-x64.rpm` |
   | Arch Linux | `Eskop-x64.pkg.tar.zst`: `sudo pacman -U Eskop-x64.pkg.tar.zst` |
   | Android | `Eskop-android.apk` |
   | Mac (테스트 안 됨) | `Eskop-mac-arm64.dmg`, Intel 프로세서는 `Eskop-mac-x64.dmg` |

2. 실행한 뒤 **계정 추가**를 클릭하고 주소를 입력하세요.
3. 비밀번호를 입력하세요. Gmail, Outlook, Hotmail에는 별도의 규칙이 있으니 아래를 참고하세요.

- **Windows:** 64비트 Windows 10에서 테스트했습니다. 창은 Windows 11과 업데이트된 Windows 10에 포함된 WebView2를 사용합니다. 서명되지 않은 프로그램이라 처음 실행할 때 Windows 경고가 나타날 수 있습니다.
- **Linux:** 64비트 PC용이며 Ubuntu 22.04, Debian 13, Linux Mint 22, Fedora 45, Arch Linux 컨테이너에서 테스트했습니다. GNOME에서는 확장 프로그램이 있어야 트레이 아이콘이 보입니다. 없으면 Eskop을 다시 열어 창을 표시하세요.
- **Android:** 11 이상용이며 Android 17 에뮬레이터에서 테스트했습니다. 스토어 밖의 앱 설치를 허용할지 휴대폰이 묻습니다. Eskop이 화면에 없을 때는 약 15분마다 메일을 확인합니다. 바로 받으려면 설정에서 **백그라운드에서 연결 유지**를 켜세요.
- **Mac:** macOS 11 이상용으로 만들었지만 **테스트하지 않았습니다**. Mac에서 열어 본 적이 없습니다. 사용해 보셨다면 [결과를 알려 주세요](https://github.com/adrielfig/Eskop/issues). Apple 서명이 없으므로 처음에는 **시스템 설정 → 개인정보 보호 및 보안**에서 허용하세요.

## Google 및 Microsoft 계정

**Gmail**은 앱 비밀번호로 작동합니다. Google 계정에서 2단계 인증을 켜고, [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords)에서 비밀번호를 만들어 Eskop에 사용하세요.

**Outlook, Hotmail, Live**는 더 이상 이메일 앱의 비밀번호를 받지 않습니다. Microsoft 페이지에서 로그인해야 하며, 이 페이지는 앱마다 코드를 요구합니다. 코드는 무료이고 한 번만 받으면 됩니다.

1. [entra.microsoft.com](https://entra.microsoft.com)을 열고 **App registrations → New registration**으로 이동하세요. Microsoft는 디렉터리를 요구합니다. 없다면 무료 Azure 계정이 만들어 줍니다.
2. 모든 조직 디렉터리의 계정 **및 개인 Microsoft 계정**을 선택하세요. 리디렉션 URI로 **Public client/native**를 선택하고 `http://localhost`를 입력하세요.
3. **Application (client) ID**를 Eskop의 **설정 → Google 및 Microsoft 로그인**에 복사한 다음 계정을 추가하세요.

앱 비밀번호 없이 사용하는 **Google 로그인**은 선택 사항입니다. [console.cloud.google.com](https://console.cloud.google.com)에서 프로젝트를 만들고, 자신을 테스트 사용자로 추가해 동의 화면을 설정하고, **Desktop app** 유형의 OAuth 클라이언트를 만든 뒤 ID와 비밀을 같은 곳에 복사하세요. 프로젝트가 테스트 상태인 동안에는 Google이 7일마다 다시 로그인하도록 요구합니다.

## 기본 설정

| 설정 | 기본값 |
| --- | --- |
| 언어 | 시스템과 동일 |
| 새 메일 알림 | 켜짐 |
| 백그라운드에서 연결 유지(Android) | 꺼짐 |
| 인터넷 이미지 항상 표시 | 꺼짐 |
| 업데이트 자동 설치 | 켜짐 |
| 컴퓨터 시작 시 실행 | 꺼짐 |
| 하드웨어 가속 | 꺼짐 |
| 서명 | 없음 |
| 테마 | 시스템과 동일 |
| 글꼴 | 테마 글꼴 |
| 글자 크기 | 14 px |
| 화면 크기 | 100% |
| 항목 크기 | 보통 |
| 배경 이미지 | 없음 |
| 정렬 | 최신순 |
| 메일을 대화로 묶기 | 켜짐 |
| 본문 시작 부분 표시 | 켜짐 |
| 보낸 사람의 첫 글자 표시 | 꺼짐 |
| 목록 옆에 메일 열기 | 꺼짐 |

설정은 `eskop.ini`에, 메일은 `eskop.db`에 저장됩니다. 위치는 Windows에서는 프로그램 옆, Linux에서는 `~/.local/share/eskop`, Mac에서는 `~/Library/Application Support/Eskop`입니다. Eskop은 새 버전을 스스로 확인합니다. Windows에서는 자동으로 설치되어 다음에 Eskop을 열 때부터 적용되고, 다른 시스템에서는 알림을 받은 뒤 새 패키지를 직접 설치하면 됩니다. Windows에서 Eskop을 제거하려면 **컴퓨터 시작 시 실행**을 끄고 폴더를 삭제하세요. 메일은 서버에 그대로 남습니다.

## 벤치마크

| 상태 | CPU (코어 1개) | CPU (PC 전체) | 전용 메모리 | Eskop만 |
| --- | ---: | ---: | ---: | ---: |
| 창이 열려 있음 | 0.19% | 0.05% | 107.4 MB | 4.5 MB |
| 트레이 | 0.00% | 0.00% | 4.3 MB | 4.3 MB |

버전 0.1.0을 Intel Core i5-2400, Windows 10에서 계정 하나와 메일 237통으로 상태마다 12초 동안 측정했습니다. 창이 열려 있을 때 메모리의 대부분은 Windows의 브라우저 엔진인 WebView2가 사용합니다. 기본적으로 꺼져 있는 하드웨어 가속을 켜면 이 PC에서는 약 80MB를 더 사용합니다. 결과는 PC와 메일에 따라 다릅니다. 직접 측정하려면 PowerShell 7을 사용하세요.

```powershell
.\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
```

## 소스에서 빌드

[Rust](https://rustup.rs) 1.95 이상과 Visual Studio C++ 빌드 도구가 필요합니다.

```powershell
git clone https://github.com/adrielfig/Eskop.git
cd Eskop
cargo test
cargo build --release
```

다른 프로세서용으로는 대상을 한 번 추가한 뒤 빌드하세요.

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

Linux에서는 `libwebkit2gtk-4.1-dev`(또는 사용하는 시스템의 해당 패키지)를 설치하고 같은 명령을 사용하세요. [`packaging`](../packaging)의 스크립트로 Linux, Android, Mac 패키지를 만들며, 각각 필요한 것은 [`build.yml`](../.github/workflows/build.yml)에 있습니다.

프로그램은 `target\release\eskop.exe`에 만들어집니다. 언어를 추가하려면 [`src/i18n.rs`](../src/i18n.rs)를 편집하세요. 빠진 부분은 컴파일러가 알려 줍니다. Google과 Microsoft의 코드를 포함하려면 빌드하기 전에 `ESKOP_GOOGLE_CLIENT_ID`, `ESKOP_GOOGLE_CLIENT_SECRET`, `ESKOP_MICROSOFT_CLIENT_ID`를 설정하세요.

## 라이선스

[MIT](../LICENSE): 저작권 고지를 유지하면 자유롭게 사용, 수정, 공유, 판매할 수 있습니다.
