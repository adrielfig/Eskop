<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

Alle deine E-Mails in einer leichten App: Gmail, Outlook, Hotmail und deine eigene Domain.

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/de.png" width="820" alt="Das Fenster von Eskop mit dem Posteingang von zwei Konten">

**[Herunterladen](https://github.com/adrielfig/Eskop/releases/latest)**

</div>

## Funktionen

- **Alle Konten zusammen.** Gmail, Outlook, Hotmail und jede Domain mit IMAP und SMTP, in einem gemeinsamen Posteingang oder einzeln. Gib deine Adresse ein, und Eskop sucht die Server selbst.
- **Nachrichten kommen von allein.** Neue Nachrichten erscheinen in wenigen Augenblicken, mit einer Benachrichtigung. Schließt du das Fenster, läuft Eskop im Infobereich weiter.
- **Ganze Unterhaltungen.** Jede Nachricht steht zusammen mit ihren Antworten, auch deinen eigenen. Archiviere, markiere, verschiebe, lösche oder melde Spam, einzeln oder mehrere auf einmal. Gib ihnen Labels mit eigenen Namen und Farben, die auf deinem PC bleiben.
- **Alles zum Schreiben.** Formatierung, Anhänge, Entwürfe, eine Signatur und Vorschläge bekannter Personen. Antworte, antworte allen oder leite weiter.
- **Suchen, wie du dich erinnerst.** Findet Wörter unabhängig von Groß- und Kleinschreibung und Akzenten, auch ohne Internet, in den Nachrichten, die schon auf deinem PC sind. Filter grenzen nach Person, Betreff, Ordner, Datum, Anhängen, ungelesen und markiert ein.
- **Alles griffbereit.** Zeige auf eine Nachricht, um sie zu archivieren oder zu löschen, oder klicke sie mit der rechten Maustaste an. Öffne Nachrichten neben der Liste, drucke sie, speichere sie als Datei oder sieh das Original an.
- **Ganz nach dir.** Sechs Designs oder eigene Farben, jede Schriftart deines PCs, die Größe von Text, Fenster und Einträgen und ein Bild hinter allem, mit der Deckkraft, die du willst.
- **Privat.** Bilder aus dem Internet bleiben verborgen, bis du sie anzeigen lässt, damit Absender nicht erfahren, was du geöffnet hast. Nachrichten können keine Skripte ausführen, Passwörter werden von Windows verschlüsselt, und deine E-Mails laufen über keinen anderen Server.
- **Tastenkürzel.** Dieselben Tasten wie in Gmail: C zum Schreiben, R zum Antworten, E zum Archivieren, J und K zum Bewegen, / zum Suchen.
- **Leicht.** Ein einziges kleines Programm, ohne Installation. Im Infobereich gibt es das Fenster frei und behält nur, was zum Empfangen nötig ist.
- **8 Sprachen.** Englisch, Deutsch, Spanisch, Französisch, Portugiesisch, Chinesisch, Japanisch und Koreanisch. Eskop folgt der Sprache von Windows oder der, die du wählst.

## Erste Schritte

1. Lade das Programm aus der [neuesten Version](https://github.com/adrielfig/Eskop/releases/latest) herunter und lege es in einen eigenen Ordner: `Eskop-x64.exe` für die meisten PCs, `Eskop-x86.exe` für 32-Bit-Windows oder `Eskop-arm64.exe` für PCs mit ARM-Prozessor.
2. Öffne sie, klicke auf **Konto hinzufügen** und gib deine Adresse ein.
3. Gib dein Passwort ein. Für Gmail, Outlook und Hotmail gelten eigene Regeln: siehe unten.

Für Windows auf x64, x86 und ARM64, getestet unter Windows 10 mit 64 Bit. Das Fenster nutzt WebView2, das in Windows 11 und in aktuellem Windows 10 enthalten ist. Das Programm ist nicht signiert, daher zeigt Windows beim ersten Start eventuell eine Warnung.

## Konten von Google und Microsoft

**Gmail** funktioniert mit einem App-Passwort. Aktiviere in deinem Google-Konto die Bestätigung in zwei Schritten, erstelle das Passwort unter [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords) und verwende es in Eskop.

**Outlook, Hotmail und Live** akzeptieren von E-Mail-Apps keine Passwörter mehr: Du meldest dich auf der Seite von Microsoft an, die von jeder App einen Code verlangt. Der Code ist kostenlos, und du holst ihn nur einmal:

1. Öffne [entra.microsoft.com](https://entra.microsoft.com) und gehe zu **App registrations → New registration**. Microsoft verlangt ein Verzeichnis; hast du keines, legt ein kostenloses Azure-Konto es an.
2. Wähle Konten in beliebigen Organisationsverzeichnissen **und persönliche Microsoft-Konten**. Wähle als Umleitungs-URI **Public client/native** und gib `http://localhost` ein.
3. Kopiere die **Application (client) ID** in Eskop nach **Einstellungen → Anmeldung mit Google und Microsoft** und füge dein Konto hinzu.

Die **Anmeldung bei Google** ohne App-Passwort ist optional. Erstelle unter [console.cloud.google.com](https://console.cloud.google.com) ein Projekt, richte den Zustimmungsbildschirm mit dir als Testnutzer ein, erstelle einen OAuth-Client vom Typ **Desktop app** und kopiere ID und Secret an dieselbe Stelle. Solange das Projekt im Test ist, verlangt Google alle 7 Tage eine neue Anmeldung.

## Standardeinstellungen

| Einstellung | Standard |
| --- | --- |
| Sprache | Wie Windows |
| Über neue Nachrichten benachrichtigen | An |
| Bilder aus dem Internet immer anzeigen | Aus |
| Mit Windows starten | Aus |
| Hardwarebeschleunigung | Aus |
| Signatur | Keine |
| Design | Wie Windows |
| Schriftart | Vom Design |
| Textgröße | 14 px |
| Größe der Oberfläche | 100% |
| Größe der Einträge | Normal |
| Hintergrundbild | Keines |
| Reihenfolge | Neueste zuerst |
| Nachrichten zu Unterhaltungen bündeln | An |
| Anfang des Textes anzeigen | An |
| Anfangsbuchstaben jeder Person anzeigen | Aus |
| Nachrichten neben der Liste öffnen | Aus |

Die Einstellungen liegen in `eskop.ini` und die Nachrichten in `eskop.db`, neben dem Programm. Die Einstellungen zeigen deine Version und suchen auf Wunsch nach einer neueren; zum Aktualisieren beende Eskop und ersetze das Programm. Um Eskop zu entfernen, schalte **Mit Windows starten** aus und lösche den Ordner. Deine Nachrichten bleiben auf den Servern.

## Benchmarks

| Zustand | CPU (ein Kern) | CPU (ganzer PC) | Privater Speicher | Nur Eskop |
| --- | ---: | ---: | ---: | ---: |
| Fenster offen | 0,19% | 0,05% | 107,4 MB | 4,5 MB |
| Im Infobereich | 0,00% | 0,00% | 4,3 MB | 4,3 MB |

Version 0.1.0, je Zustand 12 Sekunden gemessen auf einem Intel Core i5-2400 mit Windows 10, mit einem Konto und 237 Nachrichten. Bei offenem Fenster gehört der größte Teil des Speichers zu WebView2, der Browser-Engine von Windows. Die Hardwarebeschleunigung, standardmäßig aus, braucht auf diesem PC etwa 80 MB mehr. Die Werte hängen vom PC und von den Nachrichten ab. So misst du selbst mit PowerShell 7:

```powershell
.\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
```

## Aus dem Quellcode erstellen

Du brauchst [Rust](https://rustup.rs) 1.95 oder neuer und die C++-Buildtools von Visual Studio.

```powershell
git clone https://github.com/adrielfig/Eskop.git
cd Eskop
cargo test
cargo build --release
```

Für die anderen Prozessoren füge das Ziel einmal hinzu und kompiliere dafür:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

Das Programm entsteht unter `target\release\eskop.exe`. Für eine neue Sprache bearbeite [`src/i18n.rs`](../src/i18n.rs); der Compiler zeigt, was noch fehlt. Um die Codes von Google und Microsoft in deine Kopie aufzunehmen, setze vor dem Erstellen `ESKOP_GOOGLE_CLIENT_ID`, `ESKOP_GOOGLE_CLIENT_SECRET` und `ESKOP_MICROSOFT_CLIENT_ID`.

## Lizenz

[MIT](../LICENSE): frei nutzen, ändern, weitergeben und verkaufen, solange der Copyright-Hinweis erhalten bleibt.
