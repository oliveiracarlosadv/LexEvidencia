import { useState } from 'react'
import type { Navegar } from '../../App'
import { Abas, Cabecalho } from '../../componentes/base'
import type { Estado, Perfil } from '../../servicos/tipos'
import { Armazenamento } from './Armazenamento'
import { Backups } from './Backups'
import { EscritorioConfig } from './EscritorioConfig'
import { Geral } from './Geral'
import { PerfilConfig } from './PerfilConfig'
import { Seguranca } from './Seguranca'
import { Sobre } from './Sobre'
import { Usuarios } from './Usuarios'

export type AbaConfig = 'geral' | 'armazenamento' | 'backups' | 'perfil' | 'escritorio' | 'usuarios' | 'seguranca' | 'sobre'
export interface PropsConfig {
  perfil: Perfil
  estado: Estado
  admin: boolean
  atualizar: () => Promise<void>
  mostrarCodigo: (c: string) => void
}

export function Configuracoes({ aba: inicial, navegar, ...r }: Omit<PropsConfig, 'admin'> & { aba?: AbaConfig; navegar: Navegar }) {
  const [local, setLocal] = useState<AbaConfig>('geral')
  const aba = inicial ?? local
  const admin = r.perfil.papel === 'administrador'
  const abas: [AbaConfig, string][] = [
    ['geral', 'Geral'], ['armazenamento', 'Armazenamento'], ['backups', 'Backups'], ['perfil', 'Perfil'], ['escritorio', 'Escritório'],
    ...(admin ? ([['usuarios', 'Usuários']] as [AbaConfig, string][]) : []), ['seguranca', 'Segurança'], ['sobre', 'Sobre'],
  ]
  const p = { ...r, admin }
  return (
    <>
      <Cabecalho titulo="Configurações" />
      <Abas rotulo="Configurações" atual={aba} abas={abas} aoMudar={(a) => { setLocal(a); navegar({ tela: 'configuracoes', aba: a }) }} />
      <div className="config">
        {aba === 'geral' && <Geral {...p} />}
        {aba === 'armazenamento' && <Armazenamento {...p} />}
        {aba === 'backups' && <Backups {...p} />}
        {aba === 'perfil' && <PerfilConfig {...p} />}
        {aba === 'escritorio' && <EscritorioConfig {...p} />}
        {aba === 'usuarios' && admin && <Usuarios {...p} />}
        {aba === 'seguranca' && <Seguranca {...p} />}
        {aba === 'sobre' && <Sobre {...p} />}
      </div>
    </>
  )
}
