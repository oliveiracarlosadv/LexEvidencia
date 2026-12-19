// Gera docs/LICENCAS-DE-TERCEIROS.md a partir das dependências realmente instaladas.
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'

const raiz = new URL('..', import.meta.url)
const meta = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--manifest-path', new URL('src-tauri/Cargo.toml', raiz).pathname], { maxBuffer: 1 << 28 }))
const ids = new Map(meta.packages.map((p) => [p.id, p]))
const nos = new Map(meta.resolve.nodes.map((n) => [n.id, n]))
const usados = new Set()
const fila = [meta.resolve.root]
while (fila.length) {
  const id = fila.pop()
  if (usados.has(id)) continue
  usados.add(id)
  // Dependências só de teste não são distribuídas.
  for (const d of nos.get(id).deps) if (d.dep_kinds.some((k) => k.kind !== 'dev')) fila.push(d.pkg)
}
usados.delete(meta.resolve.root)
const rust = [...usados].map((i) => ids.get(i)).map((p) => [p.name, p.version, p.license ?? `arquivo ${p.license_file}`])
const lock = JSON.parse(readFileSync(new URL('package-lock.json', raiz)))
const js = Object.entries(lock.packages).filter(([k, p]) => k && !p.dev).map(([k, p]) => [k.replace(/^.*node_modules\//, ''), p.version, p.license])
const tabela = (l) => ['| Pacote | Versão | Licença |', '|---|---|---|', ...l.sort((a, b) => a[0].localeCompare(b[0])).map((x) => `| ${x.join(' | ')} |`)].join('\n')
const contagem = {}
for (const [, , l] of [...rust, ...js]) contagem[l] = (contagem[l] ?? 0) + 1
console.log(contagem)
writeFileSync(new URL('docs/LICENCAS-DE-TERCEIROS.md', raiz), `# Licenças de terceiros

O código do Lex Evidencia usa a licença MIT. As dependências mantêm as próprias licenças, listadas abaixo.

- As fontes IBM Plex usam a SIL Open Font License 1.1. O texto está em \`src-tauri/recursos/fontes/OFL.txt\`.
- Pacotes sob MPL-2.0 são usados sem modificação. O código-fonte deles está em <https://crates.io>.
- Quando há mais de uma opção ("OR"), vale a compatível com a MIT.

Este arquivo é gerado por \`npm run licencas\`.

## Rust

Inclui dependências de todas as plataformas.

${tabela(rust)}

## JavaScript

${tabela(js)}
`)
