// Tokenizes .gp files with the engine VS Code uses (vscode-textmate +
// oniguruma); fails when a file ends inside a string or block of the
// grammar. Usage: node tokenize.js GRAMMAR FILE... (CI: the ci workflow).
const fs = require('fs'), path = require('path');
const vt = require('vscode-textmate'), on = require('vscode-oniguruma');
const wasm = fs.readFileSync(require.resolve('vscode-oniguruma/release/onig.wasm')).buffer;
const lib = on.loadWASM(wasm).then(() => ({ createOnigScanner: p => new on.OnigScanner(p), createOnigString: s => new on.OnigString(s) }));
const reg = new vt.Registry({ onigLib: lib, loadGrammar: async () => vt.parseRawGrammar(fs.readFileSync(process.argv[2], 'utf8'), process.argv[2]) });
reg.loadGrammar('source.gp').then(g => {
  const files = process.argv.slice(3); let lines = 0, plain = 0, unclosed = 0; const seen = {};
  for (const f of files) {
    let st = vt.INITIAL;
    for (const line of fs.readFileSync(f, 'utf8').split('\n')) {
      const r = g.tokenizeLine(line, st); st = r.ruleStack; lines++;
      for (const t of r.tokens) { const sc = t.scopes[t.scopes.length - 1]; seen[sc] = (seen[sc] || 0) + 1; }
    }
    if (st.depth > 1) { unclosed++; console.log('unclosed at end:', f); }
  }
  if (unclosed || files.length < 10) process.exitCode = 1;
  console.log(JSON.stringify({ files: files.length, lines, unclosed, scopes: Object.keys(seen).length }));
  console.log(Object.entries(seen).sort((a, b) => b[1] - a[1]).slice(0, 14).map(e => e.join(' ')).join('\n'));
});
