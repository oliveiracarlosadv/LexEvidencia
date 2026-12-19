import { Undo2 } from 'lucide-react'
import { useEffect, useRef, useState, type PointerEvent } from 'react'
import { Abas, Alerta, Botao, Campo, Janela, useAcao, useAmbiente, useImagem } from '../../componentes/base'
import { api } from '../../servicos/nucleo'
import type { Arquivo } from '../../servicos/tipos'

type Ferramenta = 'retangulo' | 'seta' | 'destaque' | 'texto' | 'ocultar'
interface Marca { f: Ferramenta; x1: number; y1: number; x2: number; y2: number; texto: string; cor: string }
const CORES = { '#d32f2f': 'Vermelho', '#1565c0': 'Azul', '#2e7d32': 'Verde', '#111111': 'Preto' }

function desenhar(c: CanvasRenderingContext2D, img: HTMLImageElement, marcas: Marca[]) {
  c.drawImage(img, 0, 0)
  const u = Math.max(3, c.canvas.width / 400)
  for (const m of marcas) {
    const [x, y, w, h] = [Math.min(m.x1, m.x2), Math.min(m.y1, m.y2), Math.abs(m.x2 - m.x1), Math.abs(m.y2 - m.y1)]
    c.strokeStyle = c.fillStyle = m.cor
    c.lineWidth = u
    c.lineCap = 'round'
    if (m.f === 'retangulo') c.strokeRect(x, y, w, h)
    else if (m.f === 'destaque') {
      c.save()
      c.globalCompositeOperation = 'multiply'
      c.fillStyle = '#ffe95c'
      c.fillRect(x, y, w, h)
      c.restore()
    } else if (m.f === 'ocultar') {
      // Preenchimento sólido: desfoque e mosaico podem ser revertidos.
      c.fillStyle = '#111'
      c.fillRect(x, y, w, h)
    } else if (m.f === 'seta') {
      const a = Math.atan2(m.y2 - m.y1, m.x2 - m.x1)
      const p = u * 5
      c.beginPath()
      c.moveTo(m.x1, m.y1)
      c.lineTo(m.x2, m.y2)
      for (const d of [2.6, -2.6]) {
        c.moveTo(m.x2, m.y2)
        c.lineTo(m.x2 + p * Math.cos(a + d), m.y2 + p * Math.sin(a + d))
      }
      c.stroke()
    } else {
      const t = u * 7
      c.font = `600 ${t}px "IBM Plex Sans", sans-serif`
      c.textBaseline = 'top'
      c.lineWidth = t / 5
      c.strokeStyle = '#fff'
      c.lineJoin = 'round'
      c.strokeText(m.texto, m.x1, m.y1)
      c.fillText(m.texto, m.x1, m.y1)
    }
  }
}

export function Anotador({ arquivo, fechar }: { arquivo: Arquivo; fechar: (salvou: boolean) => void }) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const { url, falhou } = useImagem('arquivo', arquivo.id)
  const tela = useRef<HTMLCanvasElement>(null)
  const img = useRef<HTMLImageElement | null>(null)
  const [pronta, setPronta] = useState(false)
  const [marcas, setMarcas] = useState<Marca[]>([])
  const [atual, setAtual] = useState<Marca | null>(null)
  const [f, setF] = useState<Ferramenta>('retangulo')
  const [cor, setCor] = useState('#d32f2f')
  const [texto, setTexto] = useState('')
  const [descricao, setDescricao] = useState('')

  useEffect(() => {
    if (!url) return
    const i = new Image()
    i.onload = () => {
      img.current = i
      setPronta(true)
    }
    i.src = url
  }, [url])
  useEffect(() => {
    const c = tela.current?.getContext('2d')
    if (c && img.current) desenhar(c, img.current, atual ? [...marcas, atual] : marcas)
  }, [pronta, marcas, atual])

  const ponto = (e: PointerEvent<HTMLCanvasElement>) => {
    const r = e.currentTarget.getBoundingClientRect()
    return { x: ((e.clientX - r.left) / r.width) * e.currentTarget.width, y: ((e.clientY - r.top) / r.height) * e.currentTarget.height }
  }
  const salvar = () =>
    executar('salvar', async () => {
      const blob = await new Promise<Blob | null>((r) => tela.current!.toBlob(r, 'image/png'))
      if (!blob) throw { codigo: 'imagem', mensagem: 'A imagem é grande demais para ser anotada.' }
      const b64 = await new Promise<string>((r) => {
        const l = new FileReader()
        l.onload = () => r(String(l.result).split(',')[1] ?? '')
        l.readAsDataURL(blob)
      })
      await api('salvar_anotada', { arquivo: arquivo.id, png: b64, descricao })
      avisar('Versão anotada salva. O original não foi alterado.')
      fechar(true)
    })

  return (
    <Janela titulo="Anotar uma cópia" larga fechar={() => fechar(false)}>
      <p className="suave">O resultado é salvo como novo arquivo, com hash próprio. O original permanece intacto.</p>
      {falhou && <Alerta nivel="critico">Não foi possível abrir a imagem.</Alerta>}
      <div className="linha-campos">
        <Abas rotulo="Ferramenta" atual={f} aoMudar={setF} abas={[['retangulo', 'Retângulo'], ['seta', 'Seta'], ['destaque', 'Destaque'], ['texto', 'Texto'], ['ocultar', 'Ocultar']]} />
        {f !== 'destaque' && f !== 'ocultar' && (
          <div className="cores" role="group" aria-label="Cor">
            {Object.entries(CORES).map(([c, n]) => <button type="button" key={c} style={{ background: c }} aria-label={n} title={n} aria-pressed={cor === c} onClick={() => setCor(c)} />)}
          </div>
        )}
        <Botao icone={<Undo2 size={16} />} disabled={!marcas.length} onClick={() => setMarcas((l) => l.slice(0, -1))}>Desfazer</Botao>
      </div>
      {f === 'texto' && <Campo rotulo="Texto a inserir. Depois, clique na imagem." value={texto} aoMudar={setTexto} maxLength={200} />}
      <div className="tela-anotacao">
        <canvas
          ref={tela}
          width={arquivo.largura ?? 1}
          height={arquivo.altura ?? 1}
          onPointerDown={(e) => {
            const { x, y } = ponto(e)
            if (f === 'texto') {
              if (texto.trim()) setMarcas((l) => [...l, { f, x1: x, y1: y, x2: x, y2: y, texto, cor }])
              else avisar('Escreva o texto antes de clicar na imagem.', true)
              return
            }
            e.currentTarget.setPointerCapture(e.pointerId)
            setAtual({ f, x1: x, y1: y, x2: x, y2: y, texto: '', cor })
          }}
          onPointerMove={(e) => {
            const { x, y } = ponto(e)
            setAtual((a) => a && { ...a, x2: x, y2: y })
          }}
          onPointerUp={() => {
            if (atual && Math.hypot(atual.x2 - atual.x1, atual.y2 - atual.y1) > 4) setMarcas((l) => [...l, atual])
            setAtual(null)
          }}
        />
      </div>
      <Campo rotulo="Descrição da versão" value={descricao} aoMudar={setDescricao} />
      <div className="acoes fim">
        <Botao onClick={() => fechar(false)}>Cancelar</Botao>
        <Botao variante="primario" disabled={!marcas.length} ocupado={ocupado === 'salvar'} onClick={salvar}>Salvar versão anotada</Botao>
      </div>
    </Janela>
  )
}
