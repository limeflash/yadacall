<div align="center">

<a href="https://limeflash.github.io/yadacall/"><img src="docs/assets/hero.svg" alt="YadaCall: говоришь ты, пишет котик" width="100%"></a>

YadaCall записывает созвон, расшифровывает его по ходу разговора и собирает задачи.<br>
Звук не покидает твой компьютер.

<b>Нативное приложение на <a href="https://github.com/anomalyco/rune">Rune</a> и Rust, без браузера внутри.</b>

<a href="https://github.com/limeflash/yadacall/releases/latest"><img src="https://img.shields.io/github/v/release/limeflash/yadacall?style=for-the-badge&label=%D0%A1%D0%BA%D0%B0%D1%87%D0%B0%D1%82%D1%8C&labelColor=1d1d22&color=7dd3a0" alt="Скачать последнюю версию"></a>&nbsp;
<a href="https://limeflash.github.io/yadacall/"><img src="https://img.shields.io/badge/%D0%A1%D0%B0%D0%B9%D1%82-1d1d22?style=for-the-badge" alt="Открыть сайт"></a>&nbsp;
<a href="https://github.com/anomalyco/rune"><img src="https://img.shields.io/badge/Rune%20%2B%20Rust-1d1d22?style=for-the-badge" alt="Написано на Rune и Rust"></a>&nbsp;
<a href="README.en.md"><img src="https://img.shields.io/badge/English-1d1d22?style=for-the-badge" alt="Read in English"></a>

<sub>macOS · Windows · Linux &nbsp;·&nbsp; бесплатно, MIT &nbsp;·&nbsp; без аккаунта и телеметрии</sub>

</div>

<br>

## Как проходит созвон

<img align="right" width="430" src="docs/assets/step-join.webp" alt="Ближайший звонок из календаря и кнопка «Войти и записать»">

### 1. Заходишь

YadaCall напомнит о звонке из календаря, откроет его и начнёт запись.

Подходит любой сервис: Meet, Zoom, Telegram, Discord, Teams. Бот к звонку не подключается.

<br clear="both"><br>

<img align="right" width="430" src="docs/assets/step-live.webp" alt="Расшифровка: реплики участников с именами и временем">

### 2. Разговариваешь

Реплики появляются на экране сразу, даже без интернета.

Ты и собеседники пишутся на разные дорожки, поэтому видно, кто что сказал.

<br clear="both"><br>

<img align="right" width="430" src="docs/assets/step-summary.webp" alt="Итоги встречи: о чём говорили и договорённости со временем">

### 3. Получаешь итоги

О чём говорили, что решили, кто что делает. Нажми на пункт, и откроется этот момент разговора.

Итоги считает модель на твоём компьютере или в облаке, как выберешь.

<br clear="both"><br>

## И ещё

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/assets/ask.webp" alt="Ответ на вопрос по всем встречам со ссылками на реплики">

**Спроси у всех встреч сразу.** Каждый ответ ссылается на реплику, из которой он взят.

</td>
<td width="50%" valign="top">
<img src="docs/assets/dictation.webp" alt="Диктовка: волна голоса и распознанный текст">

**Диктуй в любом приложении.** Зажми клавишу, скажи и отпусти: текст встанет под курсор. На Linux он попадёт в буфер обмена.

</td>
</tr>
</table>

## Установка

**Mac** с Apple Silicon, macOS 14.2 или новее. Вставь в Терминал:

```sh
curl -fsSL https://limeflash.github.io/yadacall/install.sh | sh
```

