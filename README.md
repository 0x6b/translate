# translate

Small and handy CLI to translate clipboard text using Google Translate

## Setup

1. [Install Rust](https://www.rust-lang.org/tools/install)
2. Clone this repo
3. Build: `cargo build --release`
4. Run: `./target/release/translate -h`

## Usage

Copy your text to the system clipboard then run:

```
translate [FLAGS] [OPTIONS] --from <lang> --to <lang>
```

### Flags

- `-l`, `--list`: Lists available language codes and exit
- `-v`: Specifies message verbosity (-v: warn, -vv: info, -vvv: debug, -vvvv: trace)
- `-h`, `--help`: Prints help information
- `-V`, `--version`: Prints version information

### Options

- `-f <lang>`, `--from <lang>` language code translated from [default: `auto`]
- `-t <lang>`, `--to <lang>` language code translated to [default: `ja`]
- `--theme <dark|light>` color scheme to display result [default: `dark`][possible values: `dark`, `light`]
- `--separator <char>` separate character [default: `─`]

## References

- [Language support | Cloud Translation | Google Cloud](https://cloud.google.com/translate/docs/languages)
