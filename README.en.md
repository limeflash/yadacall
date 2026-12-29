<div align="center">

<a href="https://limeflash.github.io/yadacall/en/"><img src="docs/assets/hero-en.svg" alt="YadaCall: you talk, the cat types" width="100%"></a>

YadaCall records your call, transcribes it as you talk and collects the tasks.<br>
The audio never leaves your computer.

<b>A native app built with <a href="https://github.com/anomalyco/rune">Rune</a> and Rust, with no browser inside.</b>

<a href="https://github.com/limeflash/yadacall/releases/latest"><img src="https://img.shields.io/github/v/release/limeflash/yadacall?style=for-the-badge&label=Download&labelColor=1d1d22&color=7dd3a0" alt="Download the latest version"></a>&nbsp;
<a href="https://limeflash.github.io/yadacall/en/"><img src="https://img.shields.io/badge/Website-1d1d22?style=for-the-badge" alt="Open the website"></a>&nbsp;
<a href="https://github.com/anomalyco/rune"><img src="https://img.shields.io/badge/Rune%20%2B%20Rust-1d1d22?style=for-the-badge" alt="Built with Rune and Rust"></a>&nbsp;
<a href="README.md"><img src="https://img.shields.io/badge/%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-1d1d22?style=for-the-badge" alt="Читать по-русски"></a>

<sub>macOS · Windows · Linux &nbsp;·&nbsp; free, MIT &nbsp;·&nbsp; no account, no telemetry</sub>

</div>

<br>

## How a call goes

<img align="right" width="430" src="docs/assets/step-join.webp" alt="The next call from the calendar with a Join and record button">

### 1. You join

YadaCall reminds you of a call from your calendar, opens it and starts recording.

Any service works: Meet, Zoom, Telegram, Discord, Teams. No bot joins the call.

<br clear="both"><br>

<img align="right" width="430" src="docs/assets/step-live.webp" alt="Transcript: what each person said, with names and times">

### 2. You talk

Lines appear on the screen right away, even offline.

You and the others are recorded on separate tracks, so you can see who said what.

<br clear="both"><br>

<img align="right" width="430" src="docs/assets/step-summary.webp" alt="Meeting summary: the topic and the decisions with their times">

### 3. You get the summary

What you discussed, what you decided, who does what. Click an item to open that moment of the call.

A model on your computer or in the cloud writes the summary. You choose.

<br clear="both">

<sub>The screenshots show the Russian interface. The app is in English too.</sub>

## Also

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/assets/ask.webp" alt="An answer from all meetings with links to the lines it came from">

**Ask all your meetings at once.** Every answer links to the lines it came from.

</td>
<td width="50%" valign="top">
<img src="docs/assets/dictation.webp" alt="Dictation: the voice wave and the recognised text">

**Dictate in any app.** Hold a key, speak and let go: the text appears at the cursor. On Linux it goes to the clipboard.

</td>
</tr>
</table>

## Install

**Mac** with Apple Silicon, macOS 14.2 or newer. Paste into Terminal:

```sh
curl -fsSL https://limeflash.github.io/yadacall/install.sh | sh
```

