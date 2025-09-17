# `translate`

A CLI for translating text using Apple Intelligence, reading text from stdin (when piped) or clipboard (when run interactively).

## Prerequisites

- macOS Tahoe 26.0 or later
- Xcode 26.0 or later
- Mac that works with Apple Intelligence. See [How to get Apple Intelligence](https://support.apple.com/en-us/121115)
- Apple Intelligence enabled in System Settings

## Usage

```
$ translate --help
OVERVIEW: Translate text using Apple Intelligence

Reads text from stdin (when piped) or clipboard (when
run interactively) and outputs translated version.

USAGE: translate [--from <from>] [--to <to>] [--temperature <temperature>]

OPTIONS:
  -f, --from <from>       Source language (default:
                          auto)
  -t, --to <to>           Target language (default:
                          Japanese)
  -T, --temperature <temperature>
                          Adjust temperature for more
                          creative (higher) or
                          conservative (lower) output
                          (0.0-1.0) (default: 0.0)
  -h, --help              Show help information.
```

i.e.

```console
$ echo "This text needs good Japanese translation" | translate
# Original Text (en)
This text needs good Japanese translation
──────────────────────────────────────────────────────────────
# Translated Text (Japanese)
このテキストは良い日本語翻訳が必要です
```

## Building

```
$ swift build --confiburation release

# Binary will be located at:
# .build/release/translate
```

## License

MIT. See [LICENSE](https://github.com/0x6b/naturalize/blob/main/LICENSE) for details.
