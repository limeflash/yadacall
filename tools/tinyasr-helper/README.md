# yadacall-tinyasr

Speech recognition for YadaCall with [TinyASR](https://github.com/dkaraush/tinyasr).

TinyASR and its models are licensed under GPL-3.0-or-later, and so is this program. YadaCall itself is MIT:
it does not link this code, it starts the program and talks to it over stdin and stdout.

## Run

    yadacall-tinyasr <assets>

`<assets>` holds `silero_vad.onnx.gz`, `tinylid.bin.gz` and `tinypar.tpar.gz` from the TinyASR repository.

## Protocol

Every frame is `kind: u8`, `length: u32` (little endian), then `length` bytes.

| To the program | Payload |
|---|---|
| `1` load | JSON `{packs: [{path, languages}], language}`: gets a model ready |
| `2` open | JSON `{session, mode: "live" \| "file" \| "greedy", packs, language, words}` |
| `3` audio | 16 kHz mono `f32`, little endian |
| `4` end | empty: the audio is over |
| `5` cancel | empty: drop the current session, nothing is answered |

| From the program | Payload |
|---|---|
| `1` ready | JSON `{version}` |
| `2` partial | JSON `{session, committed, open}`: the text so far |
| `3` done | JSON `{session, language, words: [{text, start, end, join}]}` |
| `4` error | JSON `{session, message}` |

`file` is the most accurate. `greedy` is the same with a simpler search: it still writes something for unclear speech on which `file` gives up.

`session` is a number of the caller's choice, repeated in every answer. `language` is a code of one of the packs or `auto`. The program exits when stdin closes.
