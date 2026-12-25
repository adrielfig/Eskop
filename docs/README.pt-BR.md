<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

Todo o seu e-mail em um aplicativo leve: Gmail, Outlook, Hotmail e o seu próprio domínio.

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português (Brasil)</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/pt-BR.png" width="820" alt="A janela do Eskop com a caixa de entrada de duas contas">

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
- **Privado.** As imagens da internet ficam ocultas até você pedir, para que o remetente não saiba o que você abriu. As mensagens não podem executar scripts, as senhas são criptografadas pelo Windows e o seu e-mail não passa por nenhum outro servidor.
- **Atalhos de teclado.** As mesmas teclas do Gmail: C para escrever, R para responder, E para arquivar, J e K para se mover, / para pesquisar.
- **Leve.** Um único programa pequeno, sem instalador. Na bandeja, ele libera a janela e mantém só o necessário para receber mensagens.
- **8 idiomas.** Inglês, alemão, espanhol, francês, português, chinês, japonês e coreano. Segue o idioma do Windows ou o que você escolher.

## Primeiros passos

1. Baixe o programa da [versão mais recente](https://github.com/adrielfig/Eskop/releases/latest) e coloque-o em uma pasta só dele: `Eskop-x64.exe` para a maioria dos PCs, `Eskop-x86.exe` para o Windows de 32 bits ou `Eskop-arm64.exe` para PCs com processador ARM.
2. Abra-o, clique em **Adicionar conta** e digite o seu endereço.
3. Digite a sua senha. O Gmail, o Outlook e o Hotmail têm regras próprias: veja abaixo.

Feito para Windows em x64, x86 e ARM64, e testado no Windows 10 de 64 bits. A janela usa o WebView2, que vem com o Windows 11 e com o Windows 10 atualizado. O programa não é assinado, então o Windows pode mostrar um aviso na primeira vez.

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
| Idioma | Igual ao Windows |
| Avisar sobre novas mensagens | Ligado |
| Sempre mostrar imagens da internet | Desligado |
| Iniciar com o Windows | Desligado |
| Aceleração de vídeo | Desligado |
| Assinatura | Nenhuma |
| Tema | Igual ao Windows |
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

As configurações ficam em `eskop.ini` e as mensagens em `eskop.db`, ao lado do programa. A janela de configurações mostra a sua versão e busca uma mais nova quando você pede; para atualizar, saia do Eskop e substitua o programa. Para remover o Eskop, desligue **Iniciar com o Windows** e apague a pasta dele. As suas mensagens continuam nos servidores.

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

O programa é criado em `target\release\eskop.exe`. Para adicionar um idioma, edite [`src/i18n.rs`](../src/i18n.rs); o compilador aponta o que faltar. Para incluir os códigos do Google e da Microsoft na sua cópia, defina `ESKOP_GOOGLE_CLIENT_ID`, `ESKOP_GOOGLE_CLIENT_SECRET` e `ESKOP_MICROSOFT_CLIENT_ID` antes de compilar.

## Licença

[MIT](../LICENSE): use, modifique, compartilhe e venda livremente, mantendo o aviso de copyright.
