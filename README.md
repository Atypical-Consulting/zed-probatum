# CSharp Probatum for Zed

The language server of [Probatum](https://github.com/Atypical-Consulting/Probatum), C# with contracts that the compiler proves.
Zed understands `requires`, `ensures` and `lemma`, and shows the failed proofs with their counterexamples.

## Use it

1. Install the extension **C#**, which provides the language, then this one.
2. In each project that uses Probatum, add `.zed/settings.json`. The other C# projects keep their server.

```json
{
  "languages": {
    "CSharp": {
      "language_servers": ["csharp-probatum", "!roslyn", "!omnisharp", "!csharp-ls", "..."],
      "semantic_tokens": "combined"
    }
  }
}
```

`semantic_tokens` colours the words of the contracts: the grammar of C# does not know them, the server does.

The extension downloads the server from the latest release of Probatum: the asset `probatum-language-server-<rid>.zip`, with the
published files at its root (`<rid>` is `win-x64`, `linux-arm64`, `osx-arm64`...). The server needs the .NET 10 runtime.
Probatum 1.2.0 and older have no such asset: use a local build until the next release.

## Use a local build

```json
{
  "lsp": {
    "csharp-probatum": {
      "binary": {
        "path": "/path/to/Microsoft.CodeAnalysis.LanguageServer",
        "arguments": ["--stdio", "--autoLoadProjects"]
      }
    }
  }
}
```

With a `path`, Zed starts the server itself: the `arguments` are required.

## Develop

Run `zed: install dev extension` and select this folder. Zed compiles it, which needs Rust installed with rustup.
