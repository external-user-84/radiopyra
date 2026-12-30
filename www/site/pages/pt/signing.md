# Política de assinatura de código

Os ficheiros ainda não estão assinados: esta política aplica-se assim que a SignPath Foundation aceitar o projeto.

Assinatura de código gratuita fornecida por [SignPath.io](https://about.signpath.io/), com certificado da [SignPath Foundation](https://signpath.org/).

## O que é assinado

* O programa para Windows `radiopyra.exe` e o instalador para Windows `RadioPyra-<versão>-setup.exe`, publicados na página de versões do projeto.
* Só são enviados para assinatura os ficheiros criados pelo fluxo de trabalho do GitHub Actions do projeto (`.github/workflows/release.yml`) a partir do código-fonte público deste repositório. O FFmpeg é compilado a partir do código-fonte no mesmo fluxo de trabalho e faz parte de `radiopyra.exe`. O desinstalador contido no instalador também é assinado.

## Equipa e funções

* Autores e revisores do código: [Jakub Górny e colaboradores](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Responsáveis pela aprovação (aprovam cada pedido de assinatura no SignPath): Jakub Górny ([external-user-84](https://github.com/external-user-84)).

Todos os membros da equipa usam autenticação multifator no GitHub e no SignPath.

## Política de privacidade

Este programa não transferirá quaisquer informações para outros sistemas ligados em rede, a não ser que tal seja pedido expressamente pelo utilizador ou pela pessoa que o instala ou utiliza. Em concreto, o RadioPyra:

* liga-se à estação de rádio que o utilizador escolhe ouvir;
* transfere a base de dados de estações e verifica se há atualizações do programa em `radiopyra.com`, ou no GitHub quando aquele não responde (cada uma destas funções pode ser desativada nas opções); uma atualização do programa só é transferida do GitHub Releases e instalada depois de o utilizador clicar em “Atualizar agora”;
* procura a capa da música que está a tocar no MusicBrainz e no Cover Art Archive (enviando o título da música que a estação transmite), para a mostrar no programa e no painel multimédia do sistema; pode ser desativado nas opções;
* transfere o logótipo de uma estação a partir do endereço indicado na base de dados quando o utilizador abre os detalhes dessa estação (a mesma opção das capas);
* não envia telemetria, estatísticas, identificadores de instalação nem dados sobre o que se ouve, e não comunica nada ao Radio-Browser.

O User-Agent enviado com cada pedido contém apenas o nome do programa, a versão e o endereço do projeto.
