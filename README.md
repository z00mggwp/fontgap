> **Note:** This project is no longer actively developed. The code and releases stay available.

# Font Gap

**Boxes instead of letters?** Font Gap compares your translations and subtitles with the font that you ship, and tells you which characters are missing and in which text. Before your players tell you.

```console
$ fontgap --font simsun.ttc locales
simsun.ttc cannot show 2 characters of 31

  ğ  U+011F  latin small letter g with breve
      locales/tr.json  menu.title  Uzay Yolculuğu

  ş  U+015F  latin small letter s with cedilla
      locales/tr.json  menu.start  Başla

  ok          locales/en.json
   2 missing  locales/tr.json  ğş
```

## Install

Download the program for Windows or Linux from the [newest release](https://github.com/z00mggwp/fontgap/releases/latest) and unpack it. It is one file and never connects to the internet. With Rust: `cargo install --git https://github.com/z00mggwp/fontgap`.

## Use

```sh
fontgap --font Game.ttf locales/                       # a whole folder
fontgap --font Game.ttf --font NotoSans.ttf tr.po      # with a fallback font
fontgap --font Game.ttf --upper locales/               # also the capitals, for buttons in CAPITALS
fontgap --chars used.txt locales/                      # every character that you use, for a font atlas
```

It ends with 1 when a character is missing, so it can stop a build:

```yaml
- run: ./fontgap --font assets/Game.ttf locales/
```

## What it reads

| | |
| --- | --- |
| Games and apps | `json` `arb` `po` `strings` `xml` (Android) `resx` `xliff` `csv` `tsv` (Godot, Unity) `rpy` (Ren'Py dialogue and string translations) `properties` `ftl` `yaml` `ini` `lang` |
| Subtitles | `srt` `vtt` `ass` `ssa` `sbv` |
| Everything else | as plain text |

Only what people see is checked: no keys, no comments, no tags, no time codes. In XLIFF only the translation.

## Good to know

- Some fonts have a place for a letter but nothing in it. You see a gap instead of a box, and Font Gap reports that too.
- `é` can be one character or `e` with an accent. Both count as `é`.
- `--upper` knows that a Turkish `i` becomes `İ`, when the file or folder is called `tr` or `az`.
- It looks at characters. Whether Arabic letters join or Hindi ones combine as they should, only your eyes can tell.
- Checked against Windows itself with 323 fonts: the same answer for 313. The other ten are symbol fonts such as Wingdings, which have no letters.
- Web fonts (`woff`, `woff2`) cannot be read. Use the `.ttf` or `.otf` that they were made from. From a collection (`.ttc`), the first font is used.

A similar tool is [TofuProof](https://github.com/KanadeK/tofuproof) in Python. It reads JSON and text, and has reports for code scanning.

MIT
