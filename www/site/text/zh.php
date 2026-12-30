<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - 轻巧的网络电台播放器，支持 Windows、Linux 和 macOS',
    'description' => '免费的网络电台播放器：6 万多个电台，边输入边搜索，可以录音，没有广告，也不跟踪你。RadioSure 的后继者。',
    'skip' => '跳到正文',
    'up' => '返回顶部',
    'menu' => '菜单',
    // here and further on: only the words after => are translated, never the ones before
    'nav' => ['stacje' => '电台', 'funkcje' => '功能', 'prywatnosc' => '隐私', 'pytania' => '常见问题'],
    'nav_label' => '主菜单',
    'guide' => '使用指南',
    'get' => '下载',
    'language' => '语言',
    'hint' => ['text' => 'RadioPyra 也会说中文。', 'link' => '前往中文页面'],
    'theme' => '深色主题',
    'motion' => '停止动画',

    'hero' => [
        'head' => ['全世界的电台', '装进一个小窗口'],
        'text' => '输入名称、类型或城市，双击就能听。6 万多个网络电台，都在这个轻巧的免费程序里。',
        'button' => ['windows' => '下载 Windows 版', 'linux' => '下载 Linux 版', 'macos' => '下载 macOS 版', '' => '查看可下载的版本'],
        'source' => '源代码',
        'note' => '版本 %s，%s MB。不用注册，没有广告，不跟踪你。',
        'note_plain' => '适用于 Windows、Linux 和 macOS。不用注册，没有广告，不跟踪你。',
        'window' => 'RadioPyra 窗口：搜索框里输入了“somafm”，下面是找到的电台列表、声音频谱和播放按钮。',
        'poke' => '给土豆挠痒痒',
        // under the headline in the picture people see when somebody shares a link
        'card' => '免费开源的电台播放器，支持 Windows、Linux 和 macOS',
    ],

    'stations' => [
        'head' => '有你常听的电台吗？',
        'text' => '程序用的也是这份列表，共有 %s 个电台，来自 %s 个国家和地区。最近一次更新：%s %s（波兰时间）。',
        'today' => '今天',
        'earlier' => '%s', // a date, when it was not today
        'label' => '名称、类型、城市或国家',
        'search' => '搜索',
        'try' => '例如：',
        'examples' => ['上海', '音乐', 'jazz 日本', 'SomaFM', '冰岛'],
        'random' => '随机选一个',
        'popular' => '当前热门',
        'found' => '找到 %s 个',
        'none' => '没有找到。试试少输几个词，或者用更短的词。',
        'offline' => '暂时无法获取电台列表，请过几分钟再试。',
        'play' => '播放：%s',
        'only_app' => '可在程序中播放',
        'rate' => '%s kbps',
        'note' => '浏览器会直接连接电台。有些电台的播出方式，只有程序才能处理。',
    ],

    'player' => [
        'label' => '播放器',
        'stop' => '停止',
        'volume' => '音量',
        'loading' => '正在连接',
        'playing' => '正在播放',
        'failed' => '浏览器无法播放这个电台，用程序也许可以。',
        'drawing' => '正在挑选电台',
    ],

    'features' => [
        'head' => '窗口虽小，本领不少',
        'compact' => ['收起来就是一小条', '点一下角落里的箭头，列表就会隐藏，只留下播放器。你忙别的事时，它可以始终置顶。', '折叠后只剩播放器的窗口，正在录制电台。'],
        'recording' => ['正在播什么，就录什么', '可以原样保存电台的音频，也可以录成带歌曲信息的 MP3。录音会按歌曲拆分，并从当前歌曲的开头录起。短小的片花和你已经有的歌曲会自动跳过。', '录音选项：文件夹、文件名、按歌曲拆分、保存为 MP3。'],
        'equalizer' => ['均衡器，按你的音箱来调', '五个滑块，有现成的预设，也可以自己调。换台时，声音还会平滑地淡入淡出。', '带有五个滑块的均衡器窗口。'],
        'themes' => ['浅色或深色', '主题可以跟随系统。拖动滑块，比较一下。', '窗口中显示深色主题的比例', '同一个 RadioPyra 窗口的浅色主题和深色主题。'],
        'more' => '还有这些',
        'list' => [
            ['收藏分组', '顺序由你定，还能导出和导入。'],
            ['歌曲历史记录', '昨晚听到的是哪首歌？输入歌名里的几个字就能找到。'],
            ['歌曲封面', '显示在程序窗口和系统的媒体面板里。'],
            ['快捷键', '支持多媒体键，窗口隐藏时也有快捷键可用。'],
            ['睡眠定时器', '你听着电台睡着了，它会自己安静下来。'],
            ['自己的电台', '用剪贴板里的地址，或者把 M3U、PLS、ASX、URL 文件拖到窗口上。'],
            ['公司网络', '用系统代理，或者自己设置代理：HTTP 和 SOCKS5，有密码也行。'],
            ['放进 U 盘', '免安装版会带上你的设置和收藏。'],
        ],
    ],

    'radiosure' => [
        'head' => '怀念 RadioSure 吗？',
        'text' => '在这里你会觉得很熟悉。RadioPyra 有同样小巧的经典窗口，首次启动时还会把你的收藏、历史记录和设置搬过来。这是一个从零编写的独立项目。',
    ],

    'light' => [
        'head' => '对土豆来说，算很轻了',
        'big' => ['17 MB', '播放时自身只占这么多内存'],
        'rest' => [
            ['10 MB', '是 Windows 安装程序的大小'],
            ['0.2 秒', '从点击到窗口出现在屏幕上'],
            ['2%', '是它在后台运行时的单核占用率'],
        ],
        'note' => '在 Windows 11 上测得。这个程序很小，用 Rust 编写，不是套壳网页。',
    ],

    'privacy' => [
        'head' => '你听什么，没有人知道',
        'text' => '没有账号，没有统计，也没有标识符。程序会连接的地方全在这里：',
        'columns' => ['连接到', '用途', '能关闭吗？'],
        'rows' => [
            ['你播放的电台', '不连接它，就没有电台可听。', '停止播放即可'],
            ['radiopyra.com', '获取最新的电台列表和新版本消息。', '能'],
            ['GitHub', '你点击“立即更新”时，下载新版本。', '能'],
            ['MusicBrainz 和 Cover Art Archive', '获取当前歌曲的封面。', '能'],
            ['电台自己的网站', '你打开电台详细信息时，获取台标。', '能'],
        ],
        'more' => '完整的隐私政策，也包括本网站',
    ],

    'story' => [
        'head' => '为什么是土豆？',
        'text' => [
            '在波兰的波兹南一带，人们管土豆叫 <i lang="pl">pyra</i>。朴实，亲切，和什么都搭，电台播放器就该是这样。',
            '后面的事就顺理成章了。电台列表是新鲜的收成：每天凌晨 4:17，我们把它挖出来，装进名为 <code>fresh.pyra</code> 的文件。你的收藏和历史记录放在地窖 <code>piwnica.pyra</code> 里，就像土豆过冬一样。',
            '点它一下试试。它在“关于”窗口里也有同样的反应，还会跟着低音跳舞。',
        ],
    ],

    'download' => [
        'title' => '下载',
        'description' => '下载 RadioPyra，支持 Windows 10 和 11、Linux 和 macOS。免费开源，文件直接来自 GitHub。',
        'head' => '下载 RadioPyra',
        'text' => '版本 %s，发布于 %s。文件存放在 GitHub 上，也在那里直接用源代码构建，整个过程公开可见。',
        'beta' => '这是测试版：所有功能都能用，我们正在为 1.0 版收集意见。',
        'soon' => '文件在 GitHub 的发布页面上。',
        'files' => [
            'windows' => ['Windows 10 和 11', '安装程序，不需要管理员权限。'],
            'portable' => ['Windows 免安装版', '解压后运行 radiopyra.exe，放在 U 盘里也行。'],
            'linux' => ['Linux 64 位', 'AppImage。请在文件属性中允许它作为程序运行。支持 Ubuntu 22.04、Mint 21、Debian 12 及更高版本。'],
            'macos' => ['macOS', 'Apple 芯片，M1 及更新型号。把程序拖到“应用程序”文件夹。'],
        ],
        'yours' => '你的系统',
        'verb' => '下载',
        'size' => '%s MB',
        'scan' => '%d 款杀毒软件报警（共 %d 款）',
        'scan_clean' => '%2$d 款杀毒软件都没有报警',
        'all' => '所有版本和更新内容',
        'warn' => [
            'head' => 'Windows 或 macOS 在首次启动时弹出警告',
            'text' => [
                '这些文件还没有发布者签名，所以系统会问你是否确定。在 Windows 上，点击“更多信息”，再点击“仍要运行”。在 Mac 上，打开“系统设置”的“隐私与安全性”，点击“仍要打开”。',
                '我们正在向 SignPath Foundation 申请签名，它免费为开源项目签名。',
            ],
            'link' => '代码签名政策',
        ],
        'sums' => ['head' => 'SHA-256 校验和', 'text' => '供你检查下载的文件是否完整、有没有被改动。'],
    ],

    'faq' => [
        'head' => '常见问题',
        'list' => [
            ['要花钱吗？', '不用。RadioPyra 是自由软件，采用 GNU GPL 3 或更高版本的许可证。没有广告，没有付费版，也不收集数据。'],
            ['电台是从哪里来的？怎么没有我听的那个？', '来自 <a href="https://www.radio-browser.info">Radio-Browser.info</a>，一个由听众建立的开放目录。把你的电台添加到那里，RadioPyra 下一次夜间更新时就会收录。你也可以在程序里添加任何地址，只给自己听。'],
            ['这些文件安全吗？', '谁都可以检查。文件由 GitHub 直接用公开的代码构建，校验和就在<a href="#pobierz">文件列表下面</a>。文件还没有发布者签名，所以有些杀毒软件可能会发出警告。对没有签名的新文件，杀毒软件有时过于敏感：它们只是自动评估，并没有识别出已知病毒。如果你对安装程序不放心，可以用免安装版，程序是一样的。'],
            ['这就是 RadioSure 吗？', '不是。RadioSure 已经停止开发，RadioPyra 是另一个从零编写的程序。它看起来很眼熟，也能把你的收藏、历史记录和设置搬过来。'],
            ['程序支持我的语言吗？', '很可能支持：它会 17 种语言。首次启动时，它会使用系统的语言，你也可以随时在菜单里更改。谁都可以添加语言或改进翻译，<a href="{repo}/blob/main/CONTRIBUTING.md#translations">方法在这里</a>。'],
            ['听电台要用多少流量？', '128 kbps 的电台每小时大约用 58 MB。电台列表约 9 MB，每天最多下载一次。'],
            ['可以录电台节目吗？', '录音仅供自己使用。具体允许做什么，要看你所在国家或地区的著作权法。'],
            ['会有手机版吗？', '暂时不会。RadioPyra 是电脑上的程序，我们只专心做好这一件事。'],
            ['程序出了问题，在哪里反馈？', '<a href="{repo}/issues/new/choose">在 GitHub 上提交问题</a>，或者写邮件：{mail}。使用指南里的<a href="{guide#when-something-does-not-work}">“遇到问题时”一章</a>往往也能帮上忙。'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => '使用指南', 'description' => 'RadioPyra 使用指南：安装、查找和播放电台、收藏、录音、快捷键、遇到问题时怎么办。'],
        'changelog' => ['title' => '更新内容', 'description' => 'RadioPyra 每个版本都更新了什么。'],
        'privacy' => ['title' => '隐私', 'description' => 'RadioPyra 程序会连接到哪里，radiopyra.com 会保存什么。简单来说：没有统计，没有 Cookie，没有账号。'],
        'signing' => ['title' => '代码签名政策', 'description' => 'RadioPyra 的文件如何签名：哪些文件会签名，由谁批准，文件如何构建。'],
        'contents' => '本页内容',
        'only_english' => '本文只有英文版。',
    ],

    'missing' => [
        403 => ['title' => '这里不能进', 'text' => '这是我们服务器的后台，不对访客开放。不过下面这些地方都开着：'],
        404 => ['title' => '没有这个页面', 'text' => '这个频率上只有杂音。你要找的也许是下面这些：'],
        'code' => '错误 %d',
        'home' => '首页',
        // short words for the marks on the dial of a radio
        'scale' => [200 => '信号清晰', 403 => '后台', 404 => '杂音', 500 => '故障'],
    ],

    'footer' => [
        'text' => '自由软件，GNU GPL 3 或更高版本。Copyright © 2026 Jakub Górny 及贡献者。',
        'cookies' => '本网站不使用 Cookie，也不做任何统计。',
        'thanks' => '电台列表：Radio-Browser.info。字体：Radio Canada，为广播而设计。',
        'issues' => '反馈问题',
        'mail' => '写信给我们：',
        'label' => '页脚',
    ],
];
