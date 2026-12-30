# RadioPyra – guia do utilizador

## Instalação

**Windows 10 e 11.** Execute o `RadioPyra-<versão>-setup.exe`. Não são precisas permissões de administrador, a não ser que escolha instalar para todos os utilizadores. Enquanto o programa não tiver a assinatura de um editor, o Windows pode mostrar uma janela azul com o texto “O Windows protegeu o seu PC”: escolha “Mais informações” e depois “Executar mesmo assim”.

Versão portátil: descomprima o `RadioPyra-<versão>-portable-win64.zip` numa pasta qualquer, por exemplo numa pen USB, e abra o `radiopyra.exe`. As definições e os favoritos ficam na pasta `data`, ao lado do programa.

**Linux.** Transfira o ficheiro `.AppImage`, permita nas propriedades do ficheiro que seja executado como programa e faça duplo clique nele. É necessário um sistema com glibc 2.35 ou mais recente, como o Ubuntu 22.04 ou o Linux Mint 21.

**macOS (processadores Apple: M1 e mais recentes).** Abra o ficheiro `.dmg` e arraste o RadioPyra para a pasta Aplicações. No primeiro arranque, o macOS bloqueia o programa, porque não tem uma assinatura reconhecida pela Apple: vá a Definições do Sistema → Privacidade e segurança e clique em “Abrir”.

## Primeiro arranque

A janela “Boas-vindas ao RadioPyra” abre-se no idioma do sistema e pergunta qual é o idioma, a pasta das gravações e o que o programa pode transferir. Se o RadioSure estiver no computador, propõe importar os favoritos, o histórico e as definições. Depois transfere a base de dados de estações, o que demora um momento.

## Pesquisar e ouvir estações

* Comece a escrever na caixa de cima: o nome de uma estação, um género, um país ou uma língua. Os acentos não fazem diferença.
* O funil ao lado da caixa contém os filtros: país, género, idioma, codec, só favoritos, só as minhas estações.
* Faça duplo clique numa estação (ou prima Enter) para a ouvir. Clique no título de uma coluna para ordenar a lista.
* A etiqueta com o codec, por exemplo “MP3, 192 kbps”, permite escolher outro endereço da mesma estação.
* Clique no espectro para ver a capa da música e clique outra vez para voltar.
* A seta no canto superior direito recolhe a janela e deixa só o leitor.
* **Clique com o botão direito** na janela para abrir o menu principal com todas as funções, ou numa estação da lista para abrir o menu dessa estação.

Para ouvir uma estação que não está na base de dados, arraste para a janela um ficheiro `.m3u`, `.pls`, `.asx` ou `.url`, ou copie o endereço e escolha Área de transferência → “Reproduzir o URL da área de transferência”. Com “Adicionar uma estação”, fica guardada de vez.

## Favoritos

O coração em baixo abre os seus favoritos. Aí pode adicionar ou remover a estação que está a tocar, mudar o lugar dela na lista e movê-la para um grupo. Mover uma estação para cima ou para baixo desativa a ordem alfabética; pode voltar a ativá-la em Opções → Avançado, onde também pode exportar e importar a lista.

## Gravação

O círculo vermelho inicia e termina a gravação. Se não mudar nada, o som é guardado tal como a estação o envia, dividido em ficheiros pelo título das músicas e desde o início da música atual. Em Opções → Gravação pode escolher a pasta, ignorar anúncios e repetições ou guardar em MP3.

As estações HLS só podem ser gravadas em MP3. A divisão em músicas funciona quando a estação envia os títulos.

As gravações são para uso pessoal; o que mais pode fazer com elas depende da lei de direitos de autor do seu país.

## Teclado

| Teclas | O que fazem |
|---|---|
| Ctrl+F | ir para a caixa de pesquisa |
| ↑ ↓ PgUp PgDn | percorrer a lista |
| Enter | reproduzir a estação selecionada |
| F (na lista) | adicionar aos favoritos ou remover |
| teclas multimédia | reproduzir/parar, seguinte, anterior |

Em Opções → Atalhos também pode ativar atalhos que funcionam com a janela oculta: Shift+Alt+P (reproduzir/parar), M (silenciar), R (gravar), N e B (seguinte, anterior), H (mostrar/ocultar a janela), Num+ e Num− (volume).

## Idioma

O RadioPyra tem 17 idiomas e, no primeiro arranque, usa o do sistema. Pode mudá-lo quando quiser: clique com o botão direito na janela e escolha Idioma. Os textos que ainda faltam num idioma aparecem em inglês.

### A sua própria tradução

Pode melhorar uma tradução ou adicionar o seu idioma sem esperar por uma nova versão do programa:

* Escolha Idioma → “Pasta de traduções…”. Abre-se uma pasta com o ficheiro `template.po`, que contém todos os textos.
* Copie esse ficheiro e dê à cópia o código do idioma, por exemplo `es.po`, `uk.po` ou `pt_BR.po`.
* Abra a cópia no programa gratuito [Poedit](https://poedit.net), traduza-a e guarde. Cada texto vem acompanhado da versão em inglês. Deixe como está o que aparece entre chavetas, como `{name}`.
* No menu Idioma, escolha a entrada com o nome do ficheiro, por exemplo “Español - es.po”. Se depois fizer mais correções, guarde o ficheiro e volte a escolhê-la.

A marca “(!)” ao lado de um nome significa que o ficheiro tem um erro. Escolha essa entrada para ver o que está mal e em que linha; o idioma do programa não muda. O RadioPyra só lê os textos do ficheiro: nunca executa nada que lá esteja e não aceita endereços que não existam no original.

Teremos todo o gosto em incluir no programa uma tradução terminada: envie o ficheiro [através do GitHub](https://github.com/external-user-84/radiopyra/issues).

## Atualizações

A base de dados de estações atualiza-se sozinha. Quando sai uma nova versão do programa, o RadioPyra avisa. No Windows, se usou o instalador, “Atualizar agora” faz o resto; nos outros casos, a janela leva à página de transferência. Os favoritos e as definições mantêm-se. As duas verificações podem ser desativadas em Opções → Geral.

## Quando algo não funciona

* **Uma estação não toca.** Experimente outro endereço na etiqueta do codec. Algumas estações só emitem no próprio país.
* **Nada toca e não há base de dados de estações.** Verifique a ligação à internet e depois Opções → Rede (proxy).
* **Não se ouve nada, embora o espectro se mexa.** Verifique se o som não está silenciado e qual é o dispositivo em Opções → Áudio.
* **Linux: os menus são cortados pela janela.** Acontece numa sessão Wayland; numa sessão X11, os menus abrem-se fora da janela.

O programa regista os erros no ficheiro `radiopyra.log`, na pasta de dados; Opções → Informações mostra onde está. Nunca envia esse ficheiro a ninguém.

| Sistema | Pasta de dados |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Os favoritos, o histórico e as definições estão no ficheiro `piwnica.pyra`. Para os levar para outro computador, saia do RadioPyra e copie esse ficheiro.

## Privacidade

O RadioPyra não recolhe estatísticas nem revela a ninguém o que o utilizador ouve. Liga-se à estação que está a tocar, a radiopyra.com (base de dados de estações e aviso de novas versões), ao GitHub (o instalador de uma nova versão, quando clica em “Atualizar agora”, e o aviso de que ela existe, quando radiopyra.com não responde) e, se o permitir, ao MusicBrainz e ao Cover Art Archive para as capas e aos sites das próprias estações para os logótipos.
