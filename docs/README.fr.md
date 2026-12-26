<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

Tous vos e-mails dans une application légère : Gmail, Outlook, Hotmail et votre propre domaine.

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
![Linux](https://img.shields.io/badge/Linux-x64-3b6ea8)
![Android](https://img.shields.io/badge/Android-11%2B-3b6ea8)
![Mac](https://img.shields.io/badge/Mac-non%20test%C3%A9-8a8a8a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/fr.png" width="820" alt="La fenêtre d'Eskop avec la boîte de réception de deux comptes">

<img src="../assets/preview/android-fr.png" width="820" alt="Eskop sur un téléphone Android : la boîte de réception, un message et une réponse">

**[Télécharger](https://github.com/adrielfig/Eskop/releases/latest)**

</div>

## Fonctionnalités

- **Tous vos comptes ensemble.** Gmail, Outlook, Hotmail et tout domaine avec IMAP et SMTP, dans une seule boîte ou un par un. Saisissez votre adresse et Eskop cherche les serveurs tout seul.
- **Les messages arrivent tout seuls.** Les nouveaux messages apparaissent en quelques instants, avec une notification. Quand vous fermez la fenêtre, Eskop continue dans la zone de notification.
- **Des conversations entières.** Chaque message est affiché avec ses réponses, y compris les vôtres. Archivez, suivez, déplacez, supprimez ou signalez comme spam, un par un ou plusieurs à la fois. Donnez-leur des libellés avec vos propres noms et couleurs, qui restent sur votre PC.
- **Tout pour écrire.** Mise en forme, pièces jointes, brouillons, signature et suggestions de personnes que vous connaissez. Répondez, répondez à tous ou transférez.
- **Cherchez comme vous vous en souvenez.** La recherche trouve les mots en majuscules ou en minuscules, avec ou sans accents, même sans Internet, dans les messages déjà présents sur votre PC. Des filtres l'affinent par personne, objet, dossier, date, pièces jointes, non lus et suivis.
- **Tout sous la main.** Pointez un message pour l'archiver ou le supprimer, ou faites un clic droit pour le reste. Ouvrez les messages à côté de la liste, imprimez-les, enregistrez-les comme fichiers ou voyez l'original.
- **À votre goût.** Six thèmes ou vos propres couleurs, toute police de votre PC, la taille du texte, de la fenêtre et des éléments, et une image derrière le tout avec l'opacité que vous voulez.
- **Privé.** Les images venant d'Internet restent masquées jusqu'à votre demande, pour que l'expéditeur ne sache pas ce que vous avez ouvert. Les messages ne peuvent pas exécuter de scripts, le système chiffre les mots de passe et votre courrier ne passe par aucun autre serveur.
- **Raccourcis clavier.** Les mêmes touches que Gmail : C pour écrire, R pour répondre, E pour archiver, J et K pour se déplacer, / pour chercher.
- **Léger.** Un seul petit programme, sans installateur. Dans la zone de notification, il libère la fenêtre et ne garde que le nécessaire pour recevoir les messages.
- **8 langues.** Anglais, allemand, espagnol, français, portugais, chinois, japonais et coréen. Eskop suit la langue du système ou celle que vous choisissez.

## Pour commencer

1. Téléchargez le fichier de votre système depuis la [dernière version](https://github.com/adrielfig/Eskop/releases/latest) et installez-le. Sous Windows, il n'y a rien à installer : placez le programme dans son propre dossier.

   | Système | Fichier |
   | --- | --- |
   | Windows | `Eskop-x64.exe`, `Eskop-x86.exe` pour Windows 32 bits ou `Eskop-arm64.exe` pour les processeurs ARM |
   | Ubuntu, Debian, Linux Mint | `Eskop-x64.deb`: `sudo apt install ./Eskop-x64.deb` |
   | Fedora | `Eskop-x64.rpm`: `sudo dnf install ./Eskop-x64.rpm` |
   | Arch Linux | `Eskop-x64.pkg.tar.zst`: `sudo pacman -U Eskop-x64.pkg.tar.zst` |
   | Android | `Eskop-android.apk` |
   | Mac (non testé) | `Eskop-mac-arm64.dmg`, ou `Eskop-mac-x64.dmg` pour les processeurs Intel |

2. Ouvrez-le, cliquez sur **Ajouter un compte** et saisissez votre adresse.
3. Saisissez votre mot de passe. Gmail, Outlook et Hotmail ont leurs propres règles : voir ci-dessous.

- **Windows :** testé sous Windows 10 64 bits. La fenêtre utilise WebView2, fourni avec Windows 11 et avec Windows 10 à jour. Le programme n'est pas signé : Windows peut afficher un avertissement la première fois.
- **Linux :** pour les PC 64 bits, testé dans des conteneurs Ubuntu 22.04, Debian 13, Linux Mint 22, Fedora 45 et Arch Linux. GNOME n'affiche l'icône de la zone de notification qu'avec une extension ; sans elle, ouvrez Eskop à nouveau pour voir la fenêtre.
- **Android :** 11 ou plus récent, testé dans un émulateur avec Android 17. Le téléphone vous demande d'autoriser l'installation d'applications hors de la boutique. Quand Eskop n'est pas à l'écran, il cherche les messages toutes les 15 minutes environ. Pour les recevoir aussitôt, activez **Rester connecté en arrière-plan** dans les paramètres.
- **Mac :** conçu pour macOS 11 ou plus récent, mais **non testé** : il n'a jamais été ouvert sur un Mac. Si vous l'essayez, [racontez comment ça s'est passé](https://github.com/adrielfig/Eskop/issues). L'application n'est pas signée par Apple : la première fois, autorisez-la dans **Réglages Système → Confidentialité et sécurité**.

## Comptes Google et Microsoft

**Gmail** fonctionne avec un mot de passe d'application. Activez la validation en deux étapes dans votre compte Google, créez le mot de passe sur [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords) et utilisez-le dans Eskop.

**Outlook, Hotmail et Live** n'acceptent plus les mots de passe des applications de messagerie : vous vous connectez sur la page de Microsoft, qui demande un code à chaque application. Le code est gratuit et il suffit de l'obtenir une fois :

1. Ouvrez [entra.microsoft.com](https://entra.microsoft.com) et allez dans **App registrations → New registration**. Microsoft demande un annuaire ; si vous n'en avez pas, un compte Azure gratuit le crée.
2. Choisissez les comptes dans un annuaire d'organisation quelconque **et les comptes Microsoft personnels**. Comme URI de redirection, choisissez **Public client/native** et saisissez `http://localhost`.
3. Copiez l'**Application (client) ID** dans **Paramètres → Connexion avec Google et Microsoft** d'Eskop, puis ajoutez votre compte.

La **connexion avec Google**, sans mot de passe d'application, est facultative. Sur [console.cloud.google.com](https://console.cloud.google.com), créez un projet, configurez l'écran de consentement avec vous-même comme utilisateur test, créez un client OAuth de type **Desktop app** et copiez son ID et son secret au même endroit. Tant que le projet est en test, Google demande une nouvelle connexion tous les 7 jours.

## Réglages par défaut

| Réglage | Valeur |
| --- | --- |
| Langue | Comme le système |
| Signaler les nouveaux messages | Activé |
| Rester connecté en arrière-plan (Android) | Désactivé |
| Toujours afficher les images venant d'Internet | Désactivé |
| Installer les mises à jour automatiquement | Activé |
| Démarrer avec l'ordinateur | Désactivé |
| Accélération matérielle | Désactivé |
| Signature | Aucune |
| Thème | Comme le système |
| Police | Celle du thème |
| Taille du texte | 14 px |
| Taille de l'interface | 100% |
| Taille des éléments | Normale |
| Image de fond | Aucune |
| Ordre | Plus récents d'abord |
| Regrouper les messages en conversations | Activé |
| Afficher le début du texte | Activé |
| Afficher l'initiale de chaque personne | Désactivé |
| Ouvrir les messages à côté de la liste | Désactivé |

Les réglages sont conservés dans `eskop.ini` et les messages dans `eskop.db` : à côté du programme sous Windows, dans `~/.local/share/eskop` sous Linux et dans `~/Library/Application Support/Eskop` sur Mac. Eskop cherche lui-même les nouvelles versions. Sous Windows, il les installe et la nouvelle est utilisée à la prochaine ouverture d'Eskop ; sur les autres systèmes, il vous prévient et vous installez le nouveau paquet. Pour supprimer Eskop de Windows, désactivez **Démarrer avec l'ordinateur** et effacez son dossier. Vos messages restent sur les serveurs.

## Performances

| État | CPU (un cœur) | CPU (PC entier) | Mémoire privée | Eskop seul |
| --- | ---: | ---: | ---: | ---: |
| Fenêtre ouverte | 0,19% | 0,05% | 107,4 MB | 4,5 MB |
| Dans la zone de notification | 0,00% | 0,00% | 4,3 MB | 4,3 MB |

Version 0.1.0, mesurée pendant 12 secondes dans chaque état sur un Intel Core i5-2400 sous Windows 10, avec un compte et 237 messages. Quand la fenêtre est ouverte, l'essentiel de la mémoire appartient à WebView2, le moteur de navigateur de Windows. L'accélération matérielle, désactivée par défaut, ajoute environ 80 MB sur ce PC. Les résultats varient selon le PC et les messages. Pour mesurer chez vous, utilisez PowerShell 7 :

```powershell
.\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
```

## Compiler depuis les sources

Il faut [Rust](https://rustup.rs) 1.95 ou plus récent et les outils de compilation C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Eskop.git
cd Eskop
cargo test
cargo build --release
```

Pour les autres processeurs, ajoutez la cible une fois et compilez pour elle :

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

Sous Linux, installez `libwebkit2gtk-4.1-dev` (ou le paquet équivalent de votre système) et utilisez les mêmes commandes. Les scripts de [`packaging`](../packaging) créent les paquets pour Linux, Android et Mac, et [`build.yml`](../.github/workflows/build.yml) montre ce dont chacun a besoin.

Le programme est créé dans `target\release\eskop.exe`. Pour ajouter une langue, modifiez [`src/i18n.rs`](../src/i18n.rs) ; le compilateur signale ce qui manque. Pour inclure les codes de Google et Microsoft dans votre copie, définissez `ESKOP_GOOGLE_CLIENT_ID`, `ESKOP_GOOGLE_CLIENT_SECRET` et `ESKOP_MICROSOFT_CLIENT_ID` avant de compiler.

## Licence

[MIT](../LICENSE) : utilisez, modifiez, partagez et vendez-le librement, en conservant la mention de copyright.
