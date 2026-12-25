# Glidepane for VS Code

Syntax highlighting for Glidepane screen files (`.gp`): elements, kit
components, declarations, handlers, theme tokens (`$accent`), colours,
numbers with units and `{expr:.1}` interpolation in strings.

Not on the Marketplace yet. To use it, copy this folder into the VS Code
extensions folder and restart VS Code:

```bash
cp -r editors/vscode ~/.vscode/extensions/glidepane
```

The grammar is a TextMate grammar (`syntaxes/gp.tmLanguage.json`), so
editors that read those (Sublime Text, Zed through an extension, many
others) can use it too. `scripts/grammar_check.py` checks that it names
every element, function, keyword, type and event of the language.
