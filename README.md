# translate

Small and handy CLI to translate clipboard text using Google Translate.

## Setup

1. [Install Rust](https://www.rust-lang.org/tools/install)
2. Clone this repo
3. Build: `cargo build --release`
4. Run: `./target/release/translate -h`

## Usage

Copy your text to the system clipboard then run:

```
Translate clipboard text using Google Translate

Usage: translate [OPTIONS]

Options:
  -f, --from <FROM>            language code translated from [default: auto]
  -t, --to <TO>                language code translated to [default: ja]
  -l, --list                   Lists available language codes and exit
      --theme <THEME>          color scheme to display result [default: dark]
      --separator <SEPARATOR>  separate character [default: ─]
  -h, --help                   Print help
  -V, --version                Print version
```

## References

- [Language support | Cloud Translation | Google Cloud](https://cloud.google.com/translate/docs/languages)
