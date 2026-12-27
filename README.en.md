# catcursor

A little cat that lives on your Windows desktop. It chases your cursor, types along with you, and covers the screen when you have worked too long.

![Oren the cat covering the screen at break time](docs/istirahat.webp)

**[Download for Windows](https://www.kucinglucu.net/catcursor)** (Windows 10 and 11, free, no account)

The app is called **Kucing Lucu**, Indonesian for "cute cat". It is made for Indonesian users and its interface is only in Indonesian. Baca dalam [Bahasa Indonesia](README.md).

## What it does

| You | The cat |
|---|---|
| move the mouse | walks or runs after it |
| click nearby | pounces |
| type | types on its own tiny keyboard |
| stop for 20 seconds | yawns, lies down, sleeps |
| work for 45 minutes | sits on your screen for a 5-minute break |
| present or play full screen | hides |

Clicks go through the cat, so it never blocks your work. Break times, size and colour can be changed, and everything can be switched off.

## Privacy

- Keystrokes are only counted. Which keys you press is never saved or sent.
- Settings stay on your computer.
- The app connects only to kucinglucu.net, to fetch cat articles and check for new versions.

You can check this yourself in [`sistem.rs`](src-tauri/src/sistem.rs), [`bacaan.rs`](src-tauri/src/bacaan.rs) and [`perbarui.rs`](src-tauri/src/perbarui.rs).

## Installing

Windows may show "Windows protected your PC", because the installer has no paid certificate yet. Choose **More info**, then **Run anyway**. Updates are signed, and the app refuses files that do not match.

## Building

You need Rust, Visual Studio Build Tools (C++) and Node. The app uses Tauri 2, with plain HTML, CSS and JavaScript.

```
npm install
npx tauri dev
cd src-tauri && cargo test
```

Code comments are in Indonesian. Issues and pull requests in English or Indonesian are welcome.

## The black kitten is not in this repo

The black kitten in the official app was made with **MiniMax H3**. Its [license](https://huggingface.co/MiniMaxAI/MiniMax-H3/blob/main/LICENSE) does not allow the results to be used or shown in the **United States, the European Union, the United Kingdom and South Korea**, so the pictures are left out here. Without them, the app shows a simple drawn cat.

Want your own? Fork this repo and bring your own pictures. Put one WebP strip per movement (frames side by side, facing right) in `ui/hewan/hitam/`, with a `gerak.json` as described in [ui/hewan](ui/hewan/README.md).

## License

The code is under the [MIT License](LICENSE). The Oren mascot, the icon and the name "Kucing Lucu" are not: see [ASSETS.md](ASSETS.md). The Nunito font is under the [SIL Open Font License](ui/font/OFL.txt).

Inspired by the cat cursor idea that has been going around. This project is not connected to catcursor.org, catcursor.space or other apps with a similar name, and uses none of their code or art.
