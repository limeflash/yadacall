export type Lang = 'ru' | 'en';

export interface Line {
  me: boolean;
  text: string;
}

export interface SpeechWord {
  filler: boolean;
  raw: string;
  clean: string;
}

const ru = {
  navLabel: 'Разделы',
  navApp: 'Приложение',
  navFeatures: 'Возможности',
  navPrivacy: 'Приватность',
  navQuestions: 'Вопросы',
  download: 'Скачать',
  title: ['Говоришь ты,', 'пишет котик'],
  titleLabel: 'Говоришь ты, пишет котик',
  lead: 'YadaCall печатает под диктовку в любой программе, а созвоны превращает в текст, итоги и список дел. Всё происходит на твоём компьютере',
  source: 'Код на GitHub',
  downloadFor: 'Скачать для ',
  downloadAny: 'Скачать на компьютер',
  holdMe: 'Зажми меня',
  keyTip: 'Зажми большую клавишу и посмотри, как это работает',
  keyLabel: 'Клавиша Option: зажми, чтобы увидеть диктовку',
  keyboard: { left: ['йцуке', 'фывап', 'ячсми'], right: ['нгшщзхъ', 'ролджэ', 'тьбю'] },
  dictations: [
    { app: 'Telegram', text: 'Аня, макеты обновил, ссылка в задаче' },
    { app: 'Терминал', text: 'Проверь, что кнопка не уезжает под клавиатуру' },
    { app: 'Почта', text: 'Личный кабинет сдаём двадцать четвёртого' },
  ],
  speechLabel: 'YadaCall убирает «эээ» и повторы, ставит знаки и пишет названия правильно',
  speechRaw: 'Так ты говоришь',
  speechClean: 'Так это напечатано',
  speech: [
    { filler: true, raw: 'эээ', clean: 'эээ' },
    { filler: true, raw: 'ну', clean: 'ну' },
    { filler: true, raw: 'короче', clean: 'короче' },
    { filler: false, raw: 'аня', clean: 'Аня,' },
    { filler: false, raw: 'привет', clean: 'привет!' },
    { filler: true, raw: 'я', clean: 'я' },
    { filler: true, raw: 'это', clean: 'это' },
    { filler: false, raw: 'макеты', clean: 'Макеты' },
    { filler: true, raw: 'макеты', clean: 'макеты' },
    { filler: false, raw: 'обновил', clean: 'обновил,' },
    { filler: false, raw: 'ссылка', clean: 'ссылка' },
    { filler: true, raw: 'там', clean: 'там' },
    { filler: false, raw: 'в', clean: 'в' },
    { filler: false, raw: 'джире', clean: 'Jira' },
  ],
  storyLabel: 'Как звук становится списком дел',
  story: [
    {
      title: 'Слышит обе стороны',
      text: 'Твой голос и голоса собеседников пишутся на разные дорожки. В звонок никто не подключается, и участники не видят никаких ботов',
    },
    {
      title: 'Пишет, пока вы говорите',
      text: 'Слова появляются по ходу разговора. Зелёным твои реплики, белым чужие',
    },
    {
      title: 'Оставляет только дела',
      text: 'Кто, что и к какому сроку. Нажми на пункт, и услышишь тот самый момент звонка',
    },
  ],
  lines: [
    { me: false, text: 'Прогресс онбординга не готов' },
    { me: true, text: 'Двигаем релиз на 24 октября' },
    { me: false, text: 'Соберу билд до пятницы' },
    { me: false, text: 'Разрешения пугают на старте' },
    { me: true, text: 'Обновлю макеты до пятнадцатого' },
  ],
  owners: ['все', 'Борис', 'ты'],
  agreed: 'Договорились',
  appTitle: 'Это не картинка, понажимай',
  appLead: 'В окне работает само приложение на примерах. Зажми клавишу, начни запись, загляни в итоги',
  tabs: [
    {
      screen: 'Dictation',
      title: 'Диктовка',
      text: 'Зажал клавишу, сказал, отпустил. Текст уже там, где стоял курсор',
    },
    {
      screen: 'RecordIdle',
      title: 'Запись звонка',
      text: 'Две дорожки, живой текст и заметки по ходу разговора',
    },
    { screen: 'Main', title: 'Итоги', text: 'О чём говорили, что решили и что кому делать' },
    {
      screen: 'Ask',
      title: 'Вопрос ко всем звонкам',
      text: 'Ответ с цитатами, каждая ведёт в нужный момент',
    },
    {
      screen: 'Calendar',
      title: 'Календарь',
      text: 'Рабочий и личный Google вместе, вход в звонок одной кнопкой',
    },
  ],
  modesTitle: 'Включи только то, что нужно',
  modesLead: 'Нужна одна диктовка? Выключи звонки, и они исчезнут из окна и трея. Понадобятся, вернёшь одним нажатием',
  on: 'включено',
  off: 'выключено',
  modes: [
    {
      title: 'Диктовка',
      features: [
        {
          title: 'В любой программе',
          text: 'Чат, почта, редактор кода, терминал. Если курсор не в поле, текст подождёт в буфере',
        },
        { title: 'Без рук', text: 'Два быстрых нажатия, и клавишу держать не нужно' },
        { title: 'Причёсывает речь', text: 'Убирает «эээ» и повторы, ставит запятые и точки' },
        { title: 'Знает твои слова', text: '«Джира» станет Jira, а «гугл мит» — Google Meet' },
      ],
    },
    {
      title: 'Звонки',
      features: [
        {
          title: 'Google Meet, Zoom, Telegram, Teams',
          text: 'И любой другой звонок, в браузере или в приложении',
        },
        { title: 'Сам заметит звонок', text: 'Предложит записать, а когда все выйдут, остановится' },
        { title: 'Узнаёт по голосу', text: 'Подписывает тех, с кем ты уже говорил' },
        {
          title: 'Файлы остаются твоими',
          text: 'Каждая встреча лежит обычной папкой: текст, итоги и звук',
        },
      ],
    },
  ],
  privacyTitle: 'Звук не покидает компьютер',
  privacyLead: 'Расшифровка встроена и работает без интернета. Нет ни аккаунта, ни телеметрии',
  cloudSwitch: 'Собирать итоги в облаке',
  cloudNote: 'По умолчанию выключено. В сеть ходят ещё обновления, загрузка моделей и календарь, если подключишь',
  computer: 'Твой компьютер',
  computerNote: 'Звук остаётся внутри',
  speakers: { them: 'Борис', me: 'Ты' },
  internet: 'Интернет',
  sound: 'Звук',
  text: 'Текст',
  summary: 'Итоги',
  soundNote: 'Хранится в папке встречи',
  textNote: 'Распознаётся без интернета',
  summaryNote: 'Собирает локальная модель',
  summaryCloudNote: 'Собирает выбранный сервис',
  internetQuiet: 'Здесь тихо',
  internetText: 'Пришёл только текст',
  questionsTitle: 'Честные ответы',
  questions: [
    {
      q: 'Собеседники увидят, что я записываю?',
      a: 'Нет, в звонок ничего не подключается. Поэтому предупреди их сам: так честнее, а во многих странах этого требует закон.',
    },
    {
      q: 'Интернет нужен?',
      a: 'Для диктовки и расшифровки нет. Модель для русского, английского и украинского уже внутри. Другие языки и модель для итогов докачиваются один раз.',
    },
    {
      q: 'Почему система ругается при первом запуске?',
      a: 'Сборки пока без подписи Apple и Microsoft. На Mac поставь YadaCall командой для Терминала внизу страницы, и предупреждения не будет. Если скачал файлом, разреши запуск в «Системные настройки → Конфиденциальность и безопасность». На Windows выбери «Выполнить в любом случае».',
    },
    {
      q: 'На каких компьютерах работает?',
      a: 'Mac с Apple Silicon и macOS 14.2 или новее, Windows 10 и 11, Linux уровня Ubuntu 24.04. Mac на Intel пока не поддерживается.',
    },
    {
      q: 'AirPods не испортят звук?',
      a: 'Нет. С Bluetooth-наушниками YadaCall пишет встроенный микрофон, и звонок не проваливается в режим гарнитуры.',
    },
    {
      q: 'Почему не получается войти в Google?',
      a: 'Google ещё проверяет приложение, поэтому круг аккаунтов ограничен. Любой календарь уже можно подключить по ссылке ICS.',
    },
    {
      q: 'На чём написано приложение?',
      a: 'На Rust и Rune, фреймворке для нативных интерфейсов. Внутри нет ни браузера, ни Electron. Код открыт, можно посмотреть, как всё устроено.',
    },
    {
      q: 'Это бесплатно?',
      a: 'Да. Код открыт под лицензией MIT, встроенная модель TinyASR — под GPL-3.0.',
    },
  ],
  finalTitle: 'Скажи это вслух',
  footer: 'YadaCall · MIT · 2026',
  releases: 'Релизы',
  builtWith: 'Написано на Rune',
  policy: 'Политика конфиденциальности',
  requirements: { mac: 'macOS 14.2+, Apple Silicon', win: 'Windows 10 и 11', linux: 'Ubuntu 24.04 и новее' },
  forOs: 'Для ',
  langLabel: 'Язык',
  footLinks: 'Ссылки',
  appFrame: 'YadaCall с примерами звонков и диктовок',
  terminal: 'Команда для Терминала, с ней Mac не покажет предупреждений',
  copy: 'Скопировать',
  copied: 'Скопировано',
};