**Windows и Linux:** [скачай установщик](https://github.com/limeflash/yadacall/releases/latest). Подойдут Windows 10/11 x64 и Ubuntu 24.04 или новее.

Модель речи для русского, украинского и английского уже внутри.

<details>
<summary>Переход с 0.1.x, предупреждения системы и календарь Google</summary>

<br>

- **У тебя версия 0.1.x?** Поставь новую поверх один раз, дальше обновления придут сами. Звонки и настройки останутся. На Windows и Linux потом удали старую версию, но не соглашайся стереть данные приложения.
- **Mac, установка из `.dmg`.** Сборка не заверена Apple. После первого запуска разреши её в «Системные настройки → Конфиденциальность и безопасность». Команда выше обходится без этого.
- **Windows.** SmartScreen скажет, что издатель неизвестен. Нажми «Подробнее» → «Выполнить в любом случае».
- **Linux.** Нужен PulseAudio или PipeWire. Сам обновляется только `.AppImage`.
- **Календарь Google** пока открыт для ограниченного круга аккаунтов. Остальным подойдёт ICS-ссылка: Google, Яндекс, Outlook, iCloud.

</details>

## Что остаётся у тебя

| На твоём компьютере | Уходит в сеть |
|---|---|
| Звук, всегда | Загрузка моделей и обновлений |
| Расшифровки, итоги и поиск | Запросы к календарю, если он подключён |
| Ключи, в системном хранилище паролей | Текст расшифровки, если для итогов или ответов выбрана облачная модель. Номера банковских карт, продиктованные цифрами, скрываются |

Каждая встреча лежит обычной папкой: текст, итоги и звук. Её можно открыть и без YadaCall. [Политика конфиденциальности](https://limeflash.github.io/yadacall/privacy/)

## Написано на Rune

[Rune](https://github.com/anomalyco/rune) — фреймворк для нативных интерфейсов на Rust. На нём сделано всё, что ты видишь в YadaCall: окна, экраны, мини-плеер, анимации котика и голосовые волны на шейдерах. Electron, WebView и JavaScript в приложении нет.

Расшифровка, поиск и запись звука тоже написаны на Rust. Если присматриваешься к Rune, загляни в код настоящего приложения: интерфейс лежит в [`apps/desktop`](apps/desktop), общее устройство описано в [архитектуре](docs/ARCHITECTURE.md).

## Подробнее

<details>
<summary><b>Все возможности</b></summary>

<br>

- **Запись.** Без виртуальных драйверов. Переживает сбой приложения и смену наушников, предупреждает, если дорожка молчит. Есть пауза, закладки, мини-плеер и импорт готовых аудио и видео.
- **Голоса.** В групповых звонках реплики делятся по говорящим, знакомые голоса узнаются по прошлым встречам.
- **Диктовка.** Слова видны, пока ты говоришь, если распознаёт TinyASR. Модель для диктовки выбирается отдельно от звонков.
- **Словарь.** «Джира» превращается в «Jira». Свои слова можно добавить.
- **Память помощника.** Он запоминает то, что ты пишешь ему о себе, и показывает, что запомнил. Заметки можно удалить, а память выключить. Из звонков он ничего не запоминает. Облачной модели заметки уходят вместе с вопросом.
- **Календарь.** Несколько аккаунтов Google, напоминание за 1, 2 или 5 минут.
- **Итоги.** Шаблоны для обычной встречи, стендапа, 1:1 и интервью. Задачи со всех встреч собраны на одном экране.
- **Файлы.** Экспорт в Markdown и JSON. Звук можно не хранить, хранить 7 или 30 дней либо всегда.
- **Интерфейс.** Русский и английский, тёмная и светлая тема.

</details>

<details>
<summary><b>Модели и скорость</b></summary>

<br>

До скачивания YadaCall замерит твой компьютер и скажет, потянет ли он модель.

| Модель | Для чего | Скорость на M1 Pro, 16 ГБ |
|---|---|---|
| [TinyASR](https://github.com/dkaraush/tinyasr), 40 МБ | Русский, украинский, английский | уже внутри |
| GigaAM v3, ~230 МБ | Русский | ≈ 26× реального времени |
| Parakeet TDT v3 | 25 языков | ≈ 22× реального времени |
| Fluid Speech Pro | 25 языков | |
| Gemma 4 E2B, ~2,8 ГБ | Итоги на компьютере | ≈ 39 токенов в секунду |

Итоги также считают Ollama, Claude, OpenRouter, LM Studio и любой сервер, совместимый с OpenAI. Можно обойтись и без итогов.

Внутри ещё работают Silero VAD (границы речи), CAM++ (голоса) и multilingual-E5 (поиск по смыслу). Лицензии всех моделей: [catalog/models.json](catalog/models.json).

</details>

<details>
<summary><b>Сборка из исходников</b></summary>

<br>

```bash
git clone https://github.com/limeflash/yadacall && cd yadacall
./scripts/tinyasr.sh
cargo run --release -p yadacall-desktop
```

Нужен Rust. На Linux ещё `libasound2-dev libpulse-dev libxkbcommon-dev libwayland-dev`.

Читай дальше: [архитектура](docs/ARCHITECTURE.md), [выпуск релизов](docs/RELEASING.md), [свой Google OAuth-клиент](docs/GOOGLE_OAUTH.md).

</details>

## Лицензия

[MIT](LICENSE). Отдельная программа `yadacall-tinyasr` распространяется под GPL-3.0, исходники в [`tools/tinyasr-helper`](tools/tinyasr-helper).

<sub>Fluid Speech Pro by FluidVoice. Built on NVIDIA Parakeet TDT 0.6B v3 and Moondream Parakeet Ultra (CC BY 4.0).</sub>
