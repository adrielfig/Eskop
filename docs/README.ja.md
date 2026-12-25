<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

すべてのメールを 1 つの軽いアプリで。Gmail、Outlook、Hotmail、そして独自ドメインに対応。

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/ja.png" width="820" alt="2 つのアカウントの受信トレイを表示した Eskop のウィンドウ">

**[ダウンロード](https://github.com/adrielfig/Eskop/releases/latest)**

</div>

## 特長

- **すべてのアカウントを一緒に。**Gmail、Outlook、Hotmail と、IMAP と SMTP に対応したあらゆるドメインを、1 つの受信トレイでも、アカウントごとでも使えます。アドレスを入力すると、Eskop がサーバーを自動で探します。
- **メールは自動で届きます。**新着メールはすぐに表示され、通知も出ます。ウィンドウを閉じても、Eskop は通知領域で動き続けます。
- **会話をまるごと。**メールは、自分の返信も含めて、やり取りごとにまとめて表示されます。アーカイブ、スター、移動、削除、迷惑メールの報告を、1 通ずつでもまとめてでも行えます。好きな名前と色のラベルも付けられます。ラベルは PC の中だけに保存されます。
- **書くためのすべて。**書式、添付ファイル、下書き、署名、知っている相手の候補表示。返信、全員に返信、転送ができます。
- **思い出したままに検索。**大文字と小文字やアクセント記号を区別せず、PC に保存済みのメールならインターネットがなくても検索できます。相手、件名、フォルダー、日付、添付ファイル、未読、スターで絞り込めます。
- **すべてが手元に。**メールにマウスを合わせるとアーカイブや削除ができ、右クリックでその他の操作ができます。一覧の横で開く、印刷する、ファイルとして保存する、元のメールを見ることもできます。
- **好みに合わせて。**6 つのテーマまたは自分で選ぶ色、PC にある好きなフォント、文字と画面と項目の大きさ、そして好きな不透明度で表示できる背景画像。
- **プライバシーを守ります。**インターネット上の画像は求めるまで表示されないため、何を開いたかが送信者に伝わりません。メールはスクリプトを実行できず、パスワードは Windows が暗号化し、メールがほかのサーバーを経由することもありません。
- **キーボードショートカット。**Gmail と同じキーです。C で作成、R で返信、E でアーカイブ、J と K で移動、/ で検索。
- **軽い。**小さなプログラム 1 つだけで、インストーラーは不要です。通知領域ではウィンドウを片付け、受信に必要なものだけを残します。
- **8 言語。**英語、ドイツ語、スペイン語、フランス語、ポルトガル語、中国語、日本語、韓国語。Windows の言語に従うか、好きな言語を選べます。

## はじめに

1. [最新リリース](https://github.com/adrielfig/Eskop/releases/latest)からプログラムをダウンロードし、専用のフォルダーに置きます。ほとんどの PC は `Eskop-x64.exe`、32 ビット版 Windows は `Eskop-x86.exe`、ARM プロセッサの PC は `Eskop-arm64.exe` です。
2. 開いて**アカウントを追加**をクリックし、アドレスを入力します。
3. パスワードを入力します。Gmail、Outlook、Hotmail には独自の決まりがあります。下記をご覧ください。

x64、x86、ARM64 の Windows 用で、64 ビット版 Windows 10 で動作を確認しています。ウィンドウには、Windows 11 と更新済みの Windows 10 に含まれる WebView2 を使います。署名のないプログラムのため、初回に Windows の警告が出ることがあります。

## Google と Microsoft のアカウント

**Gmail** はアプリ パスワードで使えます。Google アカウントで 2 段階認証を有効にし、[myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords) でパスワードを作成して、Eskop で使ってください。

**Outlook、Hotmail、Live** は、メールアプリからのパスワードを受け付けなくなりました。Microsoft のページでログインしますが、そのページはアプリごとにコードを求めます。コードは無料で、取得は一度だけです。

1. [entra.microsoft.com](https://entra.microsoft.com) を開き、**App registrations → New registration** に進みます。Microsoft はディレクトリを必要とします。ない場合は、無料の Azure アカウントで作成されます。
2. 任意の組織ディレクトリのアカウント**と個人用 Microsoft アカウント**を選びます。リダイレクト URI には **Public client/native** を選び、`http://localhost` と入力します。
3. **Application (client) ID** を Eskop の**設定 → Google と Microsoft でのログイン**にコピーし、アカウントを追加します。

アプリ パスワードを使わない **Google でのログイン**は任意です。[console.cloud.google.com](https://console.cloud.google.com) でプロジェクトを作成し、自分をテストユーザーとして同意画面を設定し、種類が **Desktop app** の OAuth クライアントを作成して、ID とシークレットを同じ場所にコピーします。プロジェクトがテスト中の間は、7 日ごとに Google への再ログインが必要です。

## 初期設定

| 設定 | 初期値 |
| --- | --- |
| 言語 | Windows と同じ |
| 新着メールを通知する | オン |
| インターネット上の画像を常に表示する | オフ |
| Windows と同時に起動する | オフ |
| ハードウェアアクセラレーション | オフ |
| 署名 | なし |
| テーマ | Windows と同じ |
| フォント | テーマのフォント |
| 文字の大きさ | 14 px |
| 画面の大きさ | 100% |
| 項目の大きさ | 標準 |
| 背景画像 | なし |
| 並べ替え | 新しい順 |
| メールを会話ごとにまとめる | オン |
| 本文の始まりを表示する | オン |
| 相手の頭文字を表示する | オフ |
| 一覧の横でメールを開く | オフ |

設定は `eskop.ini`、メールは `eskop.db` に、プログラムと同じ場所に保存されます。設定画面には現在のバージョンが表示され、必要なときに新しいバージョンを確認できます。更新するには、Eskop を終了してプログラムを置き換えてください。Eskop を削除するには、**Windows と同時に起動する**をオフにして、フォルダーを削除してください。メールはサーバーに残ります。

## ベンチマーク

| 状態 | CPU（1 コア） | CPU（PC 全体） | プライベートメモリ | Eskop のみ |
| --- | ---: | ---: | ---: | ---: |
| ウィンドウ表示中 | 0.19% | 0.05% | 107.4 MB | 4.5 MB |
| 通知領域 | 0.00% | 0.00% | 4.3 MB | 4.3 MB |

バージョン 0.1.0 を Intel Core i5-2400、Windows 10 の環境で、アカウント 1 つ、メール 237 通の状態で、それぞれ 12 秒間測定しました。ウィンドウの表示中は、メモリの大部分を Windows のブラウザーエンジンである WebView2 が使います。初期設定ではオフのハードウェアアクセラレーションを使うと、この PC では約 80 MB 増えます。結果は PC やメールによって変わります。自分の PC で測るには PowerShell 7 を使います。

```powershell
.\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
```

## ソースからビルド

[Rust](https://rustup.rs) 1.95 以降と、Visual Studio の C++ ビルドツールが必要です。

```powershell
git clone https://github.com/adrielfig/Eskop.git
cd Eskop
cargo test
cargo build --release
```

ほかのプロセッサ向けには、ターゲットを一度追加してからビルドします。

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

プログラムは `target\release\eskop.exe` に作成されます。言語を追加するには [`src/i18n.rs`](../src/i18n.rs) を編集してください。足りない部分はコンパイラーが教えてくれます。Google と Microsoft のコードを含めてビルドするには、先に `ESKOP_GOOGLE_CLIENT_ID`、`ESKOP_GOOGLE_CLIENT_SECRET`、`ESKOP_MICROSOFT_CLIENT_ID` を設定してください。

## ライセンス

[MIT](../LICENSE): 著作権表示を残せば、自由に使用、変更、共有、販売できます。