export type Dict = typeof ru;

const en: Dict = {
  navLabel: 'Sections',
  navApp: 'App',
  navFeatures: 'Features',
  navPrivacy: 'Privacy',
  navQuestions: 'Questions',
  download: 'Download',
  title: ['You talk,', 'the cat types'],
  titleLabel: 'You talk, the cat types',
  lead: 'YadaCall types what you say in any app and turns calls into text, summaries and a to-do list. It all happens on your own computer',
  source: 'Code on GitHub',
  downloadFor: 'Download for ',
  downloadAny: 'Get it for your computer',
  holdMe: 'Hold me',
  keyTip: 'Hold the big key to see how it works',
  keyLabel: 'Option key: hold to see dictation',
  keyboard: { left: ['qwert', 'asdfg', 'zxcvb'], right: ['yuiop', 'hjkl', 'nm'] },
  dictations: [
    { app: 'Telegram', text: 'Anya, mockups are updated, link in the task' },
    { app: 'Terminal', text: 'Check the button stays above the keyboard' },
    { app: 'Mail', text: 'We ship the account page on the twenty fourth' },
  ],
  speechLabel: 'YadaCall drops the ums and repeats, adds punctuation and spells names right',
  speechRaw: 'What you say',
  speechClean: 'What gets typed',
  speech: [
    { filler: true, raw: 'um', clean: 'um' },
    { filler: true, raw: 'so', clean: 'so' },
    { filler: true, raw: 'like', clean: 'like' },
    { filler: false, raw: 'hey', clean: 'Hey' },
    { filler: false, raw: 'anya', clean: 'Anya,' },
    { filler: true, raw: 'I', clean: 'I' },
    { filler: false, raw: 'I', clean: 'I' },
    { filler: false, raw: 'updated', clean: 'updated' },
    { filler: true, raw: 'the', clean: 'the' },
    { filler: true, raw: 'uh', clean: 'uh' },
    { filler: false, raw: 'the', clean: 'the' },
    { filler: false, raw: 'mockups', clean: 'mockups,' },
    { filler: false, raw: 'link is', clean: 'link is' },
    { filler: true, raw: 'like', clean: 'like' },
    { filler: false, raw: 'in', clean: 'in' },
    { filler: false, raw: 'jira', clean: 'Jira' },
  ],
  storyLabel: 'How sound becomes a to-do list',
  story: [
    {
      title: 'Hears both sides',
      text: 'Your voice and theirs go to separate tracks. Nothing joins the call, so nobody sees a bot',
    },
    {
      title: 'Writes while you talk',
      text: 'Words appear as the conversation goes. Green is you, white is everyone else',
    },
    {
      title: 'Keeps what matters',
      text: 'Who does what and by when. Click an item to hear that moment of the call',
    },
  ],
  lines: [
    { me: false, text: 'Onboarding progress is not ready' },
    { me: true, text: 'Let’s move the release to October 24' },
    { me: false, text: 'I’ll have the build by Friday' },
    { me: false, text: 'Permissions scare people off' },
    { me: true, text: 'I’ll update mockups by Monday' },
  ],
  owners: ['all', 'Boris', 'you'],
  agreed: 'Agreed',
  appTitle: 'Not a picture, try clicking',
  appLead: 'The window runs the app itself with sample data, in Russian for now. Hold the key, start a recording, open a summary',
  tabs: [
    {
      screen: 'Dictation',
      title: 'Dictation',
      text: 'Hold a key, speak, let go. The text is where your cursor was',
    },
    {
      screen: 'RecordIdle',
      title: 'Call recording',
      text: 'Two tracks, live text and notes as you go',
    },
    {
      screen: 'Main',
      title: 'Summary',
      text: 'What you discussed, what you decided and who does what',
    },
    {
      screen: 'Ask',
      title: 'Ask every call',
      text: 'Answers with quotes, each leading to the right moment',
    },
    {
      screen: 'Calendar',
      title: 'Calendar',
      text: 'Work and personal Google together, join with one button',
    },
  ],
  modesTitle: 'Turn on only what you need',
  modesLead: 'Just want dictation? Turn calls off and they leave the window and the tray. One press brings them back',
  on: 'on',
  off: 'off',
  modes: [
    {
      title: 'Dictation',
      features: [
        {
          title: 'In any app',
          text: 'Chat, mail, code editor, terminal. No text field? The text waits in your clipboard',
        },
        { title: 'Hands-free', text: 'Two quick presses and you can let go of the key' },
        { title: 'Tidies your speech', text: 'Drops the ums and repeats, adds commas and periods' },
        { title: 'Knows your words', text: '“jira” becomes Jira, “google mit” becomes Google Meet' },
      ],
    },
    {
      title: 'Calls',
      features: [
        {
          title: 'Google Meet, Zoom, Telegram, Teams',
          text: 'And any other call, in the browser or in an app',
        },
        { title: 'Notices a call', text: 'Offers to record it and stops when everyone leaves' },
        { title: 'Knows the voice', text: 'Names the people you have talked to before' },
        {
          title: 'The files are yours',
          text: 'Each meeting is a plain folder with text, summary and audio',
        },
      ],
    },
  ],
  privacyTitle: 'Audio never leaves your computer',
  privacyLead: 'Transcription is built in and works offline. No account, no telemetry',
  cloudSwitch: 'Make summaries in the cloud',
  cloudNote: 'Off by default. Updates, model downloads and a calendar, if you connect one, also use the network',
  computer: 'Your computer',
  computerNote: 'Audio stays inside',
  speakers: { them: 'Boris', me: 'You' },
  internet: 'Internet',
  sound: 'Audio',
  text: 'Text',
  summary: 'Summary',
  soundNote: 'Kept in the meeting folder',
  textNote: 'Recognized offline',
  summaryNote: 'Made by a local model',
  summaryCloudNote: 'Made by the service you chose',
  internetQuiet: 'Silence here',
  internetText: 'Only text got here',
  questionsTitle: 'Honest answers',
  questions: [
    {
      q: 'Will others see that I’m recording?',
      a: 'No, nothing joins the call. So tell them yourself: it is fair, and many countries require it by law.',
    },
    {
      q: 'Do I need internet?',
      a: 'Not for dictation or transcription. The model for English, Russian and Ukrainian is already inside. Other languages and the summary model download once.',
    },
    {
      q: 'Why does my system warn me at first launch?',
      a: 'Builds are not signed by Apple or Microsoft yet. On a Mac, use the Terminal command at the bottom of this page and there is no warning. If you downloaded the file, allow it in System Settings → Privacy & Security. On Windows, choose Run anyway.',
    },
    {
      q: 'Which computers does it run on?',
      a: 'Macs with Apple Silicon and macOS 14.2 or later, Windows 10 and 11, and Linux at the level of Ubuntu 24.04. Intel Macs are not supported yet.',
    },
    {
      q: 'Will AirPods ruin the sound?',
      a: 'No. With Bluetooth headphones YadaCall records the built-in microphone, so the call stays out of headset mode.',
    },
    {
      q: 'Why can’t I sign in with Google?',
      a: 'Google is still reviewing the app, so only some accounts can sign in. Any calendar already works through an ICS link.',
    },
    {
      q: 'What is the app built with?',
      a: 'Rust and Rune, a native UI framework. There is no browser and no Electron inside. The code is open, so you can see how it all works.',
    },
    {
      q: 'Is it free?',
      a: 'Yes. The code is open under the MIT license, and the built-in TinyASR model is under GPL-3.0.',
    },
  ],
  finalTitle: 'Say it out loud',
  footer: 'YadaCall · MIT · 2026',
  releases: 'Releases',
  builtWith: 'Built with Rune',
  policy: 'Privacy policy',
  requirements: { mac: 'macOS 14.2+, Apple Silicon', win: 'Windows 10 and 11', linux: 'Ubuntu 24.04 or later' },
  forOs: 'For ',
  langLabel: 'Language',
  footLinks: 'Links',
  appFrame: 'YadaCall with sample calls and dictation',
  terminal: 'Terminal command, with it the Mac shows no warnings',
  copy: 'Copy',
  copied: 'Copied',
};

export const T: Record<Lang, Dict> = { ru, en };
