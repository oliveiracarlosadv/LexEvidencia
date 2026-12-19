// Converte os SVGs da identidade em PNG.
import { readFileSync, writeFileSync, copyFileSync } from 'node:fs'
import { Resvg } from '@resvg/resvg-js'

const base = new URL('../recursos/identidade/', import.meta.url)
const saidas = {
  'simbolo-claro': [512], 'simbolo-escuro': [512], 'logo-claro': [1600], 'logo-escuro': [1600],
  icone: [1024], favicon: [32, 180],
}
for (const [nome, tamanhos] of Object.entries(saidas)) {
  const svg = readFileSync(new URL(`${nome}.svg`, base))
  for (const w of tamanhos) {
    const png = new Resvg(svg, { fitTo: { mode: 'width', value: w } }).render().asPng()
    writeFileSync(new URL(tamanhos.length > 1 ? `${nome}-${w}.png` : `${nome}.png`, base), png)
  }
}
for (const f of ['simbolo-claro', 'simbolo-escuro', 'logo-claro', 'logo-escuro', 'favicon']) {
  copyFileSync(new URL(`${f}.svg`, base), new URL(`../src/recursos/${f}.svg`, import.meta.url))
}