**Windows and Linux:** [download the installer](https://github.com/limeflash/yadacall/releases/latest). You need Windows 10/11 x64, or Ubuntu 24.04 or newer.

A speech model for English, Russian and Ukrainian is included.

<details>
<summary>Moving from 0.1.x, system warnings and Google Calendar</summary>

<br>

- **Still on 0.1.x?** Install the new version over it once, later updates come by themselves. Your calls and settings stay. On Windows and Linux remove the old version afterwards, but don't agree to erase the app data.
- **Mac, installing from the `.dmg`.** The build is not notarised by Apple. After the first launch, allow it in System Settings → Privacy & Security. The command above avoids this step.
- **Windows.** SmartScreen says the publisher is unknown. Choose “More info” → “Run anyway”.
- **Linux.** PulseAudio or PipeWire is needed. Only the `.AppImage` updates itself.
- **Google Calendar** sign-in is open to a limited set of accounts for now. An ICS link works for everyone: Google, Yandex, Outlook, iCloud.

</details>

## What stays with you

| On your computer | Goes online |
|---|---|
| Audio, always | Model and update downloads |
| Transcripts, summaries and search | Calendar requests, if you connect one |
| Keys, in the system password store | Transcript text, if you choose a cloud model for summaries or answers. Bank card numbers read out in digits are hidden |

Each meeting is a plain folder with the text, the summary and the audio. You can open it without YadaCall. [Privacy policy](https://limeflash.github.io/yadacall/en/privacy/)

## Built with Rune

[Rune](https://github.com/anomalyco/rune) is a native UI framework for Rust. Everything you see in YadaCall is made with it: the windows, the screens, the mini player, the cat's animations and the voice waves drawn by shaders. There is no Electron, WebView or JavaScript in the app.

Transcription, search and audio recording are written in Rust too. If you are considering Rune, look at the code of a real app: the interface is in [`apps/desktop`](apps/desktop), and the [architecture](docs/ARCHITECTURE.md) explains how it all fits together.

## More

<details>
<summary><b>All features</b></summary>

<br>

- **Recording.** No virtual drivers. Survives an app crash and a change of headphones, warns you about a silent track. Pause, bookmarks, a mini player, import of audio and video files.
- **Voices.** Group calls are split by speaker, and familiar voices are recognised from past meetings.
- **Dictation.** With TinyASR you see the words while you speak. Dictation can use a different model from calls.
- **Dictionary.** “jira” becomes “Jira”. You can add your own words.
- **Assistant memory.** It remembers what you write to it about yourself and shows what it noted. You can delete the notes or switch memory off. It learns nothing from calls. A cloud model gets the notes along with your question.
- **Calendar.** Several Google accounts, a reminder 1, 2 or 5 minutes ahead.
- **Summaries.** Templates for a regular meeting, a stand-up, a 1:1 and an interview. Tasks from all meetings are on one screen.
- **Files.** Export to Markdown and JSON. Keep the audio for 7 days, 30 days, always or not at all.
- **Interface.** English and Russian, dark and light.

</details>

<details>
<summary><b>Models and speed</b></summary>

<br>

Before you download a model, YadaCall measures your computer and tells you whether it can run it.

| Model | Used for | Speed on an M1 Pro, 16 GB |
|---|---|---|
| [TinyASR](https://github.com/dkaraush/tinyasr), 40 MB | English, Russian, Ukrainian | included |
| GigaAM v3, ~230 MB | Russian | ≈ 26× real time |
| Parakeet TDT v3 | 25 languages | ≈ 22× real time |
| Fluid Speech Pro | 25 languages | |
| Gemma 4 E2B, ~2.8 GB | Summaries on your computer | ≈ 39 tokens per second |

Ollama, Claude, OpenRouter, LM Studio and any OpenAI-compatible server can write summaries too. You can also turn summaries off.

Silero VAD (speech boundaries), CAM++ (voices) and multilingual-E5 (search by meaning) work inside as well. Licences of all models: [catalog/models.json](catalog/models.json).

</details>

<details>
<summary><b>Build from source</b></summary>

<br>

```bash
git clone https://github.com/limeflash/yadacall && cd yadacall
./scripts/tinyasr.sh
cargo run --release -p yadacall-desktop
```

You need Rust. On Linux also `libasound2-dev libpulse-dev libxkbcommon-dev libwayland-dev`.

Read on: [architecture](docs/ARCHITECTURE.md), [releasing](docs/RELEASING.md), [your own Google OAuth client](docs/GOOGLE_OAUTH.md).

</details>

## License

[MIT](LICENSE). The separate program `yadacall-tinyasr` is under GPL-3.0, its source is in [`tools/tinyasr-helper`](tools/tinyasr-helper).

<sub>Fluid Speech Pro by FluidVoice. Built on NVIDIA Parakeet TDT 0.6B v3 and Moondream Parakeet Ultra (CC BY 4.0).</sub>
