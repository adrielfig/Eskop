<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

Todo o seu e-mail em um aplicativo leve: Gmail, Outlook, Hotmail e o seu próprio domínio.

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
![Linux](https://img.shields.io/badge/Linux-x64-3b6ea8)
![Android](https://img.shields.io/badge/Android-11%2B-3b6ea8)
![Mac](https://img.shields.io/badge/Mac-n%C3%A3o%20testado-8a8a8a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português (Brasil)</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/pt-BR.png" width="820" alt="A janela do Eskop com a caixa de entrada de duas contas">

<img src="../assets/preview/android-pt-BR.png" width="820" alt="O Eskop em um celular Android: a caixa de entrada, uma mensagem e uma resposta">

**[Baixar](https://github.com/adrielfig/Eskop/releases/latest)**

</div>

## Recursos

- **Todas as contas juntas.** Gmail, Outlook, Hotmail e qualquer domínio com IMAP e SMTP, em uma só caixa de entrada ou uma por uma. Digite o seu endereço e o Eskop procura os servidores sozinho.
- **As mensagens chegam sozinhas.** As novas mensagens aparecem em instantes, com um aviso. Ao fechar a janela, o Eskop continua na bandeja do sistema.
- **Conversas inteiras.** Cada mensagem aparece junto com as respostas, inclusive as suas. Arquive, marque com estrela, mova, exclua ou denuncie spam, uma por uma ou várias de uma vez. Dê a elas marcadores com os seus próprios nomes e cores, que ficam no seu PC.
- **Tudo para escrever.** Formatação, anexos, rascunhos, assinatura e sugestões de pessoas que você conhece. Responda, responda a todos ou encaminhe.
- **Pesquise do jeito que você lembra.** Encontra palavras em maiúsculas ou minúsculas, com ou sem acento, também sem internet, nas mensagens que já estão no seu PC. Os filtros refinam por pessoa, assunto, pasta, data, anexos, não lidas e com estrela.
- **Tudo à mão.** Aponte para uma mensagem para arquivar ou excluir, ou clique nela com o botão direito para o resto. Abra as mensagens ao lado da lista, imprima, salve como arquivo ou veja o original.
- **Do seu jeito.** Seis temas ou as suas próprias cores, qualquer fonte do seu PC, o tamanho do texto, da janela e dos itens, e uma imagem atrás de tudo com a opacidade que você quiser.
- **Privado.** As imagens da internet ficam ocultas até você pedir, para que o remetente não saiba o que você abriu. As mensagens não podem executar scripts, as senhas são criptografadas pelo sistema e o seu e-mail não passa por nenhum outro servidor.
- **Atalhos de teclado.** As mesmas teclas do Gmail: C para escrever, R para responder, E para arquivar, J e K para se mover, / para pesquisar.
- **Leve.** Um único programa pequeno, sem instalador. Na bandeja, ele libera a janela e mantém só o necessário para receber mensagens.
- **8 idiomas.** Inglês, alemão, espanhol, francês, português, chinês, japonês e coreano. Segue o idioma do sistema ou o que você escolher.

## Primeiros passos

1. Baixe o arquivo do seu sistema na [versão mais recente](https://github.com/adrielfig/Eskop/releases/latest) e instale-o. No Windows não há o que instalar: coloque o programa em uma pasta só dele.

   | Sistema | Arquivo |
   | --- | --- |
   | Windows | `Eskop-x64.exe`, `Eskop-x86.exe` para o Windows de 32 bits ou `Eskop-arm64.exe` para processadores ARM |
   | Ubuntu, Debian, Linux Mint | `Eskop-x64.deb`: `sudo apt install ./Eskop-x64.deb` |
   | Fedora | `Eskop-x64.rpm`: `sudo dnf install ./Eskop-x64.rpm` |
   | Arch Linux | `Eskop-x64.pkg.tar.zst`: `sudo pacman -U Eskop-x64.pkg.tar.zst` |
   | Android | `Eskop-android.apk` |
   | Mac (não testado) | `Eskop-mac-arm64.dmg`, ou `Eskop-mac-x64.dmg` para processadores Intel |

2. Abra-o, clique em **Adicionar conta** e digite o seu endereço.
3. Digite a sua senha. O Gmail, o Outlook e o Hotmail têm regras próprias: veja abaixo.

- **Windows:** testado no Windows 10 de 64 bits. A janela usa o WebView2, que vem com o Windows 11 e com o Windows 10 atualizado. O programa não é assinado, então o Windows pode mostrar um aviso na primeira vez.
- **Linux:** para PCs de 64 bits, testado em contêineres do Ubuntu 22.04, Debian 13, Linux Mint 22, Fedora 45 e Arch Linux. O GNOME só mostra o ícone da bandeja com uma extensão; sem ela, abra o Eskop de novo para ver a janela.
- **Android:** 11 ou mais novo, testado em um emulador com o Android 17. O celular pede para você permitir a instalação de aplicativos de fora da loja. Fora da tela, o Eskop procura mensagens a cada 15 minutos, mais ou menos. Para receber na hora, ligue **Manter conectado em segundo plano** nas configurações.
- **Mac:** feito para o macOS 11 ou mais novo, mas **não testado**: nunca foi aberto em um Mac. Se você experimentar, [conte como foi](https://github.com/adrielfig/Eskop/issues). O aplicativo não é assinado pela Apple: na primeira vez, permita-o em **Ajustes do Sistema → Privacidade e Segurança**.

## Contas do Google e da Microsoft

O **Gmail** funciona com uma senha de app. Ative a verificação em duas etapas na sua conta do Google, crie a senha em [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords) e use-a no Eskop.

O **Outlook, o Hotmail e o Live** não aceitam mais senhas em aplicativos de e-mail: você entra na página da Microsoft, que pede um código a cada aplicativo. O código é gratuito e só precisa ser obtido uma vez:

1. Abra [entra.microsoft.com](https://entra.microsoft.com) e vá em **App registrations → New registration**. A Microsoft pede um diretório; se você não tiver um, uma conta gratuita do Azure o cria.
2. Escolha contas em qualquer diretório organizacional **e contas pessoais da Microsoft**. Como URI de redirecionamento, escolha **Public client/native** e digite `http://localhost`.
3. Copie o **Application (client) ID** para **Configurações → Login com Google e Microsoft** no Eskop e adicione a sua conta.

O **login com o Google**, sem senha de app, é opcional. Em [console.cloud.google.com](https://console.cloud.google.com), crie um projeto, configure a tela de consentimento com você como usuário de teste, crie um cliente OAuth do tipo **Desktop app** e copie o ID e a chave secreta para o mesmo lugar. Enquanto o projeto está em teste, o Google pede um novo login a cada 7 dias.

## Configurações padrão

| Opção | Padrão |
| --- | --- |
| Idioma | Igual ao sistema |
| Avisar sobre novas mensagens | Ligado |
| Manter conectado em segundo plano (Android) | Desligado |
| Sempre mostrar imagens da internet | Desligado |
| Instalar atualizações automaticamente | Ligado |
| Iniciar com o computador | Desligado |
| Aceleração de vídeo | Desligado |
| Assinatura | Nenhuma |
| Tema | Igual ao sistema |
| Fonte | A do tema |
| Tamanho do texto | 14 px |
| Tamanho da interface | 100% |
| Tamanho dos itens | Normal |
| Imagem de fundo | Nenhuma |
| Ordem | Mais recentes primeiro |
| Agrupar as mensagens em conversas | Ligado |
| Mostrar o começo do texto | Ligado |
| Mostrar a inicial de cada pessoa | Desligado |
| Abrir as mensagens ao lado da lista | Desligado |

As configurações ficam em `eskop.ini` e as mensagens em `eskop.db`: ao lado do programa no Windows, em `~/.local/share/eskop` no Linux e em `~/Library/Application Support/Eskop` no Mac. O Eskop procura novas versões sozinho. No Windows ele as instala, e a nova começa a valer na próxima vez que você abrir o Eskop; nos outros sistemas ele avisa, e você instala o novo pacote. Para remover o Eskop do Windows, desligue **Iniciar com o computador** e apague a pasta dele. As suas mensagens continuam nos servidores.

## Desempenho

| Estado | CPU (um núcleo) | CPU (PC inteiro) | Memória privada | Só o Eskop |
| --- | ---: | ---: | ---: | ---: |
| Janela aberta | 0,19% | 0,05% | 107,4 MB | 4,5 MB |
| Na bandeja | 0,00% | 0,00% | 4,3 MB | 4,3 MB |

Versão 0.1.0, medida por 12 segundos em cada estado em um Intel Core i5-2400 com Windows 10, com uma conta e 237 mensagens. Com a janela aberta, a maior parte da memória é do WebView2, o motor de navegador do Windows. A aceleração de vídeo, desligada por padrão, acrescenta cerca de 80 MB neste PC. Os resultados variam com o PC e as mensagens. Para medir no seu, use o PowerShell 7:

```powershell
.\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
```

## Compilar o código

Você precisa do [Rust](https://rustup.rs) 1.95 ou mais novo e das ferramentas de compilação C++ do Visual Studio.

```powershell
git clone https://github.com/adrielfig/Eskop.git
cd Eskop
cargo test
cargo build --release
```

Para os outros processadores, adicione o alvo uma vez e compile para ele:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

No Linux, instale o `libwebkit2gtk-4.1-dev` (ou o pacote equivalente do seu sistema) e use os mesmos comandos. Os scripts em [`packaging`](../packaging) fazem os pacotes para Linux, Android e Mac, e o [`build.yml`](../.github/workflows/build.yml) mostra o que cada um precisa.

O programa é criado em `target\release\eskop.exe`. Para adicionar um idioma, edite [`src/i18n.rs`](../src/i18n.rs); o compilador aponta o que faltar. Para incluir os códigos do Google e da Microsoft na sua cópia, defina `ESKOP_GOOGLE_CLIENT_ID`, `ESKOP_GOOGLE_CLIENT_SECRET` e `ESKOP_MICROSOFT_CLIENT_ID` antes de compilar.

## Licença

[MIT](../LICENSE): use, modifique, compartilhe e venda livremente, mantendo o aviso de copyright.
