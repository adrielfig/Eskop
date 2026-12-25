<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

모든 이메일을 가벼운 앱 하나로: Gmail, Outlook, Hotmail, 그리고 내 도메인.

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b>

<img src="../assets/preview/ko.png" width="820" alt="두 계정의 받은편지함이 보이는 Eskop 창">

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
- **개인 정보 보호.** 인터넷 이미지는 요청할 때까지 숨겨지므로 보낸 사람은 무엇을 열었는지 알 수 없습니다. 메일은 스크립트를 실행할 수 없고, 비밀번호는 Windows가 암호화하며, 메일은 다른 서버를 거치지 않습니다.
- **키보드 단축키.** Gmail과 같은 키입니다. C로 쓰기, R로 답장, E로 보관, J와 K로 이동, /로 검색.
- **가벼움.** 작은 프로그램 하나뿐이며 설치가 필요 없습니다. 트레이에서는 창을 정리하고 메일을 받는 데 필요한 것만 남깁니다.
- **8개 언어.** 영어, 독일어, 스페인어, 프랑스어, 포르투갈어, 중국어, 일본어, 한국어. Windows 언어를 따르거나 직접 고를 수 있습니다.

## 시작하기

1. [최신 릴리스](https://github.com/adrielfig/Eskop/releases/latest)에서 프로그램을 내려받아 별도의 폴더에 넣으세요. 대부분의 PC는 `Eskop-x64.exe`, 32비트 Windows는 `Eskop-x86.exe`, ARM 프로세서 PC는 `Eskop-arm64.exe`입니다.
2. 실행한 뒤 **계정 추가**를 클릭하고 주소를 입력하세요.
3. 비밀번호를 입력하세요. Gmail, Outlook, Hotmail에는 별도의 규칙이 있으니 아래를 참고하세요.

x64, x86, ARM64 Windows용이며 64비트 Windows 10에서 테스트했습니다. 창은 Windows 11과 업데이트된 Windows 10에 포함된 WebView2를 사용합니다. 서명되지 않은 프로그램이라 처음 실행할 때 Windows 경고가 나타날 수 있습니다.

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
| 언어 | Windows와 동일 |
| 새 메일 알림 | 켜짐 |
| 인터넷 이미지 항상 표시 | 꺼짐 |
| Windows 시작 시 실행 | 꺼짐 |
| 하드웨어 가속 | 꺼짐 |
| 서명 | 없음 |
| 테마 | Windows와 동일 |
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

설정은 프로그램 옆의 `eskop.ini`에, 메일은 `eskop.db`에 저장됩니다. 설정 창에서 현재 버전을 보고 원할 때 새 버전을 확인할 수 있습니다. 업데이트하려면 Eskop을 종료하고 프로그램을 바꿔 주세요. Eskop을 제거하려면 **Windows 시작 시 실행**을 끄고 폴더를 삭제하세요. 메일은 서버에 그대로 남습니다.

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

프로그램은 `target\release\eskop.exe`에 만들어집니다. 언어를 추가하려면 [`src/i18n.rs`](../src/i18n.rs)를 편집하세요. 빠진 부분은 컴파일러가 알려 줍니다. Google과 Microsoft의 코드를 포함하려면 빌드하기 전에 `ESKOP_GOOGLE_CLIENT_ID`, `ESKOP_GOOGLE_CLIENT_SECRET`, `ESKOP_MICROSOFT_CLIENT_ID`를 설정하세요.

## 라이선스

[MIT](../LICENSE): 저작권 고지를 유지하면 자유롭게 사용, 수정, 공유, 판매할 수 있습니다.
