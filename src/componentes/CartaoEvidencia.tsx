import type { ReactNode } from 'react'
import { dataRegistrada, TIPOS } from '../servicos/formatos'
import type { Resumo } from '../servicos/tipos'
import { Miniatura } from './base'

export function CartaoEvidencia({ e, abrir, children }: { e: Resumo; abrir: () => void; children?: ReactNode }) {
  return (
    <article className="evidencia">
      <button type="button" className="abrir" onClick={abrir}>
        <Miniatura id={e.imagem} />
        <span className="titulo">{e.titulo || TIPOS[e.tipo]}</span>
        <span className="suave corta">{e.dominio ?? TIPOS[e.tipo]}</span>
        <span className="suave">{dataRegistrada(e.criada_local)}</span>
        {(e.cliente || e.processo) && <span className="suave corta">{[e.cliente, e.processo].filter(Boolean).join(' · ')}</span>}
      </button>
      {children}
    </article>
  )
}
