import AppKit
import ArgumentParser
import Darwin
import Foundation
import FoundationModels

// Data Models

@Generable(description: "Translated text with language detection")
struct TranslatedText {
  @Guide(description: "The detected source language of the original text")
  var detectedLanguage: String

  @Guide(description: "The translated text that accurately conveys the meaning of the original")
  var translatedText: String
}

// Services

struct TranslationService {
  static func translateText(_ inputText: String, from: String, to: String, temperature: Double)
    async throws -> (translatedText: String, detectedLanguage: String)
  {
    let model = SystemLanguageModel.default

    guard case .available = model.availability else {
      throw CocoaError(
        .featureUnsupported,
        userInfo: [
          NSLocalizedDescriptionKey: "Apple Intelligence not available: \(model.availability)"
        ])
    }

    let instructions = buildInstructions(
      sourceLanguage: from == "auto" ? "the detected language" : from, targetLanguage: to)

    let result = try await LanguageModelSession(instructions: instructions).respond(
      to: "<input-text>\(inputText)</input-text>",
      generating: TranslatedText.self,
      options: GenerationOptions(temperature: temperature)
    ).content
    return (result.translatedText, result.detectedLanguage)
  }

  private static func buildInstructions(sourceLanguage: String, targetLanguage: String) -> String {
    return """
      You are a technical translator specializing in translation for engineering and technical contexts.
      You will receive text wrapped in <input-text> tags and should provide an accurate, natural translation that preserves the original technical meaning,
      terminology, and context. Focus on producing clear, precise translations that maintain technical accuracy while
      sounding natural to native speakers in technical environments. Preserve technical terms, code references, and
      engineering concepts appropriately. Maintain the exact same Markdown formatting, structure, headers, lists, code blocks,
      and any other formatting elements from the original text. First detect the source language of the text within the <input-text> tags, then translate this text from \(sourceLanguage) to \(targetLanguage).
      """
  }
}

// Utilities

struct InputHandler {
  static func getInputText() -> String? {
    switch isatty(STDIN_FILENO) {
    case 0:  // stdin (piped input)
      return sequence(first: "", next: { _ in readLine() })
        .map { $0 }
        .joined(separator: "\n")
        .trimmingCharacters(in: .whitespacesAndNewlines)
    default:  // TTY (clipboard)
      return NSPasteboard.general.string(forType: .string)?.trimmingCharacters(
        in: .whitespacesAndNewlines)
    }
  }
}

struct Display {
  static func separator() -> String {
    let isInteractive = isatty(STDOUT_FILENO) != 0
    guard isInteractive else {
      return String(repeating: "─", count: 72)
    }

    let defaultWidth = 72

    // Get terminal width using ioctl on Darwin systems
    var winsize = Darwin.winsize()
    let result = Darwin.ioctl(STDOUT_FILENO, TIOCGWINSZ, &winsize)
    let terminalWidth = result == 0 && winsize.ws_col > 0 ? Int(winsize.ws_col) : defaultWidth

    return "\u{001B}[38;2;128;128;128m\(String(repeating: "─", count: terminalWidth))\u{001B}[0m"
  }
}

// Main Command

@main
struct Translate: AsyncParsableCommand {
  @Option(name: .shortAndLong, help: "Source language")
  var from: String = "auto"

  @Option(name: [.customShort("t"), .customLong("to")], help: "Target language")
  var to: String = "Japanese"

  @Option(
    name: [.customShort("T"), .customLong("temperature")],
    help: "Adjust temperature for more creative (higher) or conservative (lower) output (0.0-1.0)")
  var temperature: Double = 0

  static let configuration = CommandConfiguration(
    commandName: "translate",
    abstract: "Translate text using Apple Intelligence",
    discussion:
      "Reads text from stdin (when piped) or clipboard (when run interactively) and outputs translated version."
  )

  mutating func run() async throws {
    guard let inputText = InputHandler.getInputText(), !inputText.isEmpty else {
      throw CocoaError(
        .fileReadNoSuchFile,
        userInfo: [
          NSLocalizedDescriptionKey: "No text found in stdin or clipboard."
        ])
    }

    do {
      let result = try await TranslationService.translateText(
        inputText, from: from, to: to, temperature: temperature)

      let isInteractive = isatty(STDOUT_FILENO) != 0
      if isInteractive {
        print("\u{001B}[1m# Original Text\u{001B}[0m (\(result.detectedLanguage))")
      } else {
        print("# Original Text (\(result.detectedLanguage))")
      }
      print(inputText)
      print(Display.separator())
      if isInteractive {
        print("\u{001B}[1m# Translated Text\u{001B}[0m (\(to))")
      } else {
        print("# Translated Text (\(to))")
      }
      print(result.translatedText)
    } catch {
      print("Error generating translation: \(error)")
    }
  }
}
