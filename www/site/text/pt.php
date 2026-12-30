<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - rádio online leve para Windows, Linux e macOS',
    'description' => 'Um leitor gratuito de rádio online: mais de 60 000 estações, pesquisa instantânea, gravação, sem anúncios nem rastreio. O sucessor do RadioSure.',
    'skip' => 'Saltar para o conteúdo',
    'up' => 'Voltar ao topo',
    'menu' => 'Menu',
    'nav' => ['stacje' => 'Estações', 'funkcje' => 'Funções', 'prywatnosc' => 'Privacidade', 'pytania' => 'Perguntas'],
    'nav_label' => 'Menu principal',
    'guide' => 'Guia',
    'get' => 'Transferir',
    'language' => 'Idioma',
    'hint' => ['text' => 'O RadioPyra também fala português.', 'link' => 'Ir para a página em português'],
    'theme' => 'Tema escuro',
    'motion' => 'Parar as animações',

    'hero' => [
        'head' => ['Rádio de todo o mundo', 'numa janela pequena'],
        'text' => 'Escreva um nome, um género ou uma cidade, faça duplo clique e já está a tocar. Mais de 60 000 estações de rádio online num programa leve e gratuito.',
        'button' => ['windows' => 'Transferir para Windows', 'linux' => 'Transferir para Linux', 'macos' => 'Transferir para macOS', '' => 'Ver as transferências'],
        'source' => 'Código-fonte',
        'note' => 'Versão %s, %s MB. Sem conta, sem anúncios, sem rastreio.',
        'note_plain' => 'Para Windows, Linux e macOS. Sem conta, sem anúncios, sem rastreio.',
        'window' => 'A janela do RadioPyra: uma caixa de pesquisa com “Antena” escrito, a lista das estações encontradas, o espectro do som e os botões de reprodução.',
        'poke' => 'Fazer cócegas à pyra',
        'card' => 'Um leitor de rádio gratuito e de código aberto para Windows, Linux e macOS',
    ],

    'stations' => [
        'head' => 'A sua estação está aqui?',
        'text' => 'Esta é a mesma lista que o programa usa: %s estações de %s países, renovada %s às %s, hora da Polónia.',
        'today' => 'hoje',
        'earlier' => 'a %s',
        'label' => 'Nome, género, cidade ou país',
        'search' => 'Pesquisar',
        'try' => 'Por exemplo:',
        'examples' => ['Lisboa', 'fado', 'samba Brasil', 'SomaFM', 'Islândia'],
        'random' => 'Surpreenda-me',
        'popular' => 'Populares neste momento',
        'found' => 'Encontradas: %s',
        'none' => 'Não há nada assim por aqui. Experimente com menos palavras ou com palavras mais curtas.',
        'offline' => 'A lista de estações está indisponível de momento. Tente de novo daqui a uns minutos.',
        'play' => 'Reproduzir: %s',
        'only_app' => 'toca no programa',
        'rate' => '%s kbps',
        'note' => 'O seu navegador liga-se diretamente à estação. Algumas emitem de uma forma com que só o programa sabe lidar.',
    ],

    'player' => [
        'label' => 'Leitor',
        'stop' => 'Parar',
        'volume' => 'Volume',
        'loading' => 'A ligar',
        'playing' => 'A reproduzir',
        'failed' => 'O navegador não consegue reproduzir esta estação. O programa talvez consiga.',
        'drawing' => 'A escolher uma estação',
    ],

    'features' => [
        'head' => 'Uma janela pequena que faz muita coisa',
        'compact' => ['Recolhe-se numa barra', 'A seta no canto esconde a lista e deixa só o leitor. Pode ficar sempre à vista enquanto faz outra coisa.', 'A janela recolhida, só com o leitor, a gravar uma estação.'],
        'recording' => ['Grava o que está a tocar', 'Tal como a estação o envia, ou em MP3 com os dados da música. Divide a gravação em músicas e começa no início da que está a tocar. Os jingles curtos e as músicas que já tem ficam de fora.', 'Opções de gravação: pasta, nome do ficheiro, divisão em músicas, guardar em MP3.'],
        'equalizer' => ['Um equalizador para os seus altifalantes', 'Cinco controlos deslizantes, predefinições prontas a usar e espaço para as suas. E uma transição suave de uma estação para outra.', 'A janela do equalizador com cinco controlos deslizantes.'],
        'themes' => ['Claro ou escuro', 'O tema pode acompanhar o do sistema. Mova o controlo e compare.', 'Que parte da janela aparece com o tema escuro', 'A mesma janela do RadioPyra com o tema claro e com o escuro.'],
        'more' => 'E ainda há mais',
        'list' => [
            ['Favoritos em grupos', 'Pela ordem que quiser, e podem ser exportados e importados.'],
            ['Histórico de músicas', 'Que música era aquela de ontem à noite? Escreva um pedaço do título.'],
            ['Capas', 'Na janela do programa e no painel multimédia do sistema.'],
            ['Teclas', 'As multimédia, e atalhos que funcionam com a janela oculta.'],
            ['Temporizador para desligar', 'Adormece a ouvir rádio e ela cala-se sozinha.'],
            ['Estações próprias', 'Um endereço da área de transferência, ou um ficheiro M3U, PLS, ASX ou URL arrastado para a janela.'],
            ['Na rede do trabalho', 'O proxy do sistema ou o seu: HTTP e SOCKS5, também com palavra-passe.'],
            ['Numa pen USB', 'A versão portátil leva consigo as suas definições e os favoritos.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Tem saudades do RadioSure?',
        'text' => 'Aqui vai sentir-se em casa. O RadioPyra tem a mesma janela pequena e clássica e, da primeira vez que se abre, traz os seus favoritos, o histórico e as definições. É um projeto independente, escrito de raiz.',
    ],

    'light' => [
        'head' => 'Leve, para uma batata',
        'big' => ['17 MB', 'de memória própria é tudo o que ocupa enquanto toca'],
        'rest' => [
            ['10 MB', 'é o tamanho do instalador para Windows'],
            ['0,2 s', 'passam entre o clique e a janela no ecrã'],
            ['2%', 'de um núcleo do processador bastam-lhe em segundo plano'],
        ],
        'note' => 'Medido no Windows 11. É um programa pequeno escrito em Rust, não uma página web disfarçada de aplicação.',
    ],

    'privacy' => [
        'head' => 'O que ouve fica só consigo',
        'text' => 'Não há conta, nem estatísticas, nem identificadores. Estes são todos os sítios a que o programa se liga:',
        'columns' => ['Onde', 'Para quê', 'Pode ser desativado?'],
        'rows' => [
            ['A estação que está a ouvir', 'Sem ela não haveria rádio.', 'Basta parar'],
            ['radiopyra.com', 'Uma lista de estações fresca e o aviso de que há uma nova versão.', 'Sim'],
            ['GitHub', 'A nova versão, quando clica em “Atualizar agora”.', 'Sim'],
            ['MusicBrainz e Cover Art Archive', 'A capa da música que está a tocar.', 'Sim'],
            ['O site da estação', 'O logótipo, quando abre os detalhes da estação.', 'Sim'],
        ],
        'more' => 'A política de privacidade completa, incluindo a deste site',
    ],

    'story' => [
        'head' => 'Porquê uma batata?',
        'text' => [
            '<i lang="pl">Pyra</i> é o nome que se dá à batata em Poznań, na Polónia, e nos arredores. Simples, caseira e boa com tudo: assim devia ser um leitor de rádio.',
            'O resto veio por si. A lista de estações é a colheita fresca: desenterramo-la todas as noites às 4:17 e guardamo-la num ficheiro chamado <code>fresh.pyra</code>. Os seus favoritos e o histórico repousam na cave, <code>piwnica.pyra</code>, como as batatas no inverno.',
            'Clique nela. Na janela “Acerca de” faz o mesmo, e dança ao ritmo dos graves.',
        ],
    ],

    'download' => [
        'title' => 'Transferir',
        'description' => 'Transfira o RadioPyra para Windows 10 e 11, Linux e macOS. Gratuito e de código aberto, com os ficheiros diretamente do GitHub.',
        'head' => 'Transferir o RadioPyra',
        'text' => 'Versão %s de %s. Os ficheiros estão no GitHub e são criados lá à vista de todos, diretamente a partir do código-fonte.',
        'beta' => 'É uma versão beta: tudo funciona e estamos a recolher comentários antes da 1.0.',
        'soon' => 'Encontra os ficheiros na página de versões do GitHub.',
        'files' => [
            'windows' => ['Windows 10 e 11', 'Instalador. Não precisa de permissões de administrador.'],
            'portable' => ['Windows, sem instalação', 'Descomprima-o, até numa pen USB, e abra o radiopyra.exe.'],
            'linux' => ['Linux de 64 bits', 'AppImage. Nas propriedades do ficheiro, permita que seja executado como programa. Ubuntu 22.04, Mint 21, Debian 12 e mais recentes.'],
            'macos' => ['macOS', 'Processadores Apple, M1 e mais recentes. Arraste o programa para a pasta Aplicações.'],
        ],
        'yours' => 'O seu sistema',
        'verb' => 'Transferir',
        'size' => '%s MB',
        'scan' => '%d de %d antivírus dão o alarme',
        'scan_clean' => 'nenhum dos %2$d antivírus dá o alarme',
        'all' => 'Todas as versões e o que mudou',
        'warn' => [
            'head' => 'O Windows ou o macOS mostra um aviso da primeira vez',
            'text' => [
                'Os ficheiros ainda não têm a assinatura de um editor e, nesse caso, o sistema pede uma confirmação. No Windows, clique em “Mais informações” e depois em “Executar mesmo assim”. Num Mac, abra Definições do Sistema, Privacidade e segurança, e clique em “Abrir”.',
                'Estamos a pedir a assinatura à SignPath Foundation, que assina gratuitamente projetos de código aberto.',
            ],
            'link' => 'Política de assinatura de código',
        ],
        'sums' => ['head' => 'Somas de verificação SHA-256', 'text' => 'Para quem quer confirmar que um ficheiro chegou inteiro e intacto.'],
    ],

    'faq' => [
        'head' => 'Perguntas e respostas',
        'list' => [
            ['Quanto custa?', 'Nada. O RadioPyra é software livre, com a licença GNU GPL 3 ou posterior. Não há anúncios, nem versão paga, nem recolha de dados.'],
            ['De onde vêm as estações? Falta a minha.', 'Do <a href="https://www.radio-browser.info">Radio-Browser.info</a>, um diretório aberto feito por ouvintes. Adicione lá a sua estação e o RadioPyra vai buscá-la na noite seguinte. No programa também pode adicionar qualquer endereço só para si.'],
            ['Estes ficheiros são seguros?', 'Qualquer pessoa pode verificar. O GitHub cria os ficheiros diretamente a partir do código público, e as somas de verificação estão <a href="#pobierz">por baixo da lista de ficheiros</a>. Ainda não têm a assinatura de um editor, por isso alguns antivírus podem avisar. Os ficheiros novos sem assinatura são por vezes assinalados com excesso de zelo: o antivírus avalia-os automaticamente, sem ter identificado nenhum vírus conhecido. Se o instalador lhe levantar dúvidas, use a versão sem instalação. É o mesmo programa.'],
            ['Isto é o RadioSure?', 'Não. O RadioSure já não é desenvolvido, e o RadioPyra é um programa diferente, escrito de raiz. Tem um ar familiar e pode trazer os seus favoritos, o histórico e as definições.'],
            ['O programa fala a minha língua?', 'É bem possível: sabe 17. Da primeira vez que se abre, segue o idioma do sistema, e pode mudá-lo no menu quando quiser. Qualquer pessoa pode adicionar um idioma ou corrigir uma tradução: <a href="{repo}/blob/main/CONTRIBUTING.md#translations">aqui explicamos como</a>.'],
            ['Quantos dados gasta a rádio?', 'Uma estação a 128 kbps consome cerca de 58 MB por hora. A lista de estações tem cerca de 9 MB e é transferida, no máximo, uma vez por dia.'],
            ['Posso gravar rádio?', 'As gravações são para uso pessoal. O que é permitido ao certo depende da lei de direitos de autor do seu país.'],
            ['Vai haver uma versão para telemóvel?', 'Para já, não. O RadioPyra é um programa para computador e é a isso que se dedica.'],
            ['Há algo que não funciona. Onde comunico o problema?', '<a href="{repo}/issues/new/choose">Comunique-o no GitHub</a> ou escreva um e-mail: {mail}. Muitas vezes também ajuda o <a href="{guide#when-something-does-not-work}">capítulo sobre problemas</a> do guia.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Guia do utilizador', 'description' => 'O guia do RadioPyra: instalação, pesquisa e reprodução de estações, favoritos, gravação, atalhos de teclado e resolução de problemas.'],
        'changelog' => ['title' => 'Novidades', 'description' => 'O que mudou em cada versão do RadioPyra.'],
        'privacy' => ['title' => 'Privacidade', 'description' => 'A que se liga o programa RadioPyra e o que guarda o site radiopyra.com. Em resumo: sem estatísticas, sem cookies, sem contas.'],
        'signing' => ['title' => 'Política de assinatura de código', 'description' => 'Como são assinados os ficheiros do RadioPyra: o que é assinado, quem aprova e como são criados os ficheiros.'],
        'contents' => 'Nesta página',
        'only_english' => 'Este texto só está disponível em inglês.',
    ],

    'missing' => [
        403 => ['title' => 'Por aqui não se passa', 'text' => 'Estes são os bastidores do nosso servidor, fechados a visitas. Já aqui está tudo aberto:'],
        404 => ['title' => 'Esta página não existe', 'text' => 'Nesta frequência só se ouve ruído. Talvez procure uma destas:'],
        'code' => 'Erro %d',
        'home' => 'Página inicial',
        'scale' => [200 => 'alto e bom som', 403 => 'bastidores', 404 => 'ruído', 500 => 'avaria'],
    ],

    'footer' => [
        'text' => 'Software livre, GNU GPL 3 ou posterior. Copyright © 2026 Jakub Górny e colaboradores.',
        'cookies' => 'Este site não usa cookies nem faz estatísticas.',
        'thanks' => 'Lista de estações: Radio-Browser.info. Tipos de letra: Radio Canada, feitos para a rádio.',
        'issues' => 'Comunicar um problema',
        'mail' => 'Escreva-nos:',
        'label' => 'Rodapé',
    ],
];
